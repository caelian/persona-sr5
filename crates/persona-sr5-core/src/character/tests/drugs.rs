use super::*;

fn on(drugs: &str) -> Character {
    let mut c = Character::from_toml(&format!("{BRICK}\n{drugs}")).unwrap();
    c.qualities.clear();
    c
}

fn taken(id: &str, phase: &str) -> String {
    format!("[[gear]]\nid = \"drug/{id}\"\ntaken = \"{phase}\"\n")
}

fn implant(id: &str) -> String {
    format!("[[gear]]\nid = \"{id}\"\nrating = 1\n")
}

#[test]
fn a_drug_works_while_it_is_taken() {
    let rules = rules();
    let bare = on("");
    let kamikaze = on(&taken("kamikaze", "in-effect"));
    assert_eq!(kamikaze.check(&rules).texts(), Vec::<String>::new());
    let more =
        |c: &Character, a| i32::from(c.attribute(&rules, a)) - i32::from(bare.attribute(&rules, a));
    let attributes = [Attribute::Body, Attribute::Strength, Attribute::Reaction];
    assert_eq!(attributes.map(|a| more(&kamikaze, a)), [1, 2, 0]);
    let d = kamikaze.derived(&rules);
    assert_eq!((d.initiative.dice, d.wound_boxes_ignored), (3, 3));
    let after = on(&taken("kamikaze", "afterwards"));
    assert_eq!(attributes.map(|a| more(&after, a)), [0, 0, -1]);
    assert_eq!(after.derived(&rules).initiative.dice, 1);
    // It does nothing before it is taken.
    let bought = on("[[gear]]\nid = \"drug/kamikaze\"\n");
    assert_eq!(bought.derived(&rules), bare.derived(&rules));
    // In a syringe it works as well, and a second dose adds nothing.
    let bliss = "id = \"drug/bliss\"\ntaken = \"in-effect\"\n";
    let once = format!("[[gear]]\nid = \"medical/disposable-syringe\"\n[[gear.with]]\n{bliss}");
    assert_eq!(more(&on(&once), Attribute::Reaction), -1);
    let twice = format!("{once}[[gear]]\n{bliss}");
    assert_eq!(more(&on(&twice), Attribute::Reaction), -1);
}

#[test]
fn some_drugs_change_every_test_or_limit() {
    let rules = rules();
    let bare = on("");
    let resisting = [Test::Composure, Test::ToxinResistance];
    let dice = |c: &Character| resisting.map(|t| c.test_pool(&rules, t).total());
    let [composure, toxins] = dice(&bare);
    // Disorientation is for actions, deepweed for all dice pools.
    let jazz = on(&taken("jazz", "afterwards"));
    assert_eq!(dice(&jazz), [composure - 2, toxins]);
    let deepweed = on(&taken("deepweed", "afterwards"));
    assert_eq!(dice(&deepweed), [composure - 1, toxins - 1]);
    let limits = |c: &Character| {
        let d = c.derived(&rules);
        [d.physical_limit, d.mental_limit, d.social_limit]
    };
    assert_eq!(limits(&deepweed), limits(&bare).map(|n| n - 1));
    let pistol = "[[gear]]\nid = \"weapon/ares-predator-v\"\n".to_owned();
    let shooter = on(&(pistol + &taken("deepweed", "afterwards")));
    let (pick, gear, host) = shooter.weapons(&rules).next().unwrap();
    let attack = shooter.attack(&rules, pick, host, &gear.weapons[0]);
    assert_eq!(attack.accuracy, -1);
    let novacoke = on(&taken("novacoke", "afterwards"));
    assert_eq!(novacoke.attribute(&rules, Attribute::Willpower), 1);
}

#[test]
fn the_higher_pain_tolerance_counts() {
    let rules = rules();
    let ignored = |c: &Character| c.derived(&rules).wound_boxes_ignored;
    let mut c = on(&(taken("kamikaze", "in-effect") + &taken("nitro", "in-effect")));
    assert_eq!(ignored(&c), 6);
    c.gear.remove(1);
    let own = "id = \"quality/high-pain-tolerance\"\nrating = 2";
    c.qualities.push(toml::from_str(own).unwrap());
    assert_eq!(ignored(&c), 3);
    c.gear.clear();
    assert_eq!(ignored(&c), 2);
}

#[test]
fn drugs_do_not_help_wired_reflexes() {
    let rules = rules();
    let speed = |c: &Character| {
        let dice = c.derived(&rules).initiative.dice;
        (c.attribute(&rules, Attribute::Reaction), dice)
    };
    let wired = on(&implant("cyber/wired-reflexes"));
    let mut both = on(&(implant("cyber/wired-reflexes") + &taken("jazz", "in-effect")));
    assert_eq!(speed(&both), speed(&wired));
    let outdone = |c: &Character| c.drug_outdone_by(&rules, &c.gear[1]).is_some();
    assert!(outdone(&both));
    both.gear[0].stowed = true;
    assert_eq!(speed(&both), speed(&on(&taken("jazz", "in-effect"))));
    assert!(!outdone(&both));
    // What slows down does so beside them too.
    let zen = on(&(implant("cyber/wired-reflexes") + &taken("zen", "in-effect")));
    assert_eq!(speed(&zen).0, speed(&wired).0 - 2);
}

