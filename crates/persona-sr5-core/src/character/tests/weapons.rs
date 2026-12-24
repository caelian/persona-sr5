use super::*;

/// Agility 4 and Strength 5, without qualities, with only this gear and a few skills at 3.
fn with(gear: &str) -> Character {
    let mut c = Character::from_toml(BRICK).unwrap();
    c.gear = Character::from_toml(&format!("{BRICK}\n{gear}"))
        .unwrap()
        .gear;
    c.qualities.clear();
    c.skill_groups.clear();
    let skill = |id: &str| toml::from_str(&format!("id = \"{id}\"\nrating = 3")).unwrap();
    c.skills = ["pistols", "blades", "automatics", "unarmed-combat"]
        .map(skill)
        .into();
    c.attributes.insert(Attribute::Agility, 4);
    c.attributes.insert(Attribute::Strength, 5);
    c
}

/// The dice with each weapon and the Strength used.
fn attacks(c: &Character) -> Vec<(i32, i32)> {
    let rules = rules();
    assert_eq!(c.check(&rules), Vec::<String>::new());
    let attacks = c.weapons(&rules).flat_map(|(pick, gear, host)| {
        let ways = gear.weapons.iter();
        ways.map(move |w| (pick, host, w)).collect::<Vec<_>>()
    });
    attacks
        .map(|(pick, host, weapon)| {
            let attack = c.attack(&rules, pick, host, weapon);
            (attack.pool.unwrap().total(), attack.strength)
        })
        .collect()
}

fn held(id: &str, hand: &str) -> String {
    let hand = match hand {
        "" => String::new(),
        hand => format!("hand = \"{hand}\"\n"),
    };
    format!("[[gear]]\nid = \"{id}\"\n{hand}")
}

const LEFT_ARM: &str = "[[gear]]\nid = \"obvious-full-arm\"\nside = \"left\"\n\
    agility = 5\nstrength = 9\n";

#[test]
fn the_off_hand_costs_two_dice() {
    let each = ["", "right", "left", "both"].map(|hand| held("ares-predator-v", hand));
    let mut c = with(&each.concat());
    assert_eq!(attacks(&c), [(7, 5), (7, 5), (5, 5), (7, 5)]);
    c.main_hand = Side::Left;
    assert_eq!(attacks(&c), [(7, 5), (5, 5), (7, 5), (7, 5)]);
    c.qualities = vec![toml::from_str("id = \"ambidextrous\"").unwrap()];
    assert_eq!(attacks(&c), [(7, 5); 4]);
}

#[test]
fn a_weapon_goes_by_the_arms_that_hold_it() {
    let each = [
        held("sword", ""),
        held("sword", "left"),
        held("sword", "both"),
        held("katana", ""),
        held("ak-97", ""),
        held("ak-97", "right"),
    ];
    // Both arms: (4 + 5) / 2 and (5 + 9) / 2, rounded up.
    let c = with(&(LEFT_ARM.to_owned() + &each.concat()));
    let both = (8, 7);
    assert_eq!(attacks(&c), [(7, 5), (6, 9), both, both, both, (7, 5)]);
    // Behind a cyberhand is the body's arm.
    let hand = LEFT_ARM.replace("obvious-full-arm", "obvious-hand");
    let c = with(&(hand + &held("sword", "left")));
    assert_eq!(attacks(&c), [(5, 5)]);
}

#[test]
fn a_built_in_weapon_goes_by_its_limb() {
    let spurs = "[[gear.with]]\nid = \"spurs\"\n";
    let c = with(&format!("{LEFT_ARM}{spurs}{}", held("spurs", "left")));
    assert_eq!(attacks(&c), [(6, 9), (6, 9)]);
    let leg = "[[gear]]\nid = \"obvious-full-leg\"\nside = \"left\"\n\
        [[gear.with]]\nid = \"cyber-light-pistol\"\n";
    // No hand, no off hand.
    assert_eq!(attacks(&with(leg)), [(6, 3)]);

    let rules = rules();
    let limb = format!("{LEFT_ARM}{spurs}hand = \"left\"\n");
    for gear in [
        &limb,
        &held("spurs", "both"),
        &held("katana", "left"),
        &held("glasses", "left"),
    ] {
        let problems = with(gear).check(&rules);
        let refused = |p: &String| p.contains("is not held like that");
        assert!(problems.iter().any(refused), "{gear}");
    }
}

