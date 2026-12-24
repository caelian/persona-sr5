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

#[test]
fn what_a_launcher_fires_has_no_dice_of_its_own() {
    let (c, rules) = (with(&held("fragmentation-rocket", "")), rules());
    let (pick, gear, host) = c.weapons(&rules).next().unwrap();
    let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
    assert!(attack.pool.is_none() && gear.grips(None).is_empty());
}
