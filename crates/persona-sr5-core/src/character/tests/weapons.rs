use super::*;
use crate::language::Language;

/// Agility 4 and Strength 5, without qualities, with only this gear and a few skills at 3.
fn with(gear: &str) -> Character {
    let mut c = Character::from_toml(BRICK).unwrap();
    c.gear = Character::from_toml(&format!("{BRICK}\n{gear}"))
        .unwrap()
        .gear;
    c.qualities.clear();
    c.skill_groups.clear();
    let skill = |id: &str| toml::from_str(&format!("id = \"{id}\"\nrating = 3")).unwrap();
    c.skills = [
        "skill/pistols",
        "skill/blades",
        "skill/automatics",
        "skill/unarmed-combat",
    ]
    .map(skill)
    .into();
    c.attributes.insert(Attribute::Agility, 4);
    c.attributes.insert(Attribute::Strength, 5);
    c
}

/// The dice with each weapon and the Strength used.
fn attacks(c: &Character) -> Vec<(i32, i32)> {
    let rules = rules();
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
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

const LEFT_ARM: &str = "[[gear]]\nid = \"cyber/obvious-full-arm\"\nside = \"left\"\n\
    agility = 5\nstrength = 9\n";

#[test]
fn the_off_hand_costs_two_dice() {
    let each = ["", "right", "left", "both"].map(|hand| held("weapon/ares-predator-v", hand));
    let mut c = with(&each.concat());
    assert_eq!(attacks(&c), [(7, 5), (7, 5), (5, 5), (7, 5)]);
    c.main_hand = Side::Left;
    assert_eq!(attacks(&c), [(7, 5), (5, 5), (7, 5), (7, 5)]);
    c.qualities = vec![toml::from_str("id = \"quality/ambidextrous\"").unwrap()];
    assert_eq!(attacks(&c), [(7, 5); 4]);
}

#[test]
fn a_weapon_goes_by_the_arms_that_hold_it() {
    let each = [
        held("weapon/sword", ""),
        held("weapon/sword", "left"),
        held("weapon/sword", "both"),
        held("weapon/katana", ""),
        held("weapon/ak-97", ""),
        held("weapon/ak-97", "right"),
    ];
    // Both arms: (4 + 5) / 2 and (5 + 9) / 2, rounded up.
    let c = with(&(LEFT_ARM.to_owned() + &each.concat()));
    let both = (8, 7);
    assert_eq!(attacks(&c), [(7, 5), (6, 9), both, both, both, (7, 5)]);
    // Behind a cyberhand is the body's arm.
    let hand = LEFT_ARM.replace("cyber/obvious-full-arm", "cyber/obvious-hand");
    let c = with(&(hand + &held("weapon/sword", "left")));
    assert_eq!(attacks(&c), [(5, 5)]);
}

#[test]
fn a_built_in_weapon_goes_by_its_limb() {
    let spurs = "[[gear.with]]\nid = \"cyber/spurs\"\n";
    let c = with(&format!("{LEFT_ARM}{spurs}{}", held("cyber/spurs", "left")));
    assert_eq!(attacks(&c), [(6, 9), (6, 9)]);
    let leg = "[[gear]]\nid = \"cyber/obvious-full-leg\"\nside = \"left\"\n\
        [[gear.with]]\nid = \"cyber/light-pistol\"\n";
    // No hand, no off hand.
    assert_eq!(attacks(&with(leg)), [(6, 3)]);

    let rules = rules();
    let limb = format!("{LEFT_ARM}{spurs}hand = \"left\"\n");
    for gear in [
        &limb,
        &held("cyber/spurs", "both"),
        &held("weapon/katana", "left"),
        &held("vision/glasses", "left"),
    ] {
        let problems = with(gear).check(&rules).texts();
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
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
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
        let c = with(&format!(
            "{link}{}{gun}",
            held("weapon/ares-predator-v", "")
        ));
        aimed(&c)[0]
    };
    let laser = "[[gear.with]]\nid = \"accessory/laser-sight\"\n";
    let glasses = "[[gear]]\nid = \"vision/glasses\"\nrating = 1\n\
        [[gear.with]]\nid = \"vision/smartlink\"\n";
    let implant = "[[gear]]\nid = \"cyber/smartlink\"\n";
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
    let whip = held("weapon/monofilament-whip", "");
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
    let ak = held("weapon/ak-97", "right");
    let parts = "[[gear.with]]\nid = \"accessory/gas-vent-system\"\nrating = 3\n\
        [[gear.with]]\nid = \"accessory/bipod\"\n";
    let recoil = |gear: &str| aimed(&with(gear)).pop().unwrap().2;
    // 1 + 5 / 3, rounded up.
    assert_eq!(recoil(&ak), [3, 3]);
    assert_eq!(recoil(&format!("{ak}{parts}")), [6, 8]);
    assert_eq!(recoil(&held("weapon/ingram-smartgun-x", "")), [5, 6]);
    // The built-in tripod or a bipod, not both.
    let rpk = held("weapon/rpk-hmg", "");
    assert_eq!(recoil(&rpk), [3, 9]);
    assert_eq!(recoil(&format!("{rpk}{parts}")), [6, 12]);
    let left = held("weapon/ak-97", "left");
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
    let pistols = |name, weapon| specialized("skill/pistols", name, false, weapon);
    assert_eq!(
        pistols("semi-automatics", "weapon/ares-predator-v"),
        (9, false)
    );
    assert_eq!(
        pistols("semi-automatics", "weapon/ruger-super-warhawk"),
        (7, false)
    );
    assert_eq!(
        pistols("revolvers", "weapon/ruger-super-warhawk"),
        (9, false)
    );
    assert_eq!(
        specialized("skill/blades", "parrying", false, "weapon/sword"),
        (7, false)
    );
    let own = specialized(
        "skill/pistols",
        "Ares pistols",
        true,
        "weapon/ares-predator-v",
    );
    assert_eq!(own, (7, true));
}

#[test]
fn a_covering_specialization_competes_with_the_activesoft() {
    let gear = "[[gear]]\nid = \"cyber/skilljack\"\nrating = 6\n\
        [[gear]]\nid = \"cyber/skillwires\"\nrating = 6\n\
        [[gear]]\nid = \"software/activesoft\"\nskill = \"skill/pistols\"\nrating = RATED\n";
    let dice = |rating: &str| {
        let gear = gear.replace("RATED", rating) + &held("weapon/ares-predator-v", "");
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
    let armor = "[[gear]]\nid = \"armor/armor-jacket\"\n\
        [[gear]]\nid = \"armor/helmet\"\n[[gear]]\nid = \"armor/ballistic-shield\"\n";
    let hands = ["right", "left", "both"].map(|hand| held("weapon/ares-predator-v", hand));
    let dice = |gear: &str| {
        let mut c = with(&format!("{LEFT_ARM}{gear}{}", hands.concat()));
        c.attributes.insert(Attribute::Strength, 2);
        let rules = rules();
        let lowered = c.attribute(&rules, Attribute::Agility);
        let attacks = c
            .weapons(&rules)
            .filter(|(_, g, _)| g.id == "weapon/ares-predator-v");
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
    let (c, rules) = (with(&held("explosive/fragmentation-rocket", "")), rules());
    let (pick, gear, host) = c.weapons(&rules).next().unwrap();
    let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
    assert!(attack.pool.is_none() && gear.grips(None).is_empty());
}

/// Every way to attack with what is no ammunition itself: damage, AP and where the ranges end.
fn shots(c: &Character) -> Vec<(String, i32, [u32; 4])> {
    let rules = rules();
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    let mut shots = Vec::new();
    for (pick, gear, host) in c.weapons(&rules) {
        for weapon in gear.weapons.iter().filter(|w| w.fires.is_some()) {
            let attack = c.attack(&rules, pick, host, weapon);
            let damage = attack.damage.map(|d| d.to_string());
            shots.push((
                damage.unwrap_or_default(),
                attack.ap,
                attack.range.unwrap().to,
            ));
        }
    }
    shots
}

fn shot(damage: &str, ap: i32, range: [u32; 4]) -> (String, i32, [u32; 4]) {
    (damage.to_owned(), ap, range)
}

fn bought(id: &str, class: &str) -> String {
    let class = match class {
        "" => String::new(),
        class => format!("class = \"{class}\"\n"),
    };
    format!("[[gear]]\nid = \"{id}\"\n{class}")
}

/// A weapon with this in it, which the character has.
fn loaded(weapon: &str, ammo: &str, class: &str) -> String {
    let bought = bought(ammo, class);
    let inside = bought.replace("[[gear]]", "[[gear.loaded]]");
    format!("[[gear]]\nid = \"{weapon}\"\n{inside}{bought}")
}

#[test]
fn ammunition_changes_the_damage() {
    let one = |weapon: &str, ammo: &str, class: &str| {
        let shots = shots(&with(&loaded(weapon, ammo, class)));
        shots.into_iter().next().unwrap()
    };
    let pistol = [5, 20, 40, 60];
    let heavy = |ammo: &str| one("weapon/ares-predator-v", ammo, "heavy-pistols");
    // The example of the books (Core p.434, GRW p.436).
    assert_eq!(heavy("ammo/explosive-rounds"), shot("9P", -2, pistol));
    assert_eq!(heavy("ammo/stick-n-shock"), shot("6S(e)", -5, pistol));
    assert_eq!(heavy("ammo/gel-rounds"), shot("8S", 0, pistol));
    assert_eq!(heavy("ammo/flechette-rounds"), shot("10P(f)", 4, pistol));
    let shotgun = one("weapon/enfield-as-7", "ammo/flechette-rounds", "shotguns");
    assert_eq!(shotgun, shot("15P(f)", 4, [15, 30, 45, 60]));
    // Counted in already.
    let needler = one(
        "weapon/ares-viper-slivergun",
        "ammo/flechette-rounds",
        "heavy-pistols",
    );
    assert_eq!(needler, shot("9P(f)", 4, pistol));
    // The launcher has no damage of its own.
    let launcher = one(
        "weapon/ares-antioch-2",
        "explosive/high-explosive-grenade",
        "",
    );
    assert_eq!(launcher, shot("16P", -2, [50, 100, 150, 500]));
}

#[test]
fn ways_with_the_same_ammunition_share_it() {
    let rounds = bought("ammo/apds", "light-pistols") + &bought("ammo/gel-rounds", "heavy-pistols");
    let omni = "[[gear]]\nid = \"weapon/taurus-omni-6\"\n\
        [[gear.loaded]]\nid = \"ammo/apds\"\nclass = \"light-pistols\"\n\
        [[gear.loaded]]\nid = \"ammo/gel-rounds\"\nclass = \"heavy-pistols\"\n";
    let range = [5, 15, 30, 50];
    let mut c = with(&(omni.to_owned() + &rounds));
    assert_eq!(shots(&c), [shot("6P", -4, range), shot("7S", 0, range)]);
    // Without any left it is as if not loaded.
    c.gear.truncate(1);
    assert_eq!(shots(&c), [shot("6P", 0, range), shot("7P", -1, range)]);

    let c = with(&loaded(
        "weapon/defiance-t-250",
        "ammo/explosive-rounds",
        "shotguns",
    ));
    let both = [
        shot("11P", -2, [10, 40, 80, 150]),
        shot("10P", -2, [5, 20, 40, 60]),
    ];
    assert_eq!(shots(&c), both);
}

#[test]
fn a_weapon_fires_only_what_suits_it() {
    let rules = rules();
    for (weapon, ammo, class) in [
        // Another class, no full-auto mode, flechettes only, for grenades.
        ("weapon/ares-predator-v", "ammo/apds", "light-pistols"),
        ("weapon/uzi-iv", "ammo/tracer-rounds", "submachine-guns"),
        ("weapon/ares-viper-slivergun", "ammo/apds", "heavy-pistols"),
        ("weapon/krime-cannon", "explosive/fragmentation-grenade", ""),
        ("weapon/katana", "ammo/apds", "heavy-pistols"),
    ] {
        let problems = with(&loaded(weapon, ammo, class)).check(&rules).texts();
        let expected = format!("gear `{weapon}`: does not fire `{ammo}`");
        assert_eq!(problems, [expected]);
    }
}

#[test]
fn tracers_help_without_a_smartgun() {
    let rules = rules();
    let burst = |weapon: &str, class: &str, more: &str| {
        let c = with(&(loaded(weapon, "ammo/tracer-rounds", class) + more));
        let (pick, gear, host) = c.weapons(&rules).next().unwrap();
        let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
        attack.burst_accuracy
    };
    let link = "[[gear]]\nid = \"cyber/smartlink\"\n";
    assert_eq!(burst("weapon/steyr-tmp", "machine-pistols", link), 1);
    assert_eq!(burst("weapon/ares-alpha", "assault-rifles", ""), 1);
    assert_eq!(burst("weapon/ares-alpha", "assault-rifles", link), 0);
}

#[test]
fn a_bow_is_as_good_as_its_weakest_part() {
    let bow = |rating: u8, arrows: &[u8]| {
        let mut gear = format!("[[gear]]\nid = \"weapon/bow\"\nrating = {rating}\n");
        if !arrows.is_empty() {
            gear += "[[gear.loaded]]\nid = \"weapon/arrow\"\n";
        }
        for arrow in arrows {
            gear += &format!("[[gear]]\nid = \"weapon/arrow\"\nrating = {arrow}\n");
        }
        let mut c = with(&gear);
        c.skills
            .push(toml::from_str("id = \"skill/archery\"\nrating = 3").unwrap());
        (attacks(&c)[0].0, shots(&c).remove(0))
    };
    let at = |n: u32| [n, 10 * n, 30 * n, 60 * n];
    assert_eq!(bow(3, &[]), (7, shot("5P", -1, at(3))));
    // Strength 5: a point short, then the best arrows are the weakest.
    assert_eq!(bow(6, &[]), (4, shot("7P", -2, at(5))));
    assert_eq!(bow(5, &[2, 4, 3]), (7, shot("6P", -2, at(4))));
}

#[test]
fn focused_archery_only_spares_the_penalty() {
    let rules = rules();
    let mut c = with("[[gear]]\nid = \"weapon/bow\"\nrating = 8\n");
    let mut shoot = |level: u8| {
        let power =
            format!("power = [{{ id = \"adept-power/focused-archery\", level = {level} }}]");
        c.magic = Some(toml::from_str(&format!("type = \"magic-type/adept\"\n{power}")).unwrap());
        let (pick, gear, host) = c.weapons(&rules).next().unwrap();
        let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
        let base = attack.pool.unwrap().base;
        let penalty = base.iter().find(|(part, _)| *part == BasePart::HeavyBow);
        (
            penalty.map(|p| p.1),
            attack.damage.unwrap().value,
            attack.range.unwrap().to[0],
        )
    };
    // Strength 5, three points short.
    assert_eq!(shoot(1), (Some(-6), 7, 5));
    assert_eq!(shoot(3), (None, 7, 5));
}

#[test]
fn throwing_range_goes_by_strength() {
    let rules = rules();
    let ends = |c: &Character| {
        let ranges = c.weapons(&rules).map(|(pick, gear, host)| {
            let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
            attack.range.unwrap().to
        });
        ranges.collect::<Vec<_>>()
    };
    let mut c =
        with(&(bought("weapon/shuriken", "") + &bought("explosive/fragmentation-grenade", "")));
    assert_eq!(ends(&c), [[5, 10, 25, 35], [10, 20, 30, 50]]);
    let power = "type = \"magic-type/adept\"\npower = [{ id = \"adept-power/precision-throwing\", level = 2 }]";
    c.magic = Some(toml::from_str(power).unwrap());
    assert_eq!(ends(&c)[0], [9, 18, 45, 63]);
}

#[test]
fn what_is_fired_or_thrown_has_ranges() {
    let rules = rules();
    let gear = rules.gear.iter();
    for (id, weapon) in gear.flat_map(|g| g.weapons.iter().map(move |w| (&g.id, w))) {
        let thrown = weapon.skill == "skill/throwing-weapons";
        let fired = !weapon.modes.is_empty() || weapon.skill == "skill/archery";
        // The books print none for the flare launcher.
        let ranged = thrown || fired && id != "weapon/micro-flare-launcher";
        assert_eq!(weapon.range.is_some(), ranged, "{id}");
        // The Pain Inducer has a battery, the grapple gun its hook.
        let ammo = fired && id != "weapon/fichetti-pain-inducer" && id != "weapon/grapple-gun";
        assert_eq!(weapon.fires.is_some(), ammo, "{id}");
    }
}

#[test]
fn an_exotic_weapon_goes_by_the_skill_it_names() {
    let rules = rules();
    let mut c = with(&held("weapon/monofilament-whip", ""));
    let used = |c: &Character| {
        assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
        let (pick, gear, host) = c.weapons(&rules).next().unwrap();
        let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
        (attack.detail, attack.pool.map(|pool| pool.total()))
    };
    let learn = |c: &mut Character, detail: &str, rating: u8| {
        c.skills.push(SkillPick {
            id: "skill/exotic-melee-weapon".into(),
            rating,
            detail: Some(detail.into()),
            ..SkillPick::default()
        });
    };
    assert_eq!(used(&c), (None, None));
    // One with another name counts only once it is chosen.
    learn(&mut c, "Whips", 2);
    assert_eq!(used(&c), (None, None));
    c.gear[0].detail = Some("Whips".into());
    assert_eq!(used(&c), (Some("Whips".into()), Some(6)));
    learn(&mut c, "monofilament whip", 3);
    assert_eq!(used(&c), (Some("Whips".into()), Some(6)));
    c.gear[0].detail = None;
    assert_eq!(used(&c), (Some("monofilament whip".into()), Some(7)));
    // The chosen one is gone.
    c.gear[0].detail = Some("Lasso".into());
    assert_eq!(used(&c), (None, None));
    // In whatever language the skill was learned or the app is.
    c.gear[0].detail = None;
    c.skills.pop();
    assert_eq!(used(&c), (None, None));
    learn(&mut c, "Monofilamentpeitsche", 3);
    let german = (Some("Monofilamentpeitsche".into()), Some(7));
    assert_eq!(used(&c), german);
    assert_eq!(Language::German.during(|| used(&c)), german);
}
