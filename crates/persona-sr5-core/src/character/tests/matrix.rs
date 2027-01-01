use super::vehicles::gear;
use super::*;
use crate::edit::gear::{
    arrange, buy, can_overclock, misfit, new_pick, overclock, run_persona, set_rating, stopped_by,
    switch,
};

const BRUTE_FORCE: &str = "matrix-action/brute-force";
const PERCEPTION: &str = "matrix-action/matrix-perception";

fn with(gear: &str) -> Character {
    let mut c = Character::from_toml(BRICK).unwrap();
    c.gear = Character::from_toml(&format!("{BRICK}\n{gear}"))
        .unwrap()
        .gear;
    c
}

fn device(id: &str) -> String {
    format!("[[gear]]\nid = \"{id}\"\n")
}

/// The Device Rating and Attack, Sleaze, Data Processing and Firewall.
fn values(rules: &Rules, c: &Character) -> (u8, [Option<u8>; 4]) {
    let persona = c.persona(rules).unwrap();
    let values = MatrixAttribute::ALL.map(|a| persona.attribute(rules, a).map(|v| v.total()));
    (persona.device_rating, values)
}

#[test]
fn devices_bring_their_matrix_attributes() {
    let rules = rules();
    let of = |gear: &str| values(&rules, &with(gear));
    assert!(with("").persona(&rules).is_none());
    let link = device("device/hermes-ikon");
    assert_eq!(of(&link), (5, [None, None, Some(5), Some(5)]));
    let console = device("device/vulcan-liegelord");
    assert_eq!(of(&console), (5, [None, None, Some(5), Some(6)]));
    let deck = device("device/hermes-chariot");
    let array = (2, [Some(5), Some(4), Some(4), Some(2)]);
    assert_eq!(of(&deck), array);
    // Only it has all four, so it goes first.
    assert_eq!(of(&format!("{link}{console}{deck}")), array);
    let implant = "[[gear]]\nid = \"cyber/cyberdeck\"\n\
        [[gear.with]]\nid = \"device/hermes-chariot\"\n";
    assert_eq!(of(&format!("{link}{implant}")), array);
}

#[test]
fn a_deck_is_arranged_by_trading_values() {
    let rules = rules();
    let mut c = with(&device("device/hermes-chariot"));
    arrange(&mut c, &vec![0], MatrixAttribute::Firewall, 0);
    let all = |c: &Character| values(&rules, c).1.map(Option::unwrap);
    assert_eq!(all(&c), [2, 4, 4, 5]);
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    let saved = Character::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(all(&saved), [2, 4, 4, 5]);
    arrange(&mut c, &vec![0], MatrixAttribute::Attack, 0);
    assert_eq!(c.gear[0].arrangement, None);

    let ends =
        |c: &Character, problem: &str| c.check(&rules).texts().iter().any(|e| e.ends_with(problem));
    c.gear[0].arrangement = Some([MatrixAttribute::Attack; 4]);
    assert!(ends(&c, "needs each Matrix attribute once"));
    c = with(&device("device/hermes-ikon"));
    c.gear[0].arrangement = Some(MatrixAttribute::ALL);
    assert!(ends(&c, "has no Matrix attributes to arrange"));
}

#[test]
fn an_overclocker_raises_one_attribute_of_a_deck() {
    let rules = rules();
    let mut c = with(&device("device/hermes-chariot"));
    let firewall = Some(MatrixAttribute::Firewall);
    assert!(!can_overclock(&rules, &c, &c.gear[0]));
    overclock(&mut c, &vec![0], firewall);
    let all = |c: &Character| values(&rules, c).1.map(Option::unwrap);
    let defense = |c: &Character| c.device_defense(&rules, &c.gear[0]).unwrap().firewall;
    assert_eq!((all(&c), defense(&c)), ([5, 4, 4, 2], 2));
    c.qualities.push(QualityPick {
        id: "quality/overclocker".into(),
        ..Default::default()
    });
    assert!(can_overclock(&rules, &c, &c.gear[0]));
    assert_eq!((all(&c), defense(&c)), ([5, 4, 4, 3], 3));
    let saved = Character::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(all(&saved), [5, 4, 4, 3]);
    overclock(&mut c, &vec![0], None);
    assert_eq!(all(&c), [5, 4, 4, 2]);

    c.gear = with(&device("device/hermes-ikon")).gear;
    assert!(!can_overclock(&rules, &c, &c.gear[0]));
    c.gear[0].overclocked = firewall;
    let problems = c.check(&rules).texts();
    assert!(problems[0].ends_with("has no Matrix attributes to overclock"));
}

