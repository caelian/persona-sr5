use super::*;
use crate::rules::{Legality, Mount};

/// Kyra (street level) with only this gear.
fn kyra(gear: &str) -> Character {
    let bare = &PRIORITY[..PRIORITY.find("[[gear]]").unwrap()];
    Character::from_toml(&format!("{bare}{gear}")).unwrap()
}

/// What valid gear costs, with the availability of its first item.
fn cost_and_availability(rules: &Rules, gear: &str) -> (u32, u32, Option<Legality>) {
    let c = kyra(gear);
    assert_eq!(c.check(rules).texts(), Vec::<String>::new());
    let avail = c.gear[0].availability(rules);
    (c.nuyen_spent(rules), avail.number, avail.legality)
}

#[test]
fn gear_costs_and_availability() {
    let rules = rules();
    let of = |gear: &str| cost_and_availability(&rules, gear);
    let tags = "[[gear]]\nid = \"device/stealth-tags\"\nquantity = 2";
    assert_eq!(of(tags), (20, 7, Some(Legality::Restricted)));
    // The price per rating doubles from 4 on.
    let agent = |rating| {
        of(&format!(
            "[[gear]]\nid = \"software/agent\"\nrating = {rating}"
        ))
    };
    assert_eq!((agent(3), agent(4)), ((3000, 9, None), (8000, 12, None)));
    let link = |part: &str| {
        of(&format!(
            "[[gear]]\nid = \"device/renraku-sensei\"\n[[gear.with]]\nid = \"{part}\""
        ))
    };
    assert_eq!(link("device/sim-module"), (1100, 6, None));
    // The sim module is included (ruling).
    let forbidden = Some(Legality::Forbidden);
    assert_eq!(link("device/hot-sim-module"), (1250, 10, forbidden));
    let license = "[[gear]]\nid = \"identity/fake-sin\"\nrating = 2\ndetail = { custom = \"A\" }\nquantity = 2\n\
        [[gear.with]]\nid = \"identity/fake-license\"\nrating = 4\ndetail = { custom = \"Pistol\" }";
    assert_eq!(of(license), (11_600, 6, forbidden));
}

