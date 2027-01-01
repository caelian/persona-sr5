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
        let currency = picked_name(rules, Category::Currencies, &currency);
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
        let currency = picked_name(rules, Category::Currencies, currency);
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
mod tests;