#[test]
fn the_persona_runs_on_the_chosen_device() {
    let rules = rules();
    let gear = ["device/hermes-ikon", "device/hermes-chariot"].map(device);
    let mut c = with(&gear.concat());
    assert_eq!(values(&rules, &c).0, 2);
    run_persona(&mut c, Some(&vec![0]));
    assert_eq!(values(&rules, &c).0, 5);
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    // Nothing to attack with.
    assert_eq!(c.matrix_limit(&rules, BRUTE_FORCE), None);
    run_persona(&mut c, None);
    assert_eq!(c.matrix_limit(&rules, BRUTE_FORCE).unwrap().total(), 5);

    c = with(&device("device/trodes"));
    c.gear[0].persona = true;
    assert!(c.check(&rules).texts()[0].ends_with("runs no persona"));
}

#[test]
fn technomancers_are_their_own_device() {
    let rules = rules();
    let techno = magical(
        BRICK,
        "type = \"magic-type/technomancer\"",
        "resonance = 3\n",
    );
    let mut c = Character::from_toml(&techno).unwrap();
    c.gear = with(&device("device/hermes-ikon")).gear;
    let mental = [
        Attribute::Charisma,
        Attribute::Intuition,
        Attribute::Logic,
        Attribute::Willpower,
    ];
    let mental = mental.map(|a| Some(c.attribute(&rules, a)));
    assert_eq!(values(&rules, &c), (3, mental));
    let dice = |c: &Character| c.matrix_pool(&rules, PERCEPTION).unwrap().total();
    let living = dice(&c);
    run_persona(&mut c, Some(&vec![0]));
    assert_eq!(values(&rules, &c).0, 5);
    // Only the living persona has the +2.
    assert_eq!(dice(&c), living - 2);
}

#[test]
fn technomancers_thread_and_resist_fading() {
    let rules = rules();
    let skills = "[[skill]]\nid = \"skill/software\"\nrating = 4\nspecializations = [\"editor\"]\n\
        [[skill]]\nid = \"skill/compiling\"\nrating = 2\n";
    let techno = magical(
        BRICK,
        "type = \"magic-type/technomancer\"",
        "resonance = 3\n",
    );
    let c = Character::from_toml(&format!("{techno}\n{skills}")).unwrap();
    // Resonance instead of the Logic Software goes by.
    let thread = |form| c.threading_pool(&rules, form).unwrap().total();
    assert_eq!(thread("complex-form/puppeteer"), 7);
    assert_eq!(thread("complex-form/editor"), 9);
    let action = |c: &Character, name| {
        let pool = c.resonance_pool(&rules, &format!("resonance-action/{name}"));
        pool.map(|pool| pool.total())
    };
    assert_eq!(action(&c, "thread-complex-form"), Some(7));
    assert_eq!(action(&c, "compile-sprite"), Some(5));
    // Neither can it be defaulted, nor is there a test.
    assert_eq!(action(&c, "register-sprite"), None);
    assert_eq!(action(&c, "command-sprite"), None);
    let will = i32::from(c.attribute(&rules, Attribute::Willpower));
    assert_eq!(c.test_pool(&rules, Test::Fading).total(), 3 + will);

    let mundane = Character::from_toml(&format!("{BRICK}\n{skills}")).unwrap();
    assert_eq!(action(&mundane, "thread-complex-form"), None);
}

#[test]
fn what_changes_every_limit_changes_matrix_limits() {
    let rules = rules();
    let taken = "[[gear]]\nid = \"drug/bliss\"\ntaken = \"in-effect\"\n";
    let c = with(&format!("{}{taken}", device("device/hermes-chariot")));
    let limit = c.matrix_limit(&rules, BRUTE_FORCE).unwrap();
    assert_eq!((limit.base.value(), limit.total()), (5, 4));
}