#[test]
fn gear_pick_problems() {
    let rules = rules();
    for (gear, problem) in [
        ("id = \"nope\"", "unknown gear `nope`"),
        (
            "id = \"software/agent\"",
            "gear `software/agent`: needs a rating from 1 to 6",
        ),
        (
            "id = \"software/agent\"\nrating = 7",
            "gear `software/agent`: needs a rating from 1 to 6",
        ),
        (
            "id = \"device/trodes\"\nrating = 1",
            "gear `device/trodes`: takes no rating",
        ),
        (
            "id = \"device/trodes\"\nquantity = 0",
            "gear `device/trodes`: needs a quantity",
        ),
        ("id = \"tool/kit\"", "gear `tool/kit`: needs a skill"),
        (
            "id = \"tool/kit\"\nskill = \"x\"",
            "gear `tool/kit`: unknown skill `x`",
        ),
        (
            "id = \"device/trodes\"\nskill = \"x\"",
            "gear `device/trodes`: takes no skill",
        ),
        (
            "id = \"software/datasoft\"",
            "gear `software/datasoft`: needs a detail",
        ),
        (
            "id = \"device/trodes\"\ndetail = { custom = \"x\" }",
            "gear `device/trodes`: takes no detail",
        ),
        (
            "id = \"device/sim-module\"",
            "gear `device/sim-module`: is only sold as a part",
        ),
        (
            "id = \"device/trodes\"\n[[gear.with]]\nid = \"device/sim-module\"",
            "gear `device/sim-module`: does not go into `device/trodes`",
        ),
        (
            "id = \"device/meta-link\"\n[[gear.with]]\nid = \"device/trodes\"",
            "gear `device/trodes`: does not go into `device/meta-link`",
        ),
        (
            "id = \"clothing/clothing\"\nprice = 10",
            "gear `clothing/clothing`: needs a price from 20 to 100,000",
        ),
        (
            "id = \"device/trodes\"\nprice = 70",
            "gear `device/trodes`: takes no price",
        ),
        (
            "id = \"device/trodes\"\nstowed = true",
            "gear `device/trodes`: is not worn",
        ),
        (
            "id = \"armor/riot-shield\"\n[[gear.with]]\nid = \"armor/shock-frills\"",
            "gear `armor/shock-frills`: does not go into `armor/riot-shield`",
        ),
        (
            "id = \"armor/full-body-armor\"\n[[gear.with]]\nid = \"armor/chemical-seal\"",
            "gear `armor/full-body-armor`: `armor/chemical-seal` needs `armor/full-helmet`",
        ),
        (
            "id = \"armor/helmet\"\n[[gear.with]]\nid = \"device/trodes\"\nquantity = 1\n\
             [[gear.with]]\nid = \"device/trodes\"\n[[gear.with]]\nid = \"device/trodes\"\n\
             [[gear.with]]\nid = \"device/trodes\"",
            "gear `armor/helmet`: parts need 8 Capacity, 6 available",
        ),
        (
            "id = \"audio/laser-mic\"\nrating = 6\n[[gear.with]]\nid = \"audio/spatial-recognizer\"",
            "gear `audio/spatial-recognizer`: does not go into `audio/laser-mic`",
        ),
        (
            "id = \"vision/goggles\"\nrating = 6\n[[gear.with]]\nid = \"sensor/single\"\nrating = 3",
            "gear `sensor/single`: rating too high for `vision/goggles`",
        ),
        // Capacity 6 never fits a handheld housing (ruling).
        (
            "id = \"sensor/handheld-housing\"\nrating = 3\n\
             [[gear.with]]\nid = \"sensor/array\"\nrating = 3",
            "gear `sensor/handheld-housing`: parts need 6 Capacity, 3 available",
        ),
        (
            "id = \"sensor/handheld-housing\"\nrating = 1\n\
             [[gear.with]]\nid = \"sensor/single\"\nrating = 3\n\
             [[gear.with.with]]\nid = \"sensor/camera\"\nrating = 2",
            "gear `sensor/single`: `sensor/camera` is not at its rating",
        ),
    ] {
        let problems = kyra(&format!("[[gear]]\n{gear}")).check(&rules).texts();
        assert_eq!(problems, [problem], "{gear}");
    }
}

#[test]
fn gear_within_the_creation_limits() {
    let rules = rules();
    let lines = |level: &str, gear: &str| {
        let mut c = kyra(gear);
        if let Creation::Priority { level: l, .. } = &mut c.creation {
            *l = match level {
                "street" => Some(Level::Street),
                "prime" => Some(Level::Prime),
                _ => None,
            };
        }
        let report = c.creation_report(&rules);
        let lines = report
            .errors
            .texts()
            .into_iter()
            .chain(report.warnings.texts());
        lines.filter(|l| l.starts_with("gear")).collect::<Vec<_>>()
    };
    let over = |level, gear| -> Vec<String> {
        let mut lines = lines(level, gear);
        lines.retain(|l| l.contains("at most"));
        lines
    };
    // 10 / 4, 12 / 6 and 15 / 6; a rated device's Rating is its Device Rating.
    let link = "[[gear]]\nid = \"device/hermes-ikon\"";
    let too_good = "gear `device/hermes-ikon`: Device Rating 5, at most 4";
    assert_eq!(over("street", link), [too_good]);
    assert!(over("standard", link).is_empty());
    let noise = "[[gear]]\nid = \"device/white-noise-generator\"\nrating = 5";
    let too_good = "gear `device/white-noise-generator`: Device Rating 5, at most 4";
    assert_eq!(over("street", noise), [too_good]);
    let tutor = "[[gear]]\nid = \"software/tutorsoft\"\nrating = 5\ndetail = \"Con\"";
    assert!(over("street", tutor).is_empty());
    let deck = "[[gear]]\nid = \"device/shiawase-cyber-5\"";
    let too_rare = "gear `device/shiawase-cyber-5`: availability 15, at most 12";
    assert_eq!(over("standard", deck), [too_rare]);
    assert!(over("prime", deck).is_empty());

    // Resources D at street level: 15,000.
    let tools = |quantity| {
        format!("[[gear]]\nid = \"tool/shop\"\nskill = \"skill/armorer\"\nquantity = {quantity}")
    };
    let nothing = "gear: 15,000 nuyen unspent, only 5,000 carry over";
    assert_eq!(lines("street", ""), [nothing]);
    assert!(lines("street", &tools(2)).is_empty());
    let broke = "gear: 20,000 nuyen spent, 15,000 available";
    assert_eq!(lines("street", &tools(4)), [broke]);
}