#[test]
fn unarmed_dice_go_by_the_limb() {
    let c = with(LEFT_ARM);
    let rules = rules();
    let attacks = c.unarmed(&rules).into_iter();
    let dice: Vec<_> = attacks.map(|a| a.pool.unwrap().total()).collect();
    assert_eq!(dice, [7, 6]);
}

/// The dice, the Accuracy bonus without and with aim, and the Recoil Compensation.
fn aimed(c: &Character) -> Vec<(i32, [i32; 2], [i32; 2])> {
    let rules = rules();
    assert_eq!(c.check(&rules), Vec::<String>::new());
    let attacks = c.weapons(&rules).map(|(pick, gear, host)| {
        let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
        let accuracy = [attack.accuracy, attack.accuracy + i32::from(attack.aim)];
        let dice = attack.pool.unwrap().total();
        (dice, accuracy, attack.recoil.unwrap_or_default())
    });
    attacks.collect()
}

#[test]
fn a_smartlink_or_a_laser_sight_aims() {
    let linked = |link: &str, gun: &str| {
        let c = with(&format!("{link}{}{gun}", held("ares-predator-v", "")));
        aimed(&c)[0]
    };
    let laser = "[[gear.with]]\nid = \"laser-sight\"\n";
    let glasses = "[[gear]]\nid = \"glasses\"\nrating = 1\n\
        [[gear.with]]\nid = \"smartlink\"\n";
    let implant = "[[gear]]\nid = \"cyber-smartlink\"\n";
    let off = "offline = true\n";
    let both = &format!("{glasses}{implant}");
    let rc = [3, 3];
    assert_eq!(linked("", ""), (7, [0, 0], rc));
    assert_eq!(linked(glasses, ""), (8, [0, 2], rc));
    assert_eq!(linked(both, ""), (9, [0, 2], rc));
    assert_eq!(linked(&format!("{both}{off}"), ""), (8, [0, 2], rc));
    assert_eq!(linked(both, off), (7, [0, 2], rc));
    // The laser only without the smartlink, never both.
    assert_eq!(linked("", laser), (8, [0, 1], rc));
    assert_eq!(linked("", &format!("{laser}{off}")), (7, [0, 1], rc));
    assert_eq!(linked(both, laser), (9, [0, 2], rc));
    // Glasses in a pocket.
    let stowed = glasses.replace("rating = 1\n", "rating = 1\nstowed = true\n");
    assert_eq!(linked(&stowed, ""), (7, [0, 0], rc));
}

#[test]
fn a_whip_is_more_accurate_with_wifi() {
    let whip = held("monofilament-whip", "");
    let accuracy = |gear: &str| {
        let c = with(gear);
        let rules = rules();
        let (pick, gear, host) = c.weapons(&rules).next().unwrap();
        c.attack(&rules, pick, host, &gear.weapons[0]).accuracy
    };
    assert_eq!(accuracy(&whip), 2);
    assert_eq!(accuracy(&format!("{whip}offline = true\n")), 0);
}

#[test]
fn recoil_goes_by_the_arms_and_what_is_deployed() {
    let ak = held("ak-97", "right");
    let parts = "[[gear.with]]\nid = \"gas-vent-system\"\nrating = 3\n\
        [[gear.with]]\nid = \"bipod\"\n";
    let recoil = |gear: &str| aimed(&with(gear)).pop().unwrap().2;
    // 1 + 5 / 3, rounded up.
    assert_eq!(recoil(&ak), [3, 3]);
    assert_eq!(recoil(&format!("{ak}{parts}")), [6, 8]);
    assert_eq!(recoil(&held("ingram-smartgun-x", "")), [5, 6]);
    // The built-in tripod or a bipod, not both.
    let rpk = held("rpk-hmg", "");
    assert_eq!(recoil(&rpk), [3, 9]);
    assert_eq!(recoil(&format!("{rpk}{parts}")), [6, 12]);
    let left = held("ak-97", "left");
    assert_eq!(recoil(&format!("{LEFT_ARM}{left}")), [4, 4]);
}