/// Buys the programs into the first item.
fn run(rules: &Rules, c: &mut Character, programs: &[&str]) {
    for name in programs {
        let gear = gear(rules, &format!("software/{name}"));
        assert_eq!(misfit(rules, c, &[0], gear, None), None, "{name}");
        buy(rules, c, &vec![0], new_pick(gear));
    }
}

#[test]
fn as_many_programs_run_as_the_device_rating() {
    let rules = rules();
    let mut c = with(&device("device/hermes-chariot"));
    run(
        &rules,
        &mut c,
        &["edit", "hammer", "toolbox", "virtual-machine"],
    );
    // Bought switched off as both slots are taken; Virtual Machine brings its own.
    let stowed: Vec<_> = c.gear[0].with.iter().map(|p| p.stowed).collect();
    assert_eq!(stowed, [false, false, true, false]);
    assert_eq!(c.gear[0].program_slots(&rules), Some((3, 4)));
    let over = |c: &Character| {
        let errors = c.creation_report(&rules).errors.texts();
        errors.iter().any(|e| e.contains("programs, at most"))
    };
    assert_eq!(stopped_by(&rules, &c, &[0, 2]), None);
    switch(&rules, &mut c, &vec![0, 2], true);
    assert!(!over(&c));
    switch(&rules, &mut c, &vec![0, 3], false);
    assert_eq!(c.gear[0].program_slots(&rules), Some((3, 2)));
    assert!(over(&c));
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());

    // One of each kind.
    let edit = gear(&rules, "software/edit");
    assert!(misfit(&rules, &c, &[0], edit, None).is_some());
    c.gear[0].with.push(new_pick(edit));
    assert!(c.check(&rules).texts()[0].ends_with("only one `software/edit` goes in"));
}

#[test]
fn a_console_runs_few_programs_beside_its_autosofts() {
    let rules = rules();
    let mut c = with(&device("device/radio-shack-remote-controller"));
    let fits = |id: &str| gear(&rules, id).goes_into(c.gear[0].gear(&rules).unwrap());
    let programs = rules.gear.iter().filter(|g| g.is_program());
    assert_eq!(programs.filter(|g| fits(&g.id)).count(), 10);
    assert!(!fits("software/hammer"));
    run(
        &rules,
        &mut c,
        &["clearsight-autosoft", "encryption", "shell"],
    );
    let device = &c.gear[0];
    assert_eq!(device.sharing(&rules), Some((1, 2)));
    assert_eq!(device.program_slots(&rules), Some((2, 2)));
    assert!(device.with[2].stowed);
    assert_eq!(values(&rules, &c).1[3], Some(4));
}

#[test]
fn running_programs_work_for_the_persona() {
    let rules = rules();
    let mut c = with(&device("device/fairlight-excalibur"));
    let plain = values(&rules, &c).1.map(Option::unwrap);
    let dice = |c: &Character, test| c.test_pool(&rules, test).total();
    let limit = |c: &Character, action: &str| {
        let id = format!("matrix-action/{action}");
        i32::from(c.matrix_limit(&rules, &id).unwrap().total())
    };
    let will = i32::from(c.attribute(&rules, Attribute::Willpower));
    let firewall = i32::from(plain[3]);
    assert_eq!(dice(&c, Test::MatrixDamage), 6 + firewall);
    assert_eq!(dice(&c, Test::BiofeedbackDamage), will + firewall);
    assert_eq!(dice(&c, Test::TraceDefense), will + i32::from(plain[1]));
    let edit = limit(&c, "edit-file");

    run(
        &rules,
        &mut c,
        &[
            "encryption",
            "shell",
            "armor",
            "biofeedback-filter",
            "edit",
            "defuse",
        ],
    );
    assert_eq!(values(&rules, &c).1[3], Some(plain[3] + 1));
    // Defuse needs a Data Bomb.
    assert_eq!(dice(&c, Test::MatrixDamage), 6 + firewall + 1 + 3);
    let pool = c.test_pool(&rules, Test::MatrixDamage);
    assert!(pool.bonuses.iter().any(|b| b.when.is_some() && b.by == 4));
    assert_eq!(dice(&c, Test::BiofeedbackDamage), will + firewall + 1 + 3);
    assert_eq!(limit(&c, "edit-file"), edit + 2);
    assert_eq!(limit(&c, "matrix-search"), edit);
    switch(&rules, &mut c, &vec![0, 0], false);
    assert_eq!(values(&rules, &c).1[3], Some(plain[3]));

    // On another device they do nothing.
    c.gear.extend(with(&device("device/hermes-ikon")).gear);
    run_persona(&mut c, Some(&vec![1]));
    assert_eq!(dice(&c, Test::MatrixDamage), 5 + 5);
}