#[test]
fn gear_paid_with_karma() {
    let rules = rules();
    let mut c = kyra("[[gear]]\nid = \"device/erika-elite\"\nquantity = 5");
    c.creation = Creation::PointBuy { level: None };
    // 12,500 nuyen at 2,000 each.
    c.pay_gear_with_karma(&rules);
    assert_eq!(c.gear_karma, 7);
    c.gear_karma = 20;
    c.pay_gear_with_karma(&rules);
    assert_eq!(c.gear_karma, 20);
    c.gear[0].quantity = 255;
    c.pay_gear_with_karma(&rules);
    assert_eq!(c.gear_karma, 225);
    assert_eq!(Character::from_toml(&c.to_toml().unwrap()), Ok(c));
}

#[test]
fn full_body_armor_with_its_options() {
    let rules = rules();
    let c = kyra(
        "[[gear]]\nid = \"armor/full-body-armor\"\n\
         [[gear.with]]\nid = \"armor/full-helmet\"\n[[gear.with.with]]\nid = \"device/trodes\"\n\
         [[gear.with]]\nid = \"armor/chemical-seal\"\n\
         [[gear.with]]\nid = \"armor/fire-resistance\"\nrating = 6\n\
         [[gear.with]]\nid = \"armor/insulation\"\nrating = 6",
    );
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    let armor = &c.gear[0];
    // The seal is a factory option without Capacity (ruling): 14 + 6R.
    assert_eq!(armor.capacity_used(&rules), 12);
    assert_eq!(armor.availability(&rules).number, 20);
    assert_eq!(armor.cost(&rules), 2000 + 500 + 70 + 3000 + 1500 + 1500);
    assert_eq!(Character::from_toml(&c.to_toml().unwrap()), Ok(c));
}

#[test]
fn devices_with_enhancements_and_sensors() {
    let rules = rules();
    let of = |gear: &str| cost_and_availability(&rules, gear);
    let contacts = "[[gear]]\nid = \"vision/contacts\"\nrating = 3\n\
        [[gear.with]]\nid = \"vision/smartlink\"\n\
        [[gear.with]]\nid = \"vision/enhancement\"\nrating = 2";
    let restricted = Some(Legality::Restricted);
    assert_eq!(of(contacts), (600 + 2000 + 1000, 6 + 4 + 4, restricted));
    let helmet = "[[gear]]\nid = \"armor/helmet\"\n[[gear.with]]\nid = \"device/trodes\"\n\
        [[gear.with]]\nid = \"vision/image-link\"\n[[gear.with]]\nid = \"audio/spatial-recognizer\"";
    assert_eq!(of(helmet), (100 + 70 + 25 + 1000, 2 + 4, None));
    // The functions are free, a camera among them holds the sensor's Rating.
    let wall = "[[gear]]\nid = \"sensor/wall-mounted-housing\"\nrating = 6\n\
        [[gear.with]]\nid = \"sensor/array\"\nrating = 4\n\
        [[gear.with.with]]\nid = \"sensor/ultrasound\"\n\
        [[gear.with.with]]\nid = \"sensor/camera\"\nrating = 4\n\
        [[gear.with.with.with]]\nid = \"vision/low-light\"\n\
        [[gear.with.with.with]]\nid = \"audio/enhancement\"\nrating = 3";
    assert_eq!(of(wall), (1500 + 4000 + 500 + 1500, 0, None));
}

