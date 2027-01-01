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