#[test]
fn programs_in_an_implanted_deck_count_once() {
    let rules = rules();
    let deck = "[[gear]]\nid = \"cyber/cyberdeck\"\n\
        [[gear.with]]\nid = \"device/hermes-chariot\"\n";
    let armor = "[[gear.with.with]]\nid = \"software/armor\"\n";
    let dice = |gear: &str| {
        let c = with(gear);
        assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
        c.test_pool(&rules, Test::MatrixDamage).total()
    };
    assert_eq!(dice(&format!("{deck}{armor}")), dice(deck) + 2);
}

#[test]
fn natural_hardening_filters_biofeedback() {
    let rules = rules();
    let mut c = with(&device("device/hermes-ikon"));
    let dice = |c: &Character| c.test_pool(&rules, Test::BiofeedbackDamage).total();
    let before = dice(&c);
    let hard = format!("{BRICK}\n[[quality]]\nid = \"quality/natural-hardening\"\n");
    c.qualities = Character::from_toml(&hard).unwrap().qualities;
    assert_eq!(dice(&c), before + 1);
}

#[test]
fn an_agent_goes_by_its_rating_and_the_device() {
    let rules = rules();
    let mut c = with(&device("device/hermes-chariot"));
    run(&rules, &mut c, &["agent", "toolbox"]);
    set_rating(&rules, &mut c.gear[0].with[0], 3);
    let agent = c.persona(&rules).unwrap().agent(&rules).unwrap();
    // Data Processing 4 + 1.
    assert_eq!(
        (agent.dice, agent.initiative.base, agent.initiative.dice),
        (6, 8, 4)
    );
    switch(&rules, &mut c, &vec![0, 0], false);
    assert_eq!(c.persona(&rules).unwrap().agent(&rules), None);
}

#[test]
fn virtual_reality_needs_a_neural_interface_and_a_sim_module() {
    use SimMode::{ColdSim, HotSim};
    let rules = rules();
    let vr = |c: &Character| {
        let vr = c.virtual_reality(&rules).unwrap();
        (vr.modes, vr.lacks_neural_interface, vr.lacks_sim_module)
    };
    let of = |gear: &str| vr(&with(gear));
    let link = device("device/hermes-ikon");
    let part = |id: &str| format!("[[gear.with]]\nid = \"{id}\"\n");
    let cold = format!("{link}{}", part("device/sim-module"));
    let hot = format!("{link}{}", part("device/hot-sim-module"));
    let deck = device("device/hermes-chariot");
    let jack = device("cyber/datajack");
    let trodes = device("device/trodes");
    let both: &[_] = &[ColdSim, HotSim];

    assert!(with(&jack).virtual_reality(&rules).is_none());
    assert_eq!(of(&link), (&[][..], true, true));
    assert_eq!(of(&cold), (&[][..], true, false));
    assert_eq!(of(&format!("{link}{jack}")), (&[][..], false, true));
    assert_eq!(of(&format!("{cold}{jack}")), (&[ColdSim][..], false, false));
    for gear in [&hot, &deck, &device("device/vulcan-liegelord")] {
        assert_eq!(of(&format!("{gear}{trodes}")), (both, false, false));
    }
    // It has both itself, and the implant's sim module is for the commlink in it alone.
    let implant = format!("{}{}", device("cyber/commlink"), part("device/hermes-ikon"));
    assert_eq!(of(&implant), (&[ColdSim][..], false, false));
    let mut c = with(&format!("{implant}{link}"));
    run_persona(&mut c, Some(&vec![1]));
    assert_eq!(vr(&c), (&[][..], false, true));
    // The one of a control rig is for all devices.
    let rig = "[[gear]]\nid = \"cyber/control-rig\"\nrating = 1\n";
    assert_eq!(of(&format!("{link}{rig}")), (&[ColdSim][..], false, false));
    assert_eq!(of(&format!("{hot}{rig}")), (both, false, false));

    let helmet = format!("{}{}", device("armor/helmet"), part("device/trodes"));
    let mut c = with(&format!("{deck}{helmet}"));
    assert_eq!(vr(&c), (both, false, false));
    c.gear[1].stowed = true;
    assert_eq!(vr(&c), (&[][..], true, false));
    // Nothing worn or implanted works in dracoform.
    c = with(&format!("{deck}{jack}{trodes}"));
    c.shifted = true;
    assert_eq!(vr(&c), (&[][..], true, false));
}