#[test]
fn enhancements_worn_help_perception() {
    let rules = rules();
    let bonuses = |gear: &str| {
        let c = kyra(gear);
        assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
        let pool = c
            .dice_pool(&rules, &SkillId::new("skill/perception"), None)
            .unwrap();
        let given = |kind| -> Vec<_> {
            // Her specialization has no condition.
            let bonuses = of(&pool, kind).into_iter();
            bonuses.filter_map(|(when, n)| Some((when?, n))).collect()
        };
        (given(BonusKind::Limit), given(BonusKind::Dice))
    };
    let sharp = |device: &str, rating: u8| {
        format!(
            "[[gear]]\nid = \"{device}\"\nrating = 3\n\
             [[gear.with]]\nid = \"vision/enhancement\"\nrating = {rating}\n"
        )
    };
    let one = |when: &str, n| vec![(when.to_owned(), n)];
    let sight = |n| {
        (
            one("condition/noticing-by-sight", n),
            one("condition/noticing-by-sight", n),
        )
    };
    // Of two devices the better one counts, a camera is not worn.
    let both =
        sharp("vision/contacts", 1) + &sharp("vision/glasses", 2) + &sharp("vision/camera", 3);
    assert_eq!(bonuses(&both), sight(2));
    let taken_off =
        sharp("vision/glasses", 2).replacen("rating = 3", "rating = 3\nstowed = true", 1);
    assert_eq!(bonuses(&taken_off), (vec![], vec![]));
    let helmet =
        "[[gear]]\nid = \"armor/helmet\"\n[[gear.with]]\nid = \"audio/spatial-recognizer\"";
    let found = (
        one("condition/locating-a-sound", 2),
        one("condition/locating-a-sound", 2),
    );
    assert_eq!(bonuses(helmet), found);
    // The dice need WiFi.
    let offline = helmet.to_owned() + "\noffline = true";
    assert_eq!(bonuses(&offline), (found.0, vec![]));
    let wrong = kyra("[[gear]]\nid = \"cyber/datajack\"\noffline = true")
        .check(&rules)
        .texts();
    assert_eq!(wrong, ["gear `cyber/datajack`: has no WiFi to switch off"]);
    // A sensor in the goggles sees for itself.
    let sensor = "[[gear]]\nid = \"vision/goggles\"\nrating = 1\n\
        [[gear.with]]\nid = \"sensor/single\"\nrating = 2\n\
        [[gear.with.with]]\nid = \"sensor/camera\"\nrating = 2\n\
        [[gear.with.with.with]]\nid = \"vision/enhancement\"\nrating = 2";
    assert_eq!(bonuses(sensor), (vec![], vec![]));
}

#[test]
fn clothing_costs_what_was_paid() {
    let rules = rules();
    let cost = |price: &str| {
        kyra(&format!("[[gear]]\nid = \"clothing/clothing\"\n{price}")).nuyen_spent(&rules)
    };
    assert_eq!((cost(""), cost("price = 750\nquantity = 2")), (20, 1500));
}

