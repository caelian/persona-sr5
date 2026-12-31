use super::*;

/// The fees in percent a money changer can take.
pub const FEES: RangeInclusive<u8> = 0..=100;

/// An amount in another currency than nuyen.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Sum {
    /// The id of a listed one, or `{ custom = "own text" }`.
    pub currency: Picked,
    /// Whole units, below zero for a loss.
    pub amount: i32,
}

/// What is given to be changed into other money.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Given {
    /// So many nuyen, for the currency.
    Nuyen(u32),
    /// So much of the currency, for nuyen.
    Currency(u32),
}

/// Sets how much of a currency one nuyen is, where no book says so; from here on, as what is
/// in the log keeps its rate.
pub fn set_rate(
    rules: &Rules,
    c: &mut Character,
    currency: Picked,
    per_nuyen: Rate,
) -> Result<(), String> {
    let listed = match currency.id() {
        Some(id) => Some(known(rules, id)?),
        None => None,
    };
    if currency.stored().trim().is_empty() {
        return Err(tr!("a currency needs a name").into());
    }
    if listed.is_some_and(|l| l.per_nuyen.is_some()) {
        let currency = picked_name(rules, "currencies", &currency);
        return Err(tr!("{currency}: the books have a rate", currency));
    }
    if per_nuyen.is_zero() {
        return Err(tr!("the rate has to be above 0").into());
    }
    match c.currencies.iter_mut().find(|r| r.currency == currency) {
        Some(own) => own.per_nuyen = per_nuyen,
        None => c.currencies.push(OwnRate {
            currency,
            per_nuyen,
        }),
    }
    Ok(())
}

fn known<'a>(rules: &'a Rules, id: &str) -> Result<&'a Currency, String> {
    let listed = rules.currencies.iter().find(|c| c.id == id);
    listed.ok_or_else(|| tr!("unknown currency `{id}`", id))
}

/// The rate of the currency, or why it can't be used yet.
pub fn known_rate(rules: &Rules, c: &Character, currency: &Picked) -> Result<Rate, String> {
    if let Some(id) = currency.id() {
        known(rules, id)?;
    }
    c.rate(rules, currency).ok_or_else(|| {
        let currency = picked_name(rules, "currencies", currency);
        tr!("{currency}: needs a rate", currency)
    })
}

/// Why the dues of the group can't be told in nuyen yet, if so.
pub fn check_dues(rules: &Rules, c: &Character, group: &MagicalGroup) -> Result<(), String> {
    let currency = group.currency.as_ref();
    currency.map_or(Ok(()), |of| known_rate(rules, c, of).map(|_| ()))
}

/// None of the currency yet, at its rate of today.
fn money(rules: &Rules, c: &Character, currency: &Picked, fee: u8) -> Result<Money, String> {
    if !FEES.contains(&fee) {
        return Err(tr!("a fee is at most {max} %", max = FEES.end()));
    }
    Ok(Money {
        per_nuyen: known_rate(rules, c, currency)?,
        currency: currency.clone(),
        amount: 0,
        fee,
        price: 0,
    })
}

/// The money of a reward or loss in another currency.
pub fn reward_money(rules: &Rules, c: &Character, sum: &Sum) -> Result<Money, String> {
    Ok(Money {
        amount: sum.amount,
        ..money(rules, c, &sum.currency, 0)?
    })
}

/// What a price in nuyen, below zero when paid, comes to in another currency, as [`pay_in`] has
/// it.
pub fn price_in(
    rules: &Rules,
    c: &Character,
    currency: &Picked,
    fee: u8,
    price: i32,
) -> Result<Money, String> {
    Ok(money(rules, c, currency, fee)?.at_price(price))
}

/// Changes nuyen into another currency or back, in play. The fee comes off what one gets.
pub fn exchange(
    rules: &Rules,
    c: &mut Character,
    currency: &Picked,
    given: Given,
    fee: u8,
) -> Result<(), String> {
    let mut money = money(rules, c, currency, fee)?;
    let rate = money.per_nuyen;
    let nuyen = match given {
        Given::Nuyen(nuyen) => {
            money.amount = signed(rate.proceeds(nuyen, fee), false);
            signed(nuyen, true)
        }
        Given::Currency(amount) => {
            money.amount = signed(amount, true);
            signed(rate.in_nuyen(amount, fee), false)
        }
    };
    if nuyen == 0 || money.amount == 0 {
        return Err(tr!("that is too little to change").into());
    }
    if c.career.is_none() {
        return Err(tr!("the character's career has not started").into());
    }
    let exchange = Entry {
        nuyen,
        money: Some(money),
        ..Entry::default()
    };
    add_reward(c, exchange);
    Ok(())
}

