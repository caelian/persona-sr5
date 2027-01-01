use super::*;

#[test]
fn a_priority_letter_swaps_columns() {
    let (rules, mut c) = rules_and_human();
    let mut letters = Priorities {
        metatype: Priority::D,
        attributes: Priority::A,
        magic: Priority::E,
        skills: Priority::B,
        resources: Priority::C,
    };
    let creation = |priorities| Creation::Priority {
        level: None,
        priorities,
    };
    c.creation = creation(letters);
    set_priority(&rules, &mut c, |p| &mut p.metatype, Priority::B);
    (letters.metatype, letters.skills) = (Priority::B, Priority::D);
    assert_eq!(c.creation, creation(letters));
    // The same letter again changes nothing.
    set_priority(&rules, &mut c, |p| &mut p.metatype, Priority::B);
    assert_eq!(c.creation, creation(letters));

    // Sum to Ten may repeat letters.
    let creation = |priorities| Creation::SumToTen {
        level: None,
        priorities,
    };
    c.creation = creation(letters);
    set_priority(&rules, &mut c, |p| &mut p.magic, Priority::B);
    letters.magic = Priority::B;
    assert_eq!(c.creation, creation(letters));
}

#[test]
fn a_new_method_keeps_the_rating_left_by_essence_loss() {
    let (rules, human) = rules_and_human();
    let implants = "[[gear]]\nid = \"cyber/control-rig\"\nrating = 2\n";
    let mut c = Character::from_toml(&(human.to_toml().unwrap() + implants)).unwrap();
    c.magic = Some(Magic {
        kind: "magic-type/adept".into(),
        ..Magic::default()
    });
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
    let magic = Attribute::Magic;
    // Start 2, lost 2, raised to 3 with Karma.
    c.attributes.insert(magic, 5);
    assert_eq!(c.natural(&rules, magic), 3);
    set_method(&rules, &mut c, CreationMethod::PointBuy);
    // Point-buy starts at 1, so the loss takes less off what was bought.
    assert_eq!((c.natural(&rules, magic), c.attributes[&magic]), (3, 4));
}