#[test]
fn worn_armor_and_what_it_protects_from() {
    let rules = rules();
    // Kyra without armor of her own, at this Strength.
    let with = |strength: u8, gear: &str| {
        let mut c = kyra(gear);
        c.attributes.insert(Attribute::Strength, strength);
        c.attribute_points.clear();
        assert_eq!(c.check(&rules).texts(), Vec::<String>::new(), "{gear}");
        c
    };
    let bare = with(2, "").derived(&rules).armor;
    let armor = |c: &Character| c.derived(&rules).armor - bare;
    let item = |id: &str| format!("[[gear]]\nid = \"{id}\"\n");
    // Core p.169: of two layers the higher one counts.
    let layers = item("armor/actioneer-business-clothes") + &item("armor/urban-explorer-jumpsuit");
    assert_eq!(armor(&with(2, &layers)), 9);
    let stowed = layers.clone() + "stowed = true\n";
    assert_eq!(armor(&with(2, &stowed)), 8);
    // Core p.169: Strength 2 with a riot shield is 4 over, -2 Agility and Reaction.
    let caster = with(2, &item("armor/riot-shield"));
    let penalty = |c: &Character| {
        [Attribute::Agility, Attribute::Reaction, Attribute::Body]
            .map(|a| c.natural(&rules, a) - c.attribute(&rules, a))
    };
    assert_eq!((armor(&caster), penalty(&caster)), (2, [2, 2, 0]));
    // Strength 5 with shield and helmet is 3 over, -1.
    let wombat = with(5, &(item("armor/riot-shield") + &item("armor/helmet")));
    let expected = WornArmor {
        rating: 0,
        accessories: 8,
        bonus: 5,
        penalty: 1,
    };
    assert_eq!(wombat.worn_armor(&rules), expected);
    assert_eq!((armor(&wombat), penalty(&wombat)), (5, [1, 1, 0]));
    let mut dragon = wombat.clone();
    dragon.shifted = true;
    assert_eq!(penalty(&dragon), [0, 0, 0]);

    let protected = |id: &str, part: &str, rating: u8| {
        item(id) + &format!("[[gear.with]]\nid = \"{part}\"\nrating = {rating}\n")
    };
    let against = |test, gear: &str| {
        let c = with(2, gear);
        let mut resisting = conditional(&c.test_pool(&rules, test));
        resisting.retain(|(c, _)| c.starts_with("condition/resisting"));
        resisting.sort();
        resisting
    };
    let damped = with(
        2,
        &protected("armor/armor-jacket", "armor/thermal-damping", 3),
    );
    let sneaking = damped
        .dice_pool(&rules, &SkillId::new("skill/sneaking"), None)
        .unwrap();
    for kind in [BonusKind::Limit, BonusKind::Dice] {
        let hot = (Some("condition/sneaking-past-heat-detection".to_owned()), 3);
        assert!(of(&sneaking, kind).contains(&hot));
    }
    // The mod of the lower layer is only ballast.
    let coats = protected("armor/armor-jacket", "armor/fire-resistance", 2)
        + &protected("armor/lined-coat", "armor/fire-resistance", 5);
    let fire = |n| vec![("condition/resisting-fire".to_owned(), n)];
    assert_eq!(against(Test::DamageResistance, &coats), fire(2));
    // GRW p.453: a chemsuit over protected armor, the highest counts.
    let suits = protected("armor/armor-jacket", "armor/chemical-protection", 2)
        + "[[gear]]\nid = \"armor/chemsuit\"\nrating = 3\n[[gear]]\nid = \"armor/respirator\"\nrating = 6\n";
    let toxins = [
        (
            "condition/resisting-contact-and-inhalation-toxins".to_owned(),
            3,
        ),
        ("condition/resisting-inhalation-toxins".to_owned(), 6),
    ];
    assert_eq!(against(Test::ToxinResistance, &suits), toxins);
}

