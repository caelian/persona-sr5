use super::*;

const EXTRA_SKILLS: &str = "[[skill]]\nid = \"skill/perception\"\nrating = 6\n\n\
    [[skill]]\nid = \"skill/sneaking\"\nrating = 6\n\n\
    [[skill]]\nid = \"skill/gymnastics\"\nrating = 6\n\n[[knowledge]]\nname = \"knowledge-skill/english\"";

#[test]
fn convert_brick() {
    use Priority::*;
    let rules = rules();
    // Covered Karma: Edge 2 = 10 (troll special points at A only), Body 6-7 = 65
    // (any letter), skills 42 + 30 + 30 + 6 + two specs 14 = 122 (A-D; E's
    // 18 points leave Unarmed Combat, 6). Best 197 with metatype A; on the
    // tie the better Resources letter wins, then the first in A-E order.
    let brick = converted(&rules, BRICK, false);
    let p = priorities([A, C, D, B]);
    assert_eq!(
        brick.creation,
        Creation::Priority {
            level: None,
            priorities: p
        }
    );
    let attributes = [(Attribute::Body, 2), (Attribute::Edge, 1)];
    assert_eq!(brick.attribute_points, BTreeMap::from(attributes));
    assert!(brick.skill_groups.is_empty());
    let skills = [
        ("skill/automatics", 6, 1),
        ("skill/longarms", 5, 0),
        ("skill/pistols", 5, 1),
        ("skill/unarmed-combat", 2, 0),
    ];
    assert_eq!(points(&brick), skills);
    let karma = brick.karma(&rules);
    assert_eq!(
        karma.attributes + karma.active_skills + karma.specializations,
        0
    );

    // Metatype A costs 4: Resources A needs attributes + skills to cost 2.
    let brick = converted(&rules, BRICK, true);
    let p = priorities([A, D, D, A]);
    assert_eq!(
        brick.creation,
        Creation::SumToTen {
            level: None,
            priorities: p
        }
    );
    assert_eq!(points(&brick), skills);

    // Edge at minimum, 38 skill points: skills A covers all, B loses 6, so
    // skills take A and the troll, at A or B only, takes B.
    let busy = BRICK.replace("edge = 2", "edge = 1").replace(
        "[[knowledge]]\nname = \"knowledge-skill/english\"",
        EXTRA_SKILLS,
    );
    let busy = converted(&rules, &busy, false);
    let p = priorities([B, D, A, C]);
    assert_eq!(
        busy.creation,
        Creation::Priority {
            level: None,
            priorities: p
        }
    );
}

#[test]
fn convert_pays_nuyen_with_resources() {
    let rules = rules();
    let mut brick = Character::from_toml(BRICK).unwrap();
    // Resources A pays 225 Karma, more than any other column covers.
    brick.gear_karma = 225;
    brick.convert_from_point_buy(&rules, false);
    assert_eq!((brick.gear_karma, brick.nuyen(&rules)), (0, 450_000));
    // Resources B pays 137 of 140 Karma, and metatype A is worth more than the rest.
    let mut brick = Character::from_toml(BRICK).unwrap();
    brick.gear_karma = 140;
    brick.convert_from_point_buy(&rules, false);
    assert_eq!((brick.gear_karma, brick.nuyen(&rules)), (3, 281_000));
}

#[test]
fn convert_buys_complete_groups() {
    use Priority::*;
    let rules = rules();
    // Firearms 5/5/5 without specs, 37 skill points: skills B (36 + 5 group
    // points) covers all only with the group, A covers all without it.
    // Metatype A for Edge, so skills B.
    let text = BRICK
        .replace(
            "rating = 6\nspecializations = [\"assault-rifles\"]",
            "rating = 5",
        )
        .replace(
            "rating = 5\nspecializations = [\"semi-automatics\"]",
            "rating = 5",
        )
        .replace(
            "id = \"skill/unarmed-combat\"\nrating = 2",
            "id = \"skill/unarmed-combat\"\nrating = 4",
        )
        .replace(
            "[[knowledge]]\nname = \"knowledge-skill/english\"",
            EXTRA_SKILLS,
        );
    let c = converted(&rules, &text, false);
    let p = priorities([A, D, B, C]);
    assert_eq!(
        c.creation,
        Creation::Priority {
            level: None,
            priorities: p
        }
    );
    assert_eq!(
        c.skill_groups,
        BTreeMap::from([("skill-group/firearms".to_string(), 5)])
    );
    let skills = [
        ("skill/unarmed-combat", 4, 0),
        ("skill/perception", 6, 0),
        ("skill/sneaking", 6, 0),
        ("skill/gymnastics", 6, 0),
    ];
    assert_eq!(points(&c), skills);
    assert_eq!(c.karma(&rules).active_skills, 0);
}

