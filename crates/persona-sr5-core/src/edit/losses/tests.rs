use super::*;
use crate::character::Formula;

#[test]
fn names_what_an_edit_drops() {
    let (rules, mut c) = rules_and_human();
    let lost = |c: &Character, set: &dyn Fn(&mut Character)| {
        let mut after = c.clone();
        set(&mut after);
        losses(&rules, c, &after)
    };
    c.knowledge.push(KnowledgePick {
        name: Picked::listed("knowledge-skill/law"),
        kind: KnowledgeKind::Academic,
        rating: Some(4),
        ..Default::default()
    });
    assert!(lost(&c, &|c| remove_knowledge(c, 0)).is_empty());
    c.qualities.push(QualityPick {
        id: "quality/aptitude".into(),
        knowledge: Some(Picked::listed("knowledge-skill/law")),
        ..Default::default()
    });
    assert_eq!(lost(&c, &|c| remove_knowledge(c, 0)), ["Aptitude"]);
    // Removing the quality itself is what the user asked for.
    assert!(lost(&c, &|c| drop(c.qualities.remove(0))).is_empty());

    // A new number of tasks loses no sprite.
    let sprite = |tasks| SpritePick {
        id: "sprite/data".into(),
        tasks,
    };
    c.magic = Some(Magic {
        kind: "magic-type/technomancer".into(),
        sprites: vec![sprite(2)],
        ..Default::default()
    });
    let tasks = |c: &mut Character| c.magic.as_mut().unwrap().sprites = vec![sprite(1)];
    assert!(lost(&c, &tasks).is_empty());
    let mundane = |c: &mut Character| set_magic_type(&rules, c, None);
    assert_eq!(lost(&c, &mundane), ["Data Sprite"]);
    c.magic = None;

    // A new type keeps the spells, no type drops them.
    set_magic_type(&rules, &mut c, Some(ADEPT.into()));
    assert!(lost(&c, &|c| set_magic_type(&rules, c, None)).is_empty());
    set_mentor(&rules, &mut c, &MENTOR_SPIRIT, Some("mentor/shark".into()));
    let magic = c.magic.as_mut().unwrap();
    magic.spells.push(Formula {
        id: "spell/fireball".into(),
        ..Default::default()
    });
    magic.powers = vec![PowerPick {
        id: "adept-power/killing-hands".into(),
        mentor: true,
        ..Default::default()
    }];
    let kind = |c: &mut Character| set_magic_type(&rules, c, Some(MYSTIC_ADEPT.into()));
    assert!(lost(&c, &kind).is_empty());
    let none = lost(&c, &|c| set_magic_type(&rules, c, None));
    assert_eq!(none, ["Fireball", "Killing Hands"]);
    let mentor = |c: &mut Character| set_mentor(&rules, c, &MENTOR_SPIRIT, None);
    assert_eq!(lost(&c, &mentor), ["Killing Hands"]);
    // A Way replaces another on purpose, but not the Mentor Spirit.
    set_way(
        &rules,
        &mut c,
        Some(&QualityId::new("quality/warriors-way")),
    );
    let way = |c: &mut Character| set_way(&rules, c, Some(&QualityId::new("quality/beasts-way")));
    assert_eq!(lost(&c, &way), ["Mentor Spirit", "Killing Hands"]);
    set_way(&rules, &mut c, Some(&QualityId::new("quality/beasts-way")));
    set_mentor(
        &rules,
        &mut c,
        &QualityId::new("quality/beasts-way"),
        Some("mentor/cat".into()),
    );
    let way = |c: &mut Character| set_way(&rules, c, None);
    assert_eq!(lost(&c, &way), ["Mentor Cat"]);

    // A new metatype asks about ranks above its maximum, not about a lower start.
    c.attributes.insert(Attribute::Agility, 2);
    c.attribute_points.insert(Attribute::Agility, 1);
    let elf = |c: &mut Character| set_metatype(&rules, c, "metatype/elf".into());
    assert!(lost(&c, &elf).is_empty());
    c.attributes.insert(Attribute::Logic, 6);
    let troll = |c: &mut Character| set_metatype(&rules, c, "metatype/troll".into());
    assert_eq!(lost(&c, &troll), ["Logic: 1 rank above the new maximum 5"]);
    let mut from_troll = c.clone();
    troll(&mut from_troll);
    let human = |c: &mut Character| set_metatype(&rules, c, "metatype/human".into());
    assert!(lost(&from_troll, &human).is_empty());
    c.attribute_points.clear();

    // Point-buy has no points.
    c.attribute_points.insert(Attribute::Body, 1);
    c.creation = Creation::Priority {
        level: Some(Level::Street),
        priorities: Priorities {
            metatype: Priority::D,
            attributes: Priority::A,
            magic: Priority::C,
            skills: Priority::B,
            resources: Priority::E,
        },
    };
    let method = |c: &mut Character| set_method(&rules, c, CreationMethod::PointBuy);
    assert_eq!(
        lost(&c, &method),
        ["Priorities", "Play level Street", "Attribute points"]
    );
    // A new magic letter brings its own free skills.
    c.magic.as_mut().unwrap().free_skills = vec!["skill/pistols".into()];
    let letter = |c: &mut Character| set_priority(&rules, c, |p| &mut p.magic, Priority::B);
    assert_eq!(lost(&c, &letter), ["Free skill Pistols"]);

    let power = &rules.drake_powers[0].id;
    c.qualities = vec![QualityPick {
        id: "quality/drake".into(),
        drake_type: Some("drake-type/western".into()),
        drake_powers: [(power.clone(), 1)].into(),
        ..Default::default()
    }];
    let drake = |c: &mut Character| set_dracomorphosis(&rules, c, None);
    assert_eq!(
        lost(&c, &drake),
        [display_name(&rules, Category::DrakePowers, power)]
    );
}