#[test]
fn tools_help_in_their_situations() {
    let rules = rules();
    let gear = |id: &str, more: &str| format!("[[gear]]\nid = \"{id}\"\n{more}\n");
    let bonuses = |gear: &str, skill: &str, kind: BonusKind, when: &str| {
        let c = kyra(gear);
        let pool = c.dice_pool(&rules, &skill.into(), None).unwrap();
        let of = pool.bonuses.iter().filter(|b| b.kind == kind);
        of.filter(|b| b.when == Some(when))
            .map(|b| b.by)
            .collect::<Vec<_>>()
    };
    // Core p.450: the limit always, the dice with WiFi only.
    let medkit = |more| gear("medical/medkit", more);
    let first_aid =
        |gear: &str, kind| bonuses(gear, "skill/first-aid", kind, "condition/using-a-medkit");
    assert_eq!(first_aid(&medkit("rating = 3"), BonusKind::Limit), [3]);
    assert_eq!(first_aid(&medkit("rating = 3"), BonusKind::Dice), [3]);
    let offline = medkit("rating = 3\noffline = true");
    assert_eq!(first_aid(&offline, BonusKind::Limit), [3]);
    assert!(first_aid(&offline, BonusKind::Dice).is_empty());
    // Core p.134: +2 for climbing with gear, whatever the gear.
    let climbing = gear("tool/climbing-gear", "") + &gear("tool/gecko-tape-gloves", "");
    let dice = bonuses(
        &climbing,
        "skill/gymnastics",
        BonusKind::Dice,
        "condition/climbing-with-gear",
    );
    assert_eq!(dice, [2]);
}

#[test]
fn what_is_built_in_does_not_go_in_again() {
    let rules = rules();
    let built_in = |host: &str, parts: &[&str]| {
        let parts = parts.iter();
        let parts = parts.map(|id| format!("[[gear.with]]\nid = \"{id}\"\n"));
        let gear = format!("[[gear]]\nid = \"{host}\"\n{}", parts.collect::<String>());
        let problems = kyra(&gear).check(&rules).texts();
        assert!(problems.len() < 2, "{problems:?}");
        problems.iter().any(|p| p.ends_with("is built in already"))
    };
    // Built-in features count like included items.
    assert!(built_in(
        "armor/urban-explorer-jumpsuit",
        &["medical/biomonitor"]
    ));
    assert!(!built_in("armor/armor-jacket", &["medical/biomonitor"]));
    assert!(built_in("weapon/fn-p93-praetor", &["tool/flashlight"]));
    assert!(!built_in("weapon/ak-97", &["tool/flashlight"]));
    assert!(built_in(
        "weapon/ares-desert-strike",
        &["accessory/shock-pad"]
    ));
    assert!(built_in("weapon/rpk-hmg", &["accessory/tripod"]));
    assert!(!built_in("weapon/rpk-hmg", &["accessory/bipod"]));
    assert!(!built_in("weapon/stoner-ares-m202", &["accessory/tripod"]));
    // Also by another part.
    assert!(built_in(
        "device/meta-link",
        &["device/sim-module", "device/hot-sim-module"]
    ));
    assert!(!built_in(
        "device/meta-link",
        &["device/hot-sim-module", "medical/biomonitor"]
    ));
}

#[test]
fn locks_flashlights_and_patches_cost_as_printed() {
    let rules = rules();
    let of = |gear: &str| cost_and_availability(&rules, gear);
    let maglock = "[[gear]]\nid = \"tool/maglock\"\nrating = 3\n\
        [[gear.with]]\nid = \"tool/maglock-biometric-reader\"\n\
        [[gear.with]]\nid = \"tool/anti-tamper-circuits\"\nrating = 2";
    assert_eq!(of(maglock), (1000, 9, None));
    // Core p.450: by itself, or in clothing or a commlink, whose availability it leaves alone.
    let monitor = |host: &str| {
        let part = "[[gear.with]]\nid = \"medical/biomonitor\"";
        of(&format!("[[gear]]\nid = \"{host}\"\n{part}"))
    };
    assert_eq!(of("[[gear]]\nid = \"medical/biomonitor\""), (300, 3, None));
    assert_eq!(monitor("device/meta-link"), (400, 2, None));
    assert_eq!(monitor("armor/armor-clothing"), (750, 2, None));
    let restricted = Some(Legality::Restricted);
    assert_eq!(monitor("armor/full-body-armor"), (2300, 14, restricted));
    let light = "[[gear]]\nid = \"weapon/ak-97\"\n[[gear.with]]\nid = \"tool/flashlight\"";
    let bare = of("[[gear]]\nid = \"weapon/ak-97\"").0;
    assert_eq!(of(light).0, bare + 25);
    assert_eq!(of("[[gear]]\nid = \"tool/flashlight\"").0, 25);
    let patch = "[[gear]]\nid = \"medical/tranq-patch\"\nrating = 10\nquantity = 2";
    assert_eq!(of(patch), (400, 20, None));
}

