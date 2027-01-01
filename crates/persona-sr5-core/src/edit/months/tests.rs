use super::*;

fn living(homes: &[&str]) -> (Rules, Character) {
    let (rules, mut c) = rules_and_human();
    let homes = homes.iter().map(|id| LifestylePick::new((*id).into()));
    c.lifestyles = homes.collect();
    c.career = Some(Career::new(c.clone()));
    (rules, c)
}

fn missed(lifestyle: usize, roll: u8, debt: u32) -> Month {
    without(Unpaid {
        rent: vec![MissedRent {
            lifestyle,
            roll,
            debt,
        }],
        ..Unpaid::default()
    })
}

fn without(unpaid: Unpaid) -> Month {
    Month {
        unpaid,
        ..Month::default()
    }
}

fn using(used: &[usize]) -> Month {
    Month {
        used: used.into(),
        ..Month::default()
    }
}

fn rolled(rolls: HomeRolls) -> Month {
    Month {
        rolls: vec![rolls],
        ..Month::default()
    }
}

#[test]
fn hits_lower_the_rent_of_a_business() {
    let (rules, mut c) = living(&["lifestyle/commercial"]);
    let hits = |business| {
        rolled(HomeRolls {
            business,
            ..HomeRolls::default()
        })
    };
    assert_eq!(bills(&rules, &c, &hits(3)).rent, [(0, 5000)]);
    // Before it is split: half of 5,000 and 10% more.
    c.lifestyles[0].people = 2;
    assert_eq!(bills(&rules, &c, &hits(3)).rent, [(0, 2750)]);
    c.lifestyles[0].people = 1;
    c.lifestyles[0].missed = 1;
    pass_month(&rules, &mut c, &hits(9)).unwrap();
    assert_eq!(c.lifestyles[0].missed, 0);
    assert!(log(&rules, &c).is_empty());
    // Paid in advance, there is no rent to lower.
    c.lifestyles[0].months = 2;
    assert!(pass_month(&rules, &mut c, &hits(1)).is_err());
}

#[test]
fn a_traveler_rolls_points_each_month() {
    let (rules, mut c) = living(&["lifestyle/traveler"]);
    let points = |points| {
        rolled(HomeRolls {
            points,
            ..HomeRolls::default()
        })
    };
    assert!(pass_month(&rules, &mut c, &Month::default()).is_err());
    assert!(pass_month(&rules, &mut c, &points(7)).is_err());
    pass_month(&rules, &mut c, &points(5)).unwrap();
    assert_eq!(c.lifestyles[0].rolled, 5);
    assert_eq!(log(&rules, &c), ["Rent of Traveler (-3000 nuyen)"]);
    c.lifestyles[0].id = "lifestyle/low".into();
    assert!(pass_month(&rules, &mut c, &points(5)).is_err());
}

#[test]
fn hunting_and_gremlins_change_the_comforts_for_a_month() {
    let (rules, mut c) = living(&["lifestyle/low"]);
    // Comforts 2, at most 3.
    let home = &mut c.lifestyles[0];
    home.options = vec!["lifestyle-option/household-gremlins-2".into()];
    let mut hunting = EntertainmentPick::new("entertainment/hunting-gathering".into());
    hunting.points = Some(4);
    home.entertainments = vec![hunting];
    let month = |hunting, glitch, gremlins| {
        rolled(HomeRolls {
            hunting,
            glitch,
            gremlins,
            ..HomeRolls::default()
        })
    };
    for (hits, glitch, gremlins, now) in [
        (0, None, 1, 2),
        (2, None, 4, 2),
        (4, None, 4, 3),
        (4, None, 5, 1),
        (3, Some(Glitch::Normal), 1, 2),
        (0, Some(Glitch::Critical), 1, 0),
        (0, Some(Glitch::Critical), 6, 0),
    ] {
        pass_month(&rules, &mut c, &month(hits, glitch, gremlins)).unwrap();
        let home = &c.lifestyles[0];
        let level = home.level_now(&rules, LifestyleCategory::Comforts);
        assert_eq!(level, now, "{hits} {glitch:?} {gremlins}");
        assert_eq!(i16::from(c.fatigue(&rules, home).damage), 6 - 2 * now);
    }
    let read = Character::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(read, c);
    let before = c.clone();
    for wrong in [
        month(5, None, 1),
        month(1, Some(Glitch::Critical), 1),
        month(1, None, 0),
    ] {
        assert!(pass_month(&rules, &mut c, &wrong).is_err(), "{wrong:?}");
    }
    assert_eq!(c, before);
    set_lifestyle(&rules, &mut c, 0, "lifestyle/middle".into());
    assert_eq!(c.lifestyles[0].comforts_change, 0);
}

fn log(rules: &Rules, c: &Character) -> Vec<String> {
    let log = &c.career.as_ref().unwrap().log;
    log.iter().map(|e| entry_text(rules, e)).collect()
}

