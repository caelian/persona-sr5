use super::*;

#[test]
fn karma_budget_totals() {
    let rules = rules();
    let budget = |text: &str| Character::from_toml(text).unwrap().karma_budget(&rules);
    // Totals worked by hand in creation_point_buy_budgets / creation_priority_karma.
    assert_eq!(budget(BRICK), (285, 800));
    assert_eq!(budget(PRIORITY), (11, 13));
}

#[test]
fn karma_buys_nuyen() {
    let rules = rules();
    let has = |c: &Character, error: &str| {
        let errors = c.creation_report(&rules).errors.texts();
        errors.iter().any(|e| e == error)
    };
    // Street level, Resources D.
    let mut kyra = Character::from_toml(PRIORITY).unwrap();
    assert_eq!(kyra.nuyen(&rules), 15_000);
    kyra.gear_karma = 5;
    assert_eq!(kyra.nuyen(&rules), 25_000);
    assert_eq!(kyra.karma_budget(&rules), (16, 13));
    let error = "nuyen: 6 Karma converted, at most 5";
    assert!(!has(&kyra, error));
    kyra.gear_karma = 6;
    assert!(has(&kyra, error));

    let mut brick = Character::from_toml(BRICK).unwrap();
    assert_eq!(brick.nuyen(&rules), 0);
    brick.gear_karma = 225;
    assert_eq!(brick.nuyen(&rules), 450_000);
    assert_eq!(brick.karma_budget(&rules), (510, 800));
    assert_eq!(Character::from_toml(&brick.to_toml().unwrap()), Ok(brick));
}

#[test]
fn karma_priority_fixture() {
    let rules = rules();
    let character = Character::from_toml(PRIORITY).unwrap();
    assert_eq!(
        character.karma(&rules),
        Karma {
            metatype: 0,
            magic_type: 0,
            spells: 0,
            complex_forms: 0,
            sprites: 0,
            power_points: 0,
            initiation: 0,
            magical_groups: 0,
            enhancements: 0,
            foci: 0,
            gear: 0,
            attributes: 0,
            active_skills: 0,
            // Perception's, bought with Karma.
            specializations: 7,
            knowledge: 0,
            contacts: 6,
            positive_qualities: 14,
            drake: 0,
            negative_qualities: 10,
            swapped_spells: 0,
        }
    );

    let addicted = PRIORITY.replace(
        "id = \"quality/allergy\"\n\n[quality.parts]\nprevalence = \"common\"\nseverity = \"mild\"\n\n[quality.detail]\ncustom = \"Pollen\"",
        "id = \"quality/addiction\"\nparts = { severity = \"burnout\" }",
    );
    let addicted = Character::from_toml(&addicted).unwrap();
    assert_eq!(addicted.karma(&rules).negative_qualities, 25);
}

#[test]
fn karma_point_buy() {
    let rules = rules();
    let character = Character::from_toml(BRICK).unwrap();
    assert_eq!(character.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(
        character.karma(&rules),
        Karma {
            metatype: 90,
            magic_type: 0,
            spells: 0,
            complex_forms: 0,
            sprites: 0,
            power_points: 0,
            initiation: 0,
            magical_groups: 0,
            enhancements: 0,
            foci: 0,
            gear: 0,
            attributes: 75,
            // Group 5 x (1..=5) = 75, Automatics 12, Unarmed Combat 6.
            active_skills: 93,
            specializations: 14,
            knowledge: 6,
            contacts: 6,
            positive_qualities: 14,
            drake: 0,
            negative_qualities: 10,
            swapped_spells: 0,
        }
    );
}

#[test]
fn karma_splits_groups_for_point_buy_only() {
    let rules = rules();
    let active = |text: &str| {
        Character::from_toml(text)
            .unwrap()
            .karma(&rules)
            .active_skills
    };
    let no_longarms = BRICK.replace("[[skill]]\nid = \"skill/longarms\"\nrating = 5\n\n", "");
    assert_eq!(active(&no_longarms), 42 + 30 + 6);
    let priority = BRICK.replace(
        "method = \"point-buy\"",
        "method = \"priority\"\npriorities = { metatype = \"A\", attributes = \"B\", magic = \"E\", skills = \"C\", resources = \"D\" }",
    );
    assert_eq!(active(&priority), 42 + 30 + 30 + 6);
}

#[test]
fn a_metavariant_costs_its_own_karma() {
    let rules = rules();
    let mut c = Character::from_toml(BRICK).unwrap();
    c.metatype = "metatype/fomorian".into();
    assert_eq!(c.karma(&rules).metatype, 100);
    let mut c = Character::from_toml(PRIORITY).unwrap();
    let (before, _) = c.karma_budget(&rules);
    let attributes = c.karma(&rules).attributes;
    c.metatype = "metatype/wakyambi".into();
    assert_eq!(c.karma(&rules).metatype, 12);
    let (after, _) = c.karma_budget(&rules);
    let more = i64::from(c.karma(&rules).attributes) - i64::from(attributes);
    assert_eq!(after - before, 12 + more);
}