#[test]
fn weapons_cost_more_with_a_smartgun_system() {
    let rules = rules();
    let of = |gear: &str| cost_and_availability(&rules, gear);
    let internal = "[[gear.with]]\nid = \"accessory/smartgun-system-internal\"";
    let restricted = Some(Legality::Restricted);
    // The weapon's price once more, and its availability +2R.
    let taser = format!("[[gear]]\nid = \"weapon/yamaha-pulsar\"\n{internal}");
    assert_eq!(of(&taser), (360, 2, restricted));
    let ak = format!(
        "[[gear]]\nid = \"weapon/ak-97\"\nquantity = 2\n{internal}\n\
         [[gear.with]]\nid = \"accessory/spare-clip\"\nquantity = 3"
    );
    assert_eq!(of(&ak), (3830, 6, restricted));
}

#[test]
fn accessories_need_a_mount_each() {
    let rules = rules();
    let problems = |weapon: &str, parts: &[&str]| {
        let parts = parts.iter();
        let parts = parts.map(|id| format!("[[gear.with]]\nid = \"{id}\"\n"));
        let gear = format!("[[gear]]\nid = \"{weapon}\"\n{}", parts.collect::<String>());
        kyra(&gear).check(&rules).texts()
    };
    let none = Vec::<String>::new();
    // The laser sight makes room on top by going below, in any order.
    assert_eq!(
        problems(
            "weapon/ak-97",
            &["accessory/laser-sight", "vision/imaging-scope"]
        ),
        none
    );
    assert_eq!(
        problems(
            "weapon/ak-97",
            &["vision/imaging-scope", "accessory/laser-sight"]
        ),
        none
    );
    let ak = "[[gear]]\nid = \"weapon/ak-97\"\n[[gear.with]]\nid = \"accessory/laser-sight\"\n\
              [[gear.with]]\nid = \"vision/imaging-scope\"";
    let ak = kyra(ak);
    let mounts = ak.gear[0].mounts(&rules).unwrap().into_iter();
    let mounts: Vec<_> = mounts.map(|(m, p)| (m, p.map(|p| &*p.id))).collect();
    let on = [
        (Mount::Top, Some("vision/imaging-scope")),
        (Mount::Barrel, None),
        (Mount::Under, Some("accessory/laser-sight")),
    ];
    assert_eq!(mounts, on);
    let full = |weapon| vec![format!("gear `{weapon}`: more accessories than mounts")];
    let three = [
        "accessory/laser-sight",
        "vision/imaging-scope",
        "accessory/bipod",
    ];
    assert_eq!(problems("weapon/ak-97", &three), full("weapon/ak-97"));
    let two = ["accessory/laser-sight", "vision/imaging-scope"];
    assert_eq!(
        problems("weapon/colt-america-l36", &two),
        full("weapon/colt-america-l36")
    );
    // What is built in uses none (Core p.417, GRW p.419).
    assert_eq!(
        problems("weapon/browning-ultra-power", &["vision/imaging-scope"]),
        none
    );
    for (weapon, part) in [
        ("weapon/streetline-special", "accessory/laser-sight"),
        ("weapon/yamaha-pulsar", "accessory/gas-vent-system"),
        ("weapon/ruger-super-warhawk", "accessory/silencer"),
        ("weapon/defiance-t-250", "accessory/silencer"),
        ("weapon/remington-950", "accessory/bipod"),
        ("weapon/bow", "accessory/laser-sight"),
        ("weapon/ares-predator-v", "accessory/light-fire-silencer"),
    ] {
        let misfit = format!("gear `{part}`: does not go into `{weapon}`");
        assert!(problems(weapon, &[part]).contains(&misfit), "{weapon}");
    }
}