#[test]
fn a_month_takes_rent_or_what_was_paid_in_advance() {
    let (rules, mut c) = living(&["lifestyle/low", "lifestyle/middle", "lifestyle/squatter"]);
    c.lifestyles[1].months = 3;
    c.lifestyles[2].permanent = true;
    c.lifestyles
        .push(LifestylePick::new("lifestyle/bolt-hole".into()));
    pass_month(&rules, &mut c, &Month::default()).unwrap();
    assert_eq!(c.lifestyles[1].months, 2);
    assert_eq!(c.lifestyles[3].months, 1);
    assert_eq!(
        log(&rules, &c),
        [
            "Lifestyle Middle: 3 months → 2 months, lost or used up",
            "Rent of Low (-2000 nuyen)"
        ]
    );
    let read = Character::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(read, c);
}

#[test]
fn income_comes_unless_it_is_withheld() {
    let (rules, mut c) = living(&["lifestyle/middle"]);
    let quality = |id: &str, option: &str| QualityPick {
        id: id.into(),
        rating: option.is_empty().then_some(1),
        parts: [("fund".to_owned(), option.to_owned())]
            .into_iter()
            .filter(|(_, option)| !option.is_empty())
            .collect(),
        ..QualityPick::default()
    };
    let withheld = |withheld: &[Income]| Month {
        withheld: withheld.into(),
        ..Month::default()
    };
    assert!(pass_month(&rules, &mut c, &withheld(&[Income::Salary])).is_err());
    c.qualities = vec![quality("quality/day-job", "")];
    c.qualities
        .push(quality("quality/trust-fund", "middle-deal"));
    c.lifestyles[0].months = 2;
    let rolled = |fund_roll| Month {
        fund_roll,
        ..Month::default()
    };
    for wrong in [0, 5, 37] {
        assert!(pass_month(&rules, &mut c, &rolled(wrong)).is_err());
    }
    pass_month(&rules, &mut c, &rolled(20)).unwrap();
    assert_eq!(c.lifestyles[0].months, 2);
    let income = [
        "Salary of the day job (+1000 nuyen)",
        "Money of the trust fund (+5000 nuyen)",
    ];
    assert_eq!(log(&rules, &c), income);
    let read = Character::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(read, c);

    // Then what was paid in advance is used up, and the rent is due after that.
    let none = withheld(&[Income::TrustFund]);
    pass_month(&rules, &mut c, &none).unwrap();
    assert_eq!(c.lifestyles[0].months, 1);
    pass_month(&rules, &mut c, &none).unwrap();
    assert_eq!(
        log(&rules, &c).last().unwrap(),
        "Rent of Middle (-5000 nuyen)"
    );
    let mut rolled = rolled(20);
    rolled.withheld = none.withheld;
    assert!(pass_month(&rules, &mut c, &rolled).is_err());
}

#[test]
fn a_bolt_hole_is_paid_in_months_it_is_used() {
    let (rules, mut c) = living(&["lifestyle/street", "lifestyle/bolt-hole"]);
    let months = |c: &Character| c.lifestyles[1].months;
    pass_month(&rules, &mut c, &Month::default()).unwrap();
    assert_eq!(months(&c), 1);
    // First what was paid in advance, then it is due like any other.
    pass_month(&rules, &mut c, &using(&[1])).unwrap();
    assert_eq!(months(&c), 0);
    assert_eq!(bills(&rules, &c, &Month::default()).rent, []);
    assert_eq!(bills(&rules, &c, &using(&[1])).rent, [(1, 1000)]);
    pass_month(&rules, &mut c, &using(&[1])).unwrap();
    assert_eq!(months(&c), 0);
    assert_eq!(log(&rules, &c)[1..], ["Rent of Bolt Hole (-1000 nuyen)"]);
    pass_month(
        &rules,
        &mut c,
        &Month {
            used: vec![1],
            ..missed(1, 6, 0)
        },
    )
    .unwrap();
    assert_eq!(c.lifestyles[1].owed, 1000);
    assert!(pass_month(&rules, &mut c, &using(&[0])).is_err());
    assert!(pass_month(&rules, &mut c, &missed(1, 6, 0)).is_err());
}