#[test]
fn matrix_initiative_goes_by_data_processing_and_the_mode() {
    let rules = rules();
    let initiative = |c: &Character, mode| {
        let Initiative { base, dice } = {
            let vr = c.virtual_reality(&rules).unwrap();
            c.sim_initiative(&rules, mode, &vr.initiative)
        };
        (base, dice)
    };
    let mut c = with(&device("device/hermes-chariot"));
    assert_eq!(initiative(&c, SimMode::ColdSim), (5, 3));
    assert_eq!(initiative(&c, SimMode::HotSim), (5, 4));
    run(&rules, &mut c, &["toolbox"]);
    assert_eq!(initiative(&c, SimMode::HotSim), (6, 4));

    let techno = "type = \"magic-type/technomancer\"";
    let techno = magical(BRICK, techno, "resonance = 3\n");
    let c = Character::from_toml(&techno).unwrap();
    // Core p.251: cold-sim only with a deck or commlink.
    assert_eq!(
        c.virtual_reality(&rules).unwrap().modes,
        [SimMode::HotSim].as_slice()
    );
    assert_eq!(initiative(&c, SimMode::HotSim), (2, 4));
}

#[test]
fn echoes_change_the_living_persona() {
    let rules = rules();
    let techno = "type = \"magic-type/technomancer\"";
    let techno = magical(BRICK, techno, "resonance = 6\n");
    let submerged = |echoes: &[&str]| {
        let mut c = Character::from_toml(&techno).unwrap();
        c.magic.as_mut().unwrap().initiations = echoes
            .iter()
            .map(|echo| Initiation {
                metamagic: format!("echo/{echo}"),
                ..Initiation::default()
            })
            .collect();
        c
    };
    let plain = submerged(&[]);
    let c = submerged(&[
        "attack-upgrade",
        "attack-upgrade",
        "resonance-encryption",
        "resonance-armor",
        "resonance-exploit",
        "neurofilter",
        "overclocking",
    ]);
    let added = |of: &dyn Fn(&Character) -> i32| of(&c) - of(&plain);
    let rules = &rules;
    let value = |a| move |c: &Character| i32::from(values(rules, c).1[a as usize].unwrap());
    assert_eq!(added(&value(MatrixAttribute::Attack)), 2);
    assert_eq!(added(&value(MatrixAttribute::Sleaze)), 0);
    assert_eq!(added(&value(MatrixAttribute::Firewall)), 1);
    let test = |test| move |c: &Character| c.test_pool(rules, test).total();
    // The Firewall and 2 dice, or 1 for the NeuroFilter.
    assert_eq!(added(&test(Test::MatrixDamage)), 1 + 2);
    assert_eq!(added(&test(Test::BiofeedbackDamage)), 1 + 1);
    let hack = "matrix-action/hack-on-the-fly";
    let limit = |c: &Character| c.matrix_limit(rules, hack).unwrap().total().into();
    assert_eq!(added(&limit), 2);
    let dice = |c: &Character| {
        let vr = c.virtual_reality(rules).unwrap();
        let of = |mode| c.sim_initiative(rules, mode, &vr.initiative).dice;
        [SimMode::ColdSim, SimMode::HotSim].map(of)
    };
    assert_eq!((dice(&plain), dice(&c)), ([3, 4], [3, 5]));

    // On a deck only the NeuroFilter is left.
    let on_deck = |c: &Character| {
        let mut c = c.clone();
        c.gear = with(&device("device/hermes-chariot")).gear;
        run_persona(&mut c, Some(&vec![0]));
        c
    };
    let (deck, plain) = (on_deck(&c), on_deck(&plain));
    assert_eq!(values(rules, &deck), values(rules, &plain));
    let added = |test| {
        let [with, without] = [&deck, &plain].map(|c| c.test_pool(rules, test).total());
        with - without
    };
    assert_eq!(added(Test::MatrixDamage), 0);
    assert_eq!(added(Test::BiofeedbackDamage), 1);
}

