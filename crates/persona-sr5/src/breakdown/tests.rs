use super::*;
use persona_sr5_core::character::{BasePart, Striking};

#[test]
fn numbers_are_explained() {
    let (rules, human) = rules_and_human();
    let picks = "[[quality]]\nid = \"quality/catlike\"\n[[gear]]\nid = \"vision/glasses\"\nrating = 3\n\
        [[gear.with]]\nid = \"vision/enhancement\"\nrating = 2\n";
    let mut c = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
    c.attributes = NATURAL.map(|a| (a, 3)).into();
    assert_eq!(c.check(&rules), Vec::new());
    let text = |skill: &str| {
        let pool = c.dice_pool(&rules, &skill.into(), None).unwrap();
        (sum_text(&pool.base), bonus_groups(&rules, &pool.bonuses))
    };
    let group = |condition: Option<&str>, source: &str, by: &str| BonusGroup {
        condition: condition.map(str::to_owned),
        bonuses: vec![(source.to_owned(), by.to_owned())],
    };
    assert_eq!(
        text("skill/sneaking"),
        (
            "Agility 3 - 1 untrained".to_owned(),
            vec![group(None, "Catlike", "+2 dice")]
        )
    );
    let marked = |skill: &str| {
        let pool = c.dice_pool(&rules, &skill.into(), None).unwrap();
        Breakdown::pool(&rules, skill.into(), &pool).marked
    };
    assert_eq!(
        (marked("skill/sneaking"), marked("skill/perception")),
        (false, true)
    );
    let (_, seeing) = text("skill/perception");
    let source = "Vision enhancement 2 (Glasses)";
    let expected = BonusGroup {
        condition: Some("Noticing by sight".to_owned()),
        bonuses: ["+2 dice", "+2 limit"]
            .map(|by| (source.to_owned(), by.to_owned()))
            .to_vec(),
    };
    assert_eq!(seeing, [expected]);
    assert_eq!(
        base_text(&c.limit(&rules, Limit::Social).base),
        "(2 × Charisma 3 + Willpower 3 + Essence 6) / 3, rounded up"
    );
    let part = BasePart::Essence(c.essence(&rules));
    assert_eq!(sum_text(&[(part, 6)]), "Essence 6");
    assert_eq!(sum_text(&[(part, 7)]), "Essence 7 (from 6)");
}

#[test]
fn bonuses_for_some_tests_are_named() {
    let (rules, human) = rules_and_human();
    let picks = "[[quality]]\nid = \"quality/codeslinger\"\nmatrix-action = \"matrix-action/brute-force\"\n\
        [[quality]]\nid = \"quality/toughness\"\n\
        [[skill]]\nid = \"skill/cybercombat\"\nrating = 1\n";
    let mut c = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
    c.attributes = NATURAL.map(|a| (a, 3)).into();
    let pool = c
        .dice_pool(&rules, &SkillId::new("skill/cybercombat"), None)
        .unwrap();
    let of = Breakdown::pool(&rules, "Cybercombat".into(), &pool);
    assert_eq!((&*of.total, of.marked), ("4", true));
    let action = BonusGroup {
        condition: Some("Brute Force".into()),
        bonuses: vec![("Codeslinger".into(), "+2 dice".into())],
    };
    assert_eq!(of.groups, [action]);

    // What a value beside the dice has needs no mark.
    let general = Bonus {
        kind: BonusKind::Limit,
        scope: Scope::All,
        when: None,
        by: 1,
        source: Source::Quality(&c.qualities[1]),
    };
    let limited = |when| DicePool {
        base: Vec::new(),
        bonuses: vec![Bonus {
            when,
            ..general.clone()
        }],
    };
    let marked = |when, counted: &[BonusKind]| {
        Breakdown::pool_beside(&rules, String::new(), &limited(when), counted).marked
    };
    assert!(marked(None, &[BonusKind::Damage]));
    assert!(!marked(None, &[BonusKind::Limit]));
    assert!(marked(
        Some("condition/coaxing-a-vehicle"),
        &[BonusKind::Limit]
    ));

    // A soft beats the skill, but not what it is specialized in.
    let picks = "[[gear]]\nid = \"cyber/skilljack\"\nrating = 3\n\
        [[gear]]\nid = \"cyber/skillwires\"\nrating = 3\noffline = true\n\
        [[gear]]\nid = \"software/activesoft\"\nrating = 3\nskill = \"skill/pistols\"\n\
        [[skill]]\nid = \"skill/pistols\"\nrating = 2\nspecializations = [\"semi-automatics\"]\n";
    let mut chipped = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
    chipped.attributes = NATURAL.map(|a| (a, 3)).into();
    let specialized = |c: &Character| {
        let pool = c
            .dice_pool(&rules, &SkillId::new("skill/pistols"), None)
            .unwrap();
        let group = bonus_groups(&rules, &pool.bonuses).remove(0);
        (pool.total(), group.condition.unwrap(), group.bonuses)
    };
    let dice = |by: &str| vec![("Pistols".to_owned(), by.to_owned())];
    let instead = "Semi-Automatics, learned instead (Edge)".to_owned();
    assert_eq!(specialized(&chipped), (6, instead, dice("+1 die")));
    chipped.gear.clear();
    let expected = (5, "Semi-Automatics".to_owned(), dice("+2 dice"));
    assert_eq!(specialized(&chipped), expected);

    let arm = Striking::Limb(LimbPlace::Arm, Some(Side::Left));
    let off_hand = [
        (BasePart::Rating, 3),
        (BasePart::LimbAttribute(Attribute::Agility, arm), 5),
        (BasePart::OffHand, -2),
    ];
    assert_eq!(
        sum_text(&off_hand),
        "Rating 3 + Agility 5 (left arm) - 2 off hand"
    );

    let monitor = c.monitor(&rules, Attribute::Body);
    assert_eq!(base_text(&monitor.base), "8 + Body 3 / 2, rounded up");
    let in_german = Language::German.during(|| {
        let by = by_text(BonusKind::InitiativeDice, 1);
        [sum_text(&off_hand), base_text(&monitor.base), by]
    });
    assert_eq!(
        in_german,
        [
            "Stufe 3 + Geschicklichkeit 5 (Arm links) - 2 Nebenhand",
            "8 + Konstitution 3 / 2, aufgerundet",
            "+1W6",
        ]
    );
    assert_eq!(monitor.total(), 10);
}