#[test]
fn missed_rent_is_owed_until_the_dice_fail() {
    let (rules, mut c) = living(&["lifestyle/middle", "lifestyle/low"]);
    // The first month is lost only at a 1.
    pass_month(&rules, &mut c, &missed(0, 2, 0)).unwrap();
    assert_eq!((c.lifestyles[0].missed, c.lifestyles[0].owed), (1, 5000));
    // A month paid resets the count, not what is owed.
    let mut paid = c.clone();
    pass_month(&rules, &mut paid, &Month::default()).unwrap();
    assert_eq!(
        (paid.lifestyles[0].missed, paid.lifestyles[0].owed),
        (0, 5000)
    );

    assert!(pass_month(&rules, &mut c.clone(), &missed(0, 2, 10_001)).is_err());
    assert!(pass_month(&rules, &mut c.clone(), &missed(0, 3, 1)).is_err());
    pass_month(&rules, &mut c, &missed(0, 2, 6000)).unwrap();
    let primary = &c.lifestyles[0];
    assert_eq!(primary.id, "lifestyle/low");
    assert_eq!((primary.missed, primary.owed, primary.months), (0, 0, 1));
    assert_eq!(owed(&c, None), 6000);

    pass_month(&rules, &mut c, &missed(1, 1, 0)).unwrap();
    assert_eq!(c.lifestyles.len(), 1);
    assert_eq!(
        log(&rules, &c),
        [
            "Rent of Middle, not paid",
            "Rent of Low (-2000 nuyen)",
            "Rent of Middle, not paid",
            "Rent of Low (-2000 nuyen)",
            "Lifestyle Middle → Low",
            "Rent of Low (-2000 nuyen)",
            "Rent of Low, not paid",
            "Lifestyle Low: 1 month, lost or used up",
        ]
    );
}

#[test]
fn what_is_not_due_cannot_be_missed() {
    let (rules, mut c) = living(&["lifestyle/street", "lifestyle/low"]);
    let before = c.clone();
    let twice = Unpaid {
        rent: [missed(1, 5, 0).unpaid.rent, missed(1, 5, 0).unpaid.rent].concat(),
        ..Unpaid::default()
    };
    let food = Unpaid {
        food: Some(Unfed::Survive),
        ..Unpaid::default()
    };
    let dues = Unpaid {
        dues: vec![0],
        ..Unpaid::default()
    };
    for wrong in [missed(0, 5, 0), missed(7, 5, 0), missed(1, 7, 0)]
        .into_iter()
        .chain([twice, food, dues].map(without))
    {
        assert!(pass_month(&rules, &mut c, &wrong).is_err(), "{wrong:?}");
    }
    assert_eq!(c, before);
    c.career = None;
    assert!(pass_month(&rules, &mut c, &Month::default()).is_err());
}

#[test]
fn debts_are_paid_back() {
    let (rules, mut c) = living(&["lifestyle/low"]);
    pass_month(&rules, &mut c, &missed(0, 6, 0)).unwrap();
    assert!(pay_debt(&mut c, Some(0), 2001).is_err());
    assert!(pay_debt(&mut c, None, 1).is_err());
    pay_debt(&mut c, Some(0), 500).unwrap();
    assert_eq!((c.lifestyles[0].missed, c.lifestyles[0].owed), (1, 1500));
    pay_debt(&mut c, Some(0), 1500).unwrap();
    assert_eq!((c.lifestyles[0].missed, c.lifestyles[0].owed), (0, 0));
    assert_eq!(log(&rules, &c)[2], "Rent owed (-1500 nuyen)");
    // Nothing of it is a trade in the home.
    let entries = log(&rules, &c).len();
    c.change_in_play(&rules, InPlay::Edited, |c| c.lifestyles[0].months = 2);
    assert_eq!(log(&rules, &c).len(), entries + 1);
}

#[test]
fn symbiotes_starve_and_groups_miss_their_dues() {
    let (rules, mut c) = living(&["lifestyle/low"]);
    let symbiotes = rules.gear.iter().find(|g| g.id == "bio/symbiotes").unwrap();
    c.gear = vec![gear::new_pick(symbiotes)];
    c.gear[0].rating = Some(2);
    let group = MagicalGroup {
        name: "Circle".into(),
        dues: 50,
        strictures: [(Stricture::Dues, false)].into(),
        ..MagicalGroup::default()
    };
    c.magic = Some(Magic {
        groups: vec![group],
        ..Default::default()
    });
    let essence = c.implants_essence(&rules);
    pass_month(&rules, &mut c, &Month::default()).unwrap();
    let hungry = |food| {
        without(Unpaid {
            food: Some(food),
            dues: vec![0],
            ..Unpaid::default()
        })
    };
    pass_month(&rules, &mut c, &hungry(Unfed::Survive)).unwrap();
    assert!(!c.gear[0].dead);
    assert_eq!(c.stricture_drain(), 1);
    pass_month(&rules, &mut c, &hungry(Unfed::Die)).unwrap();
    assert!(c.gear[0].dead);
    assert!(c.upkeep(&rules).is_empty());
    assert_eq!(c.implants_essence(&rules), essence);
    let problems = c.check(&rules);
    assert!(
        problems.iter().all(|p| !p.text.contains("starve")),
        "{problems:?}"
    );
    let log = log(&rules, &c);
    assert_eq!(log[1], "Food of symbiotes (-400 nuyen)");
    assert_eq!(log[2], "Dues of Circle (-50 nuyen)");
    assert_eq!(log[4], "Food of symbiotes, not paid");
    assert_eq!(log[5], "Dues of Circle, not paid");
}
