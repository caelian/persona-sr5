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
            power_points: 0,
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
        "id = \"allergy\"\ndetail = \"Pollen\"\n\n[quality.parts]\nprevalence = \"common\"\nseverity = \"mild\"",
        "id = \"addiction\"\nparts = { severity = \"burnout\" }",
    );
    let addicted = Character::from_toml(&addicted).unwrap();
    assert_eq!(addicted.karma(&rules).negative_qualities, 25);
}

#[test]
fn karma_point_buy() {
    let rules = rules();
    let character = Character::from_toml(BRICK).unwrap();
    assert_eq!(character.check(&rules), Vec::<String>::new());
    assert_eq!(
        character.karma(&rules),
        Karma {
            metatype: 90,
            magic_type: 0,
            spells: 0,
            complex_forms: 0,
            power_points: 0,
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
    let no_longarms = BRICK.replace("[[skill]]\nid = \"longarms\"\nrating = 5\n\n", "");
    assert_eq!(active(&no_longarms), 42 + 30 + 6);
    let priority = BRICK.replace(
        "method = \"point-buy\"",
        "method = \"priority\"\npriorities = { metatype = \"A\", attributes = \"B\", magic = \"E\", skills = \"C\", resources = \"D\" }",
    );
    assert_eq!(active(&priority), 42 + 30 + 30 + 6);
}