#[test]
fn mind_over_machine_is_a_control_rig() {
    let rules = rules();
    let techno = "type = \"magic-type/technomancer\"";
    let mut c = Character::from_toml(&magical(BRICK, techno, "resonance = 6\n")).unwrap();
    let echo = Initiation {
        metamagic: "echo/mind-over-machine".into(),
        ..Initiation::default()
    };
    let rig = Requirement::Gear("cyber/control-rig".into());
    assert!(!c.jumps_in(&rules) && !c.meets_requires(&rules, Some(&rig)));
    c.magic.as_mut().unwrap().initiations = vec![echo; 2];
    assert!(c.jumps_in(&rules) && c.meets_requires(&rules, Some(&rig)));
    let jumped_in = |c: &Character| {
        let pool = c
            .dice_pool(&rules, &SkillId::new("skill/pilot-ground-craft"), None)
            .unwrap();
        let bonuses = pool.bonuses.iter();
        let bonuses = bonuses.filter(|b| b.when == Some("condition/jumped-in"));
        let dice = bonuses.filter(|b| b.kind == BonusKind::Dice);
        dice.map(|b| b.by).sum::<i32>()
    };
    assert_eq!(jumped_in(&c), 2);
    // The cable takes an implant; trodes don't do for a living persona, worn or in a helmet.
    assert!(c.jumped_in_by_cable(&rules).is_none());
    let helmet = "[[gear]]\nid = \"armor/helmet\"\n[[gear.with]]\nid = \"device/trodes\"\n";
    for trodes in [device("device/trodes"), helmet.to_owned()] {
        c.gear = with(&trodes).gear;
        assert!(c.has_neural_interface(&rules));
        assert!(c.jumped_in_by_cable(&rules).is_none());
    }
    c.gear = with(&device("cyber/datajack")).gear;
    assert!(c.jumped_in_by_cable(&rules).is_some());
    // A real one adds up with it no more than another would.
    for (rating, dice) in [(1, 2), (3, 3)] {
        let real = format!("[[gear]]\nid = \"cyber/control-rig\"\nrating = {rating}\n");
        c.gear = with(&real).gear;
        assert_eq!(jumped_in(&c), dice);
    }
}

#[test]
fn a_cable_to_a_vehicle_is_hot_sim_with_reaction() {
    let rules = rules();
    let of = |c: &Character| {
        let value = c.jumped_in_by_cable(&rules)?;
        let Initiative { base, dice } = c.sim_initiative(&rules, SimMode::HotSim, &value);
        Some((base, dice))
    };
    // Neither a persona nor a module for hot-sim is needed.
    let rig = "[[gear]]\nid = \"cyber/control-rig\"\nrating = 1\n";
    let mut c = with(rig);
    c.attributes.insert(Attribute::Reaction, 5);
    c.attributes.insert(Attribute::Intuition, 4);
    assert!(c.virtual_reality(&rules).is_none());
    assert_eq!(of(&c), Some((9, 4)));
    // Its Reaction counts, its Initiative Dice don't.
    let reflexes = "id = \"cyber/wired-reflexes\"\nrating = 1";
    c.gear.push(toml::from_str(reflexes).unwrap());
    assert_eq!(of(&c), Some((10, 4)));
    c.shifted = true;
    assert_eq!(of(&c), None);
    assert_eq!(of(&with(&device("cyber/datajack"))), None);
}