/// Has what an entry of the log cost or brought paid in another currency, the fee on top of a
/// price and off what a sale brings; or without one, in nuyen.
pub fn pay_in(
    rules: &Rules,
    c: &mut Character,
    entry: usize,
    currency: Option<&Picked>,
    fee: u8,
) -> Result<(), String> {
    let money = currency.map(|currency| money(rules, c, currency, fee));
    let money = money.transpose()?;
    let Some(career) = &mut c.career else {
        return Err(tr!("the character's career has not started").into());
    };
    let entry = career.log.get_mut(entry);
    let traded = entry.filter(|e| e.advance.is_some() && e.price() != 0);
    let entry = traded.ok_or(tr!("no nuyen were paid or received for that"))?;
    entry.pay_in(money);
    Ok(())
}

/// [`pay_in`] for all in the log from an entry on that has a price in nuyen.
pub fn pay_since(
    rules: &Rules,
    c: &mut Character,
    since: usize,
    currency: &Picked,
    fee: u8,
) -> Result<(), String> {
    let log = c.career.iter().flat_map(|career| &career.log);
    let open = log.enumerate().skip(since);
    let income = |e: &Entry| matches!(e.advance, Some(Advance::Income { .. }));
    let open = open.filter(|(_, e)| e.advance.is_some() && e.nuyen != 0 && !income(e));
    let open: Vec<_> = open.map(|(i, _)| i).collect();
    open.into_iter()
        .try_for_each(|i| pay_in(rules, c, i, Some(currency), fee))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dollars() -> Picked {
        Picked::listed("currency/ucas-dollar")
    }

    fn proteus() -> Picked {
        Picked::listed("currency/proteus-scrip")
    }

    /// In play with 1,000 nuyen from a run.
    fn paid() -> (Rules, Character) {
        let (rules, mut c) = rules_and_human();
        c.career = Some(Career::new(c.clone()));
        let run = Entry {
            nuyen: 1000,
            ..Entry::default()
        };
        add_reward(&mut c, run);
        (rules, c)
    }

    fn knife(rules: &Rules) -> GearPick {
        let knife = rules.gear.iter().find(|g| g.id == "weapon/knife");
        gear::new_pick(knife.unwrap())
    }

    fn left(rules: &Rules, c: &Character) -> i64 {
        i64::from(c.nuyen(rules)) - i64::from(c.nuyen_spent(rules))
    }

    fn of(c: &Character, currency: &Picked) -> i64 {
        let left = c.career.as_ref().unwrap().currencies();
        left.get(currency).copied().unwrap_or(0)
    }

    fn earn(rules: &Rules, c: &mut Character, currency: Picked, amount: i32) {
        let money = reward_money(rules, c, &Sum { currency, amount }).unwrap();
        let reward = Entry {
            money: Some(money),
            ..Entry::default()
        };
        add_reward(c, reward);
    }

    #[test]
    fn changing_money_costs_a_fee_each_way() {
        let (rules, mut c) = paid();
        let start = left(&rules, &c);
        exchange(&rules, &mut c, &dollars(), Given::Nuyen(1000), 10).unwrap();
        assert_eq!((left(&rules, &c), of(&c, &dollars())), (start - 1000, 1800));
        exchange(&rules, &mut c, &dollars(), Given::Currency(1800), 10).unwrap();
        assert_eq!((left(&rules, &c), of(&c, &dollars())), (start - 190, 0));
        let log = &c.career.as_ref().unwrap().log;
        assert_eq!(
            entry_text(&rules, &log[1]),
            "Money exchange (-1000 nuyen, +1800 UCAS dollar)"
        );
        // Off the log, both are as before.
        remove_reward(&rules, &mut c, 2);
        remove_reward(&rules, &mut c, 1);
        assert_eq!((left(&rules, &c), of(&c, &dollars())), (start, 0));
        assert!(exchange(&rules, &mut c, &dollars(), Given::Nuyen(0), 0).is_err());
        assert!(exchange(&rules, &mut c, &dollars(), Given::Nuyen(10), 101).is_err());
    }

    #[test]
    fn a_purchase_is_paid_in_another_currency_and_taken_back() {
        let (rules, mut c) = paid();
        earn(&rules, &mut c, dollars(), 5000);
        let start = left(&rules, &c);
        let before = c.clone();
        let buy = |c: &mut Character| {
            c.change_in_play(&rules, InPlay::Paid(101), |c| c.gear.push(knife(&rules)));
        };
        buy(&mut c);
        assert_eq!(left(&rules, &c), start - 101);
        pay_in(&rules, &mut c, 2, Some(&dollars()), 5).unwrap();
        // 212.1, a started dollar in full.
        assert_eq!((left(&rules, &c), of(&c, &dollars())), (start, 5000 - 213));
        // In nuyen after all, and again in dollars.
        pay_in(&rules, &mut c, 2, None, 0).unwrap();
        assert_eq!((left(&rules, &c), of(&c, &dollars())), (start - 101, 5000));
        pay_in(&rules, &mut c, 2, Some(&dollars()), 5).unwrap();
        let had = c.clone();
        c.gear.pop();
        c.settle(&had, &rules);
        assert_eq!(c, before);
        // A reward has no price.
        assert!(pay_in(&rules, &mut c, 1, Some(&dollars()), 0).is_err());
        assert!(pay_in(&rules, &mut c, 9, Some(&dollars()), 0).is_err());
        // More than there is.
        buy(&mut c);
        earn(&rules, &mut c, dollars(), -5000);
        pay_in(&rules, &mut c, 2, Some(&dollars()), 0).unwrap();
        let errors = c.creation_report(&rules).errors;
        let short = "UCAS dollar: 202 more paid than there was";
        assert!(errors.iter().any(|e| e.text == short), "{errors:?}");
    }

    #[test]
    fn all_since_an_entry_is_paid_in_another_currency() {
        let (rules, mut c) = paid();
        earn(&rules, &mut c, dollars(), 5000);
        let buy = |c: &mut Character| {
            c.change_in_play(&rules, InPlay::Paid(100), |c| c.gear.push(knife(&rules)));
        };
        buy(&mut c);
        let start = left(&rules, &c);
        buy(&mut c);
        buy(&mut c);
        pay_since(&rules, &mut c, 3, &dollars(), 0).unwrap();
        assert_eq!((left(&rules, &c), of(&c, &dollars())), (start, 4600));
        let price = price_in(&rules, &c, &dollars(), 0, -100).unwrap();
        assert_eq!(c.career.as_ref().unwrap().log[4].money, Some(price));
        // Rewards and what is paid otherwise stay as they are.
        pay_since(&rules, &mut c, 3, &proteus(), 0).unwrap();
        assert_eq!(of(&c, &dollars()), 4600);
    }

    #[test]
    fn a_sale_brings_another_currency() {
        let (rules, mut c) = paid();
        c.change_in_play(&rules, InPlay::Given, |c| {
            c.gear.push(knife(&rules));
        });
        c.change_in_play(&rules, InPlay::Sold(5), |c| c.gear.clear());
        let start = left(&rules, &c);
        pay_in(&rules, &mut c, 2, Some(&dollars()), 10).unwrap();
        assert_eq!((left(&rules, &c), of(&c, &dollars())), (start - 5, 9));
        let sold = &c.career.as_ref().unwrap().log[2];
        assert_eq!(entry_text(&rules, sold), "Knife, sold (+9 UCAS dollar)");
    }

    #[test]
    fn a_rate_is_only_named_where_none_is_printed() {
        let (rules, mut c) = paid();
        let own = Picked::custom("Seattle barter chips");
        for unrated in [proteus(), own.clone()] {
            assert!(known_rate(&rules, &c, &unrated).is_err());
            set_rate(&rules, &mut c, unrated.clone(), 2.5.into()).unwrap();
            earn(&rules, &mut c, unrated.clone(), 500);
            // What was paid keeps its rate.
            set_rate(&rules, &mut c, unrated.clone(), 4.0.into()).unwrap();
            let log = &c.career.as_ref().unwrap().log;
            let rate = log.last().unwrap().money.as_ref().unwrap().per_nuyen;
            assert_eq!(rate, 2.5.into());
            assert_eq!(known_rate(&rules, &c, &unrated), Ok(4.0.into()));
        }
        assert!(set_rate(&rules, &mut c, dollars(), 3.0.into()).is_err());
        assert!(set_rate(&rules, &mut c, own, 0.0.into()).is_err());
        assert!(set_rate(&rules, &mut c, Picked::custom(" "), 1.0.into()).is_err());
        assert!(set_rate(&rules, &mut c, Picked::listed("currency/x"), 1.0.into()).is_err());
        // It is written the way it is read.
        assert_eq!(Character::from_toml(&c.to_toml().unwrap()).unwrap(), c);
    }

    #[test]
    fn dues_are_paid_in_their_currency_while_there_is_enough() {
        let (rules, mut c) = paid();
        let group = MagicalGroup {
            name: "Divinanten".into(),
            dues: 150,
            currency: Some(proteus()),
            ..MagicalGroup::default()
        };
        c.magic = Some(Magic {
            groups: vec![group],
            ..Magic::default()
        });
        assert_eq!(c.group_dues(&rules), 0);
        set_rate(&rules, &mut c, proteus(), 4.0.into()).unwrap();
        // 37.5, a started nuyen in full.
        assert_eq!(c.group_dues(&rules), 38);
        earn(&rules, &mut c, proteus(), 200);
        let start = left(&rules, &c);
        pass_month(&rules, &mut c, &Month::default()).unwrap();
        assert_eq!((left(&rules, &c), of(&c, &proteus())), (start, 50));
        pass_month(&rules, &mut c, &Month::default()).unwrap();
        assert_eq!((left(&rules, &c), of(&c, &proteus())), (start - 38, 50));
    }
}
