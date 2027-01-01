use super::*;

#[test]
fn new_ranks_take_free_points() {
    let (rules, mut c) = rules_and_human();
    c.attributes = NATURAL.map(|a| (a, 1)).into();
    let body = Attribute::Body;
    let points = |c: &Character, a| c.attribute_points.get(&a).copied().unwrap_or(0);
    // Point-buy has none.
    rate_attribute(&rules, &mut c, body, 1, 3);
    assert_eq!(points(&c, body), 0);
    // E gives 12 attribute points, D gives a human 3 special ones.
    c.creation = Creation::Priority {
        level: None,
        priorities: Priorities {
            metatype: Priority::D,
            attributes: Priority::E,
            magic: Priority::A,
            skills: Priority::B,
            resources: Priority::C,
        },
    };
    // Ranks already paid with Karma stay that way.
    rate_attribute(&rules, &mut c, body, 1, 4);
    assert_eq!(points(&c, body), 1);
    c.attribute_points.insert(Attribute::Agility, 9);
    rate_attribute(&rules, &mut c, Attribute::Logic, 1, 6);
    assert_eq!(points(&c, Attribute::Logic), 2);
    rate_attribute(&rules, &mut c, Attribute::Edge, 2, 6);
    assert_eq!(points(&c, Attribute::Edge), 3);
    // Karma ranks go first.
    rate_attribute(&rules, &mut c, Attribute::Logic, 1, 3);
    assert_eq!(points(&c, Attribute::Logic), 2);
    // A broken file's points don't overflow.
    c.attribute_points.insert(Attribute::Edge, u8::MAX);
    c.spend_points(&rules, "special attribute points", 1, |c| {
        *c.attribute_points.get_mut(&Attribute::Edge).unwrap() += 1
    });
    assert_eq!(points(&c, Attribute::Edge), u8::MAX);
}

#[test]
fn magic_is_rated_with_its_essence_loss() {
    let (rules, mut c) = rules_and_human();
    c.magic = Some(Magic {
        kind: "magic-type/adept".into(),
        ..Magic::default()
    });
    let magic = Attribute::Magic;
    c.attributes.insert(magic, 1);
    // 2.5 Essence lost: 3 points, of which the start covers 1.
    let implants = "[[gear]]\nid = \"cyber/control-rig\"\nrating = 2\n\
        [[gear]]\nid = \"cyber/cybereyes\"\nrating = 4\n";
    let mut c = Character::from_toml(&(c.to_toml().unwrap() + implants)).unwrap();
    for rating in [3, 1, 0, 2] {
        rate_attribute(&rules, &mut c, magic, 1, rating);
        assert_eq!(c.natural(&rules, magic), rating);
        assert_eq!(c.attributes[&magic], rating + 1);
    }
    // Special points fill the rest of the hole before they add a rank.
    let mut c = c.clone();
    c.creation = Creation::Priority {
        level: None,
        priorities: Priorities {
            metatype: Priority::A,
            attributes: Priority::B,
            magic: Priority::D,
            skills: Priority::C,
            resources: Priority::E,
        },
    };
    let start = c.magic_start(&rules).unwrap().1;
    assert!(start < 3);
    c.attributes.insert(magic, start);
    c.attribute_points.clear();
    rate_attribute(&rules, &mut c, magic, start, 2);
    assert_eq!(c.natural(&rules, magic), 2);
    assert_eq!(c.attribute_points[&magic], 3 - start + 2);
    assert_eq!(c.attribute_karma(&rules, magic), 0);
    rate_attribute(&rules, &mut c, magic, start, 1);
    assert_eq!(c.natural(&rules, magic), 1);
    assert_eq!(c.attribute_points[&magic], 3 - start + 1);
}

#[test]
fn a_new_metatype_moves_the_ratings_with_its_start() {
    let (rules, mut c) = rules_and_human();
    c.attributes = NATURAL.map(|a| (a, 3)).into();
    c.attributes.insert(Attribute::Logic, 6);
    c.attribute_points = [(Attribute::Logic, 5), (Attribute::Body, 2)].into();
    set_metatype(&rules, &mut c, "metatype/troll".into());
    let troll = rules.metatype("metatype/troll").unwrap();
    let range = |a| troll.attributes.get(a).unwrap();
    let logic = range(Attribute::Logic);
    assert!(logic.max < 6);
    assert_eq!(c.attributes[&Attribute::Logic], logic.max);
    assert_eq!(c.attribute_points[&Attribute::Logic], logic.max - logic.min);
    // The two ranks and their points stay.
    let body = range(Attribute::Body).min + 2;
    assert_eq!(c.attributes[&Attribute::Body], body);
    assert_eq!(c.attribute_points[&Attribute::Body], 2);
    // Back to human, only the rank above the troll's maximum is gone.
    let mut human = c.clone();
    set_metatype(&rules, &mut human, "metatype/human".into());
    assert_eq!(human.attributes[&Attribute::Body], 3);
    assert_eq!(human.attributes[&Attribute::Logic], 5);

    // Exceptional Attribute raises the maximum by one.
    c.attributes.insert(Attribute::Logic, 6);
    c.qualities.push(QualityPick {
        id: "quality/exceptional-attribute".into(),
        attribute: Some(Attribute::Logic),
        ..Default::default()
    });
    set_metatype(&rules, &mut c, "metatype/troll".into());
    assert_eq!(c.attributes[&Attribute::Logic], logic.max + 1);
}
