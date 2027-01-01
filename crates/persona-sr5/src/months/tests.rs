use persona_sr5_core::character::LifestylePick;

use super::*;

fn living(homes: &[&str]) -> (Rules, Character) {
    let (rules, mut c) = rules_and_human();
    let homes = homes.iter().map(|id| LifestylePick::new((*id).into()));
    c.lifestyles = homes.collect();
    c.career = Some(Career::new(c.clone()));
    (rules, c)
}

/// With these hits and debts typed for the first home, and nothing for a second.
fn typed(hits: &str, debts: &str) -> Typed {
    Typed {
        hits: vec![hits.into(), String::new()],
        debts: vec![debts.into(), String::new()],
        fund_roll: String::new(),
    }
}

fn not_paid(home: usize, roll: u8) -> MissedRent {
    MissedRent {
        lifestyle: home,
        roll,
        debt: 0,
    }
}

#[test]
fn hits_typed_lower_the_rent_they_are_for() {
    let (rules, c) = living(&["lifestyle/commercial", "lifestyle/low"]);
    let rent = |hits: &str| {
        let mut month = Month::default();
        let (bills, read) = read_month(&mut month, &typed(hits, ""), &rules, &c);
        read.map(|()| (bills.rent[0].1, month.rolls_for(1)))
    };
    assert_eq!(rent(""), Ok((8000, HomeRolls::default())));
    assert_eq!(rent("2"), Ok((6000, HomeRolls::default())));
    for wrong in ["x", "-1", "1.5", "256"] {
        assert!(rent(wrong).is_err(), "{wrong}");
    }
    // A home without the test never reads them.
    let (rules, c) = living(&["lifestyle/low"]);
    let mut month = Month::default();
    let (_, read) = read_month(&mut month, &typed("x", "x"), &rules, &c);
    assert_eq!((read, month), (Ok(()), Month::default()));
}

#[test]
fn a_month_waits_for_its_dice() {
    let (rules, mut c) = living(&["lifestyle/traveler", "lifestyle/low"]);
    c.lifestyles[1].options = vec!["lifestyle-option/household-gremlins-1".into()];
    let mut month = Month::default();
    let missing = |month: &mut Month| {
        let (_, read) = read_month(month, &typed("", ""), &rules, &c);
        read.is_err()
    };
    assert!(missing(&mut month));
    rolls_of(&mut month, 0).points = 3;
    assert!(missing(&mut month));
    rolls_of(&mut month, 1).gremlins = 6;
    assert!(!missing(&mut month));
    assert_eq!(month.rolls.len(), 2);
}

#[test]
fn a_debt_is_read_once_the_home_is_lost() {
    let (rules, c) = living(&["lifestyle/low"]);
    let debt = |roll, text: &str| {
        let mut month = Month::default();
        month.unpaid.rent.push(not_paid(0, roll));
        let (_, read) = read_month(&mut month, &typed("", text), &rules, &c);
        read.map(|()| month.unpaid.rent[0].debt)
    };
    assert!(debt(0, "").is_err());
    assert_eq!(debt(1, "1500"), Ok(1500));
    assert_eq!(debt(1, ""), Ok(0));
    assert!(debt(1, "1,500").is_err());
    // Above the months missed the rent is only owed.
    assert_eq!(debt(2, "x"), Ok(0));
}

#[test]
fn a_home_no_longer_used_has_no_rent_to_miss() {
    let (rules, mut c) = living(&["lifestyle/low", "lifestyle/bolt-hole"]);
    c.lifestyles[1].months = 0;
    let missed = |used: &[usize]| {
        let mut month = Month {
            used: used.into(),
            ..Month::default()
        };
        month.unpaid.rent.push(not_paid(1, 6));
        let (_, read) = read_month(&mut month, &typed("", ""), &rules, &c);
        read.map(|()| month.unpaid.rent.len())
    };
    assert_eq!(missed(&[1]), Ok(1));
    assert_eq!(missed(&[]), Ok(0));
}

#[test]
fn the_roll_of_a_trust_fund_counts_while_it_pays() {
    let (rules, mut c) = living(&["lifestyle/middle"]);
    c.qualities = vec![QualityPick {
        id: "quality/trust-fund".into(),
        parts: [("fund".to_owned(), "middle-deal".to_owned())].into(),
        ..QualityPick::default()
    }];
    let roll = |text: &str, withheld: &[Income]| {
        let mut month = Month {
            withheld: withheld.into(),
            ..Month::default()
        };
        let typed = Typed {
            fund_roll: text.into(),
            ..typed("", "")
        };
        read_month(&mut month, &typed, &rules, &c).1.unwrap();
        month.fund_roll
    };
    assert_eq!(roll("20", &[]), 20);
    // No valid roll, which `pass_month` refuses.
    assert_eq!(roll("x", &[]), 0);
    assert_eq!(roll("20", &[Income::TrustFund]), 0);
}

#[test]
fn a_critical_glitch_has_no_hits() {
    let mut rolls = HomeRolls::default();
    set_hunting(&mut rolls, 3);
    set_glitch(&mut rolls, Some(Glitch::Normal));
    assert_eq!((rolls.hunting, rolls.glitch), (3, Some(Glitch::Normal)));
    set_glitch(&mut rolls, Some(Glitch::Critical));
    assert_eq!((rolls.hunting, rolls.glitch), (0, Some(Glitch::Critical)));
    set_hunting(&mut rolls, 0);
    assert_eq!(rolls.glitch, Some(Glitch::Critical));
    set_hunting(&mut rolls, 1);
    assert_eq!((rolls.hunting, rolls.glitch), (1, None));
}