#[test]
fn convert_picks_magic_letter() {
    use Priority::*;
    let rules = rules();
    let brick_skills = [
        ("skill/automatics", 6, 1),
        ("skill/longarms", 5, 0),
        ("skill/pistols", 5, 1),
        ("skill/unarmed-combat", 2, 0),
    ];
    // Adept Magic 3: only D (rating 2) fits; type 20 + rank 2 = 30. Metatype A's
    // 5 special points take Edge 2 and Magic 3. Skills C (122), attributes E (65),
    // so Resources B.
    let adept = magical(BRICK, "type = \"magic-type/adept\"", "magic = 3\n");
    let c = converted(&rules, &adept, false);
    let p = Priorities {
        magic: D,
        ..priorities([A, E, C, B])
    };
    assert_eq!(
        c.creation,
        Creation::Priority {
            level: None,
            priorities: p
        }
    );
    let attributes = [
        (Attribute::Body, 2),
        (Attribute::Edge, 1),
        (Attribute::Magic, 1),
    ];
    assert_eq!(c.attribute_points, BTreeMap::from(attributes));
    assert_eq!(points(&c), brick_skills);
    let karma = c.karma(&rules);
    assert_eq!((karma.magic_type, karma.attributes), (0, 0));

    // Magic 1 is below every adept option: magic stays E, as for Brick.
    let low = magical(BRICK, "type = \"magic-type/adept\"", "magic = 1\n");
    let c = converted(&rules, &low, false);
    assert_eq!(
        c.creation,
        Creation::Priority {
            level: None,
            priorities: priorities([A, C, D, B])
        }
    );
    assert!(
        c.creation_report(&rules)
            .errors
            .texts()
            .contains(&"magic type `magic-type/adept`: not available at priority E".to_owned())
    );

    // Aspected sorcery, Magic 5, members at 4. Magic B: 15 + ranks 2-5 (70)
    // + free group 3 x 20 = 145; Edge 10 (metatype A), attributes E 65,
    // skills D 122 = 342, Resources C. Magic D (skills B, Resources C) ties
    // at 342 but comes later; Magic C reaches 342 only with Resources D.
    let sorcery = "[[skill]]\nid = \"skill/spellcasting\"\nrating = 4\n\n\
        [[skill]]\nid = \"skill/counterspelling\"\nrating = 4\n\n\
        [[skill]]\nid = \"skill/ritual-spellcasting\"\nrating = 4\n\n[[knowledge]]";
    let aspected = magical(
        &BRICK.replacen("[[knowledge]]", sorcery, 1),
        "type = \"magic-type/aspected-magician\"\naspect = \"skill-group/sorcery\"\ntradition = \"tradition/hermetic\"",
        "magic = 5\n",
    );
    let c = converted(&rules, &aspected, false);
    let p = Priorities {
        magic: B,
        ..priorities([A, E, D, C])
    };
    assert_eq!(
        c.creation,
        Creation::Priority {
            level: None,
            priorities: p
        }
    );
    assert!(c.skill_groups.is_empty());
    assert_eq!(points(&c), brick_skills);
    assert_eq!(
        c.skill_rating(&rules, &SkillId::new("skill/spellcasting"), None),
        4
    );
    let karma = c.karma(&rules);
    assert_eq!(
        karma.attributes + karma.active_skills + karma.specializations,
        0
    );
    // Only Brick's unspent pools; nothing about magic or the free group.
    assert_eq!(
        c.creation_report(&rules).errors.texts(),
        [
            "attribute points: 2 spent, 12 available",
            "skill points: 20 spent, 22 available"
        ]
    );
}