#[test]
fn a_specialization_counts_with_what_it_covers() {
    let specialized = |skill: &str, name: &str, custom: bool, weapon: &str| {
        let mut c = with(&held(weapon, ""));
        let pick = c.skills.iter_mut().find(|s| s.id == skill).unwrap();
        let names = match custom {
            true => &mut pick.custom_specializations,
            false => &mut pick.specializations,
        };
        names.push(name.into());
        let rules = rules();
        let (pick, gear, host) = c.weapons(&rules).next().unwrap();
        let pool = c.attack(&rules, pick, host, &gear.weapons[0]).pool.unwrap();
        // Listed for some of the attacks.
        let listed = pool.bonuses.iter().any(|b| !b.in_total());
        (pool.total(), listed)
    };
    let pistols = |name, weapon| specialized("pistols", name, false, weapon);
    assert_eq!(pistols("semi-automatics", "ares-predator-v"), (9, false));
    assert_eq!(
        pistols("semi-automatics", "ruger-super-warhawk"),
        (7, false)
    );
    assert_eq!(pistols("revolvers", "ruger-super-warhawk"), (9, false));
    assert_eq!(
        specialized("blades", "parrying", false, "sword"),
        (7, false)
    );
    let own = specialized("pistols", "Ares pistols", true, "ares-predator-v");
    assert_eq!(own, (7, true));
}

#[test]
fn a_covering_specialization_competes_with_the_activesoft() {
    let gear = "[[gear]]\nid = \"skilljack\"\nrating = 6\n\
        [[gear]]\nid = \"skillwires\"\nrating = 6\n\
        [[gear]]\nid = \"activesoft\"\nskill = \"pistols\"\nrating = RATED\n";
    let dice = |rating: &str| {
        let gear = gear.replace("RATED", rating) + &held("ares-predator-v", "");
        let mut c = with(&gear);
        c.skills[0].specializations.push("semi-automatics".into());
        let rules = rules();
        let (pick, gear, host) = c.weapons(&rules).next().unwrap();
        let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
        let pool = attack.pool.unwrap();
        (pool.total(), pool.skillsoft())
    };
    // Learned 3 + 2 against 4, 5 and 6.
    assert_eq!(dice("4"), (9, None));
    assert_eq!(dice("5"), (9, None));
    assert_eq!(dice("6"), (10, Some(6)));
}

#[test]
fn encumbrance_spares_a_cyberarm() {
    let armor = "[[gear]]\nid = \"armor-jacket\"\n\
        [[gear]]\nid = \"helmet\"\n[[gear]]\nid = \"ballistic-shield\"\n";
    let hands = ["right", "left", "both"].map(|hand| held("ares-predator-v", hand));
    let dice = |gear: &str| {
        let mut c = with(&format!("{LEFT_ARM}{gear}{}", hands.concat()));
        c.attributes.insert(Attribute::Strength, 2);
        let rules = rules();
        let lowered = c.attribute(&rules, Attribute::Agility);
        let attacks = c
            .weapons(&rules)
            .filter(|(_, g, _)| g.id == "ares-predator-v");
        let dice = attacks.map(|(pick, gear, host)| {
            let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
            attack.pool.unwrap().total()
        });
        (lowered, dice.collect::<Vec<_>>())
    };
    assert_eq!(dice(""), (4, vec![7, 6, 8]));
    // Armor +8 with Strength 2: Agility -3, in both hands only for the natural arm.
    assert_eq!(dice(armor), (1, vec![4, 6, 6]));
}

#[test]
fn what_a_launcher_fires_has_no_dice_of_its_own() {
    let (c, rules) = (with(&held("fragmentation-rocket", "")), rules());
    let (pick, gear, host) = c.weapons(&rules).next().unwrap();
    let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
    assert!(attack.pool.is_none() && gear.grips(None).is_empty());
}