#[test]
fn drugs_that_share_an_effect_overdose() {
    let rules = rules();
    let overdose = |c: &Character| {
        let (others, damage) = c.overdose(&rules, &c.gear[0])?;
        Some((
            others.iter().map(|p| p.id.clone()).collect::<Vec<_>>(),
            damage,
        ))
    };
    let after = |other: &str| on(&(taken("cram", "in-effect") + other));
    let novacoke = Some((vec!["drug/novacoke".to_owned()], 11));
    assert_eq!(overdose(&after(&taken("novacoke", "in-effect"))), novacoke);
    assert_eq!(overdose(&after(&taken("novacoke", "afterwards"))), None);
    assert_eq!(overdose(&after(&taken("psyche", "in-effect"))), None);
    let second = |c: &Character| c.second_dose(&rules, &c.gear[0]);
    assert_eq!(second(&on(&taken("cram", "in-effect"))), Some(8));
    assert_eq!(second(&on(&taken("cram", "afterwards"))), None);
    let both = after(&taken("novacoke", "in-effect"));
    assert_eq!(second(&both), Some(15));
    let limits = on(&(taken("bliss", "in-effect") + &taken("psyche", "in-effect")));
    assert_eq!(overdose(&limits).unwrap().1, 11);
}

#[test]
fn only_drugs_are_taken() {
    let rules = rules();
    let pistol = "[[gear]]\nid = \"weapon/ares-predator-v\"\ntaken = \"in-effect\"\n";
    let expected = ["gear `weapon/ares-predator-v`: is no drug to take"];
    assert_eq!(on(pistol).check(&rules).texts(), expected);
    let expected = ["gear `drug/bliss`: does nothing afterwards"];
    assert_eq!(
        on(&taken("bliss", "afterwards")).check(&rules).texts(),
        expected
    );
    // One state for all doses of a drug.
    let mut c = on(&(taken("cram", "in-effect") + &taken("cram", "in-effect")));
    crate::edit::gear::set_taken(&mut c, &vec![1], Some(DrugPhase::Afterwards));
    let phases: Vec<_> = c.gear.iter().map(|p| p.taken).collect();
    assert_eq!(phases, [None, Some(DrugPhase::Afterwards)]);
}

#[test]
fn all_limits_include_force_and_level() {
    let rules = rules();
    let limits = |drugs: &str, skill: &str| {
        let mut c = on(drugs);
        c.attributes
            .extend([(Attribute::Magic, 4), (Attribute::Resonance, 4)]);
        let pick = format!("id = \"{skill}\"\nrating = 3\n");
        c.skills = vec![toml::from_str(&pick).unwrap()];
        of(
            &c.dice_pool(&rules, &skill.into(), None).unwrap(),
            BonusKind::Limit,
        )
    };
    let bliss = taken("bliss", "in-effect");
    for skill in LIMITED_BY_FORCE {
        assert_eq!(limits("", skill), vec![], "{skill}");
        assert_eq!(limits(&bliss, skill), vec![(None, -1)], "{skill}");
    }
    // The inherent limits have it in them already.
    for skill in ["skill/counterspelling", "skill/decompiling"] {
        assert_eq!(limits(&bliss, skill), vec![], "{skill}");
    }
    let other = |drugs: &str| on(drugs).derived(&rules).unlisted_limits;
    assert_eq!([other(""), other(&bliss)], [0, -1]);
}

#[test]
fn all_limits_include_those_of_vehicles_and_devices() {
    let rules = rules();
    let drone = "[[gear]]\nid = \"drone/steel-lynx\"\n";
    let changes = |c: &Character| {
        let (pick, _) = c.vehicles(&rules).next().unwrap();
        let limits = |pool: DicePool| of(&pool, BonusKind::Limit);
        let hack = "matrix-action/edit-file";
        [
            limits(c.vehicle_pool(&rules, pick).unwrap()),
            limits(c.matrix_pool(&rules, hack).unwrap()),
        ]
    };
    let sober = on(drone);
    assert_eq!(changes(&sober), [vec![], vec![]]);
    assert_eq!(sober.gear_limit(&rules, 5), 5);
    let bliss = on(&(drone.to_owned() + &taken("bliss", "in-effect")));
    assert_eq!(changes(&bliss), [vec![(None, -1)], vec![(None, -1)]]);
    assert_eq!(
        (bliss.gear_limit(&rules, 5), bliss.gear_limit(&rules, 0)),
        (4, 0)
    );
}

#[test]
fn a_penalty_comes_off_the_most_that_all_sources_add() {
    let rules = rules();
    let bare = on("").attribute(&rules, Attribute::Reaction);
    let more =
        |gear: &str| i32::from(on(gear).attribute(&rules, Attribute::Reaction)) - i32::from(bare);
    let enhancers = "[[gear]]\nid = \"cyber/reaction-enhancers\"\nrating = 3\n".to_owned();
    // 3 + 1 + 1, of which 4 count (GRW p.78).
    let raised = enhancers + &taken("jazz", "in-effect") + &taken("novacoke", "in-effect");
    assert_eq!(more(&raised), 4);
    assert_eq!(more(&(raised + &taken("zen", "in-effect"))), 2);
}