#[test]
fn ammunition_is_for_a_class_of_weapons() {
    let rules = rules();
    let problem = |gear: &str| kyra(&format!("[[gear]]\n{gear}")).check(&rules).texts();
    assert!(problem("id = \"ammo/apds\"\nclass = \"assault-rifles\"").is_empty());
    assert_eq!(
        problem("id = \"ammo/apds\""),
        ["gear `ammo/apds`: needs a class"]
    );
    assert_eq!(
        problem("id = \"ammo/tracer-rounds\"\nclass = \"shotguns\""),
        ["gear `ammo/tracer-rounds`: not made for shotguns"]
    );
    assert_eq!(
        problem("id = \"ammo/taser-darts\"\nclass = \"tasers\""),
        ["gear `ammo/taser-darts`: takes no class"]
    );
}

#[test]
fn ratings_above_six_are_beyond_creation() {
    let rules = rules();
    let excess = |rating| {
        let bow = format!("[[gear]]\nid = \"weapon/bow\"\nrating = {rating}");
        let c = kyra(&bow);
        c.gear_excess(&rules, &c.gear[0])
    };
    assert_eq!(excess(6), None);
    assert_eq!(excess(7).unwrap(), "Rating 7, at most 6");
}

/// What the user ruled on 2026-12-29.
#[test]
fn some_items_are_used_up() {
    let rules = rules();
    let used_up = |id: &str| rules.gear.iter().find(|g| g.id == id).unwrap().used_up;
    for id in [
        "ammo/apds",
        "weapon/injection-arrow",
        "explosive/gas-grenade",
        "explosive/detonator-cap",
        "drug/jazz",
        "medical/chem-patch",
        "magic/reagents",
        "tool/miniwelder-fuel",
    ] {
        assert!(used_up(id), "{id}");
    }
    for id in [
        "weapon/shuriken",
        "weapon/bow",
        "explosive/flash-pak",
        "medical/medkit",
        "tool/miniwelder",
        "tool/catalyst-stick",
        "magic/magical-lodge-materials",
    ] {
        assert!(!used_up(id), "{id}");
    }
}

#[test]
fn packs_count_each_item() {
    let rules = rules();
    let c = kyra("[[gear]]\nid = \"device/stealth-tags\"\nquantity = 2");
    assert_eq!(c.gear[0].amount(&rules), 20);
}

#[test]
fn restricted_gear_covers_one_item_at_creation() {
    let rules = rules();
    let armor = "[[gear]]\nid = \"armor/full-body-armor\"\n";
    let sealed = format!("{armor}[[gear.with]]\nid = \"armor/chemical-seal\"\n");
    let stick = "[[gear]]\nid = \"identity/ebony-credstick\"\n";
    let quality = |item: &str| {
        let detail = format!("detail = {{ custom = \"{item}\" }}");
        format!("[[quality]]\nid = \"quality/restricted-gear\"\n{detail}\n")
    };
    let beyond = |text: &str| {
        let c = kyra(text);
        let gear = c.gear.iter();
        gear.filter(|p| c.gear_excess(&rules, p).is_some()).count()
    };
    let one = quality("Armor");
    assert_eq!(beyond(armor), 1);
    assert_eq!(beyond(&format!("{armor}{one}")), 0);
    // 14 + 6: what adds to an item is no second one.
    assert_eq!(beyond(&format!("{sealed}{one}")), 0);
    assert_eq!(beyond(&format!("{armor}{stick}{one}")), 2);
    assert_eq!(beyond(&format!("{armor}quantity = 2\n{one}")), 1);

    let twice = kyra(&(one + &quality("Deck")));
    let twice = twice.check(&rules).texts();
    let most = "quality `quality/restricted-gear`: at most 10 Karma in all";
    assert!(twice.iter().any(|e| e == most), "{twice:?}");
}
