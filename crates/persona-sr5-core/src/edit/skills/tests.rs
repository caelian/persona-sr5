use super::*;

#[test]
fn new_ranks_take_free_points() {
    let (rules, mut c) = rules_and_human();
    // Priority E gives 18 skill points.
    c.creation = Creation::Priority {
        level: None,
        priorities: Priorities {
            metatype: Priority::D,
            attributes: Priority::A,
            magic: Priority::B,
            skills: Priority::E,
            resources: Priority::C,
        },
    };
    let rate = |c: &mut Character, id: &str, rating| {
        edit_skill(&rules, c, &id.into(), None, 0, |p| p.rating = rating)
    };
    rate(&mut c, "skill/pistols", 6);
    rate(&mut c, "skill/perception", 6);
    rate(&mut c, "skill/etiquette", 5);
    let special = |p: &mut SkillPick| p.specializations = vec!["visual".into()];
    edit_skill(
        &rules,
        &mut c,
        &SkillId::new("skill/perception"),
        None,
        0,
        special,
    );
    let points = |c: &Character, i: usize| (c.skills[i].points, c.skills[i].specialization_points);
    assert_eq!([0, 1, 2].map(|i| points(&c, i)), [(6, 0), (6, 1), (5, 0)]);
    // None left.
    rate(&mut c, "skill/etiquette", 6);
    assert_eq!(points(&c, 2), (5, 0));
    // Unticked, it stays with Karma when another one is chosen.
    let untick = |p: &mut SkillPick| p.specialization_points = 0;
    edit_skill(
        &rules,
        &mut c,
        &SkillId::new("skill/perception"),
        None,
        0,
        untick,
    );
    edit_skill(
        &rules,
        &mut c,
        &SkillId::new("skill/perception"),
        None,
        0,
        special,
    );
    assert_eq!(points(&c, 1), (6, 0));

    // A member of a rated group takes no points.
    c.skill_groups.insert("skill-group/athletics".into(), 2);
    edit_skill(
        &rules,
        &mut c,
        &SkillId::new("skill/running"),
        None,
        2,
        |p| p.rating = 3,
    );
    assert_eq!(points(&c, 3), (0, 0));
}

#[test]
fn point_buy_finds_the_groups_by_itself() {
    let (rules, mut c) = rules_and_human();
    let problems = c.check(&rules);
    let group = "skill-group/athletics";
    let rate = |c: &mut Character, id: &str, rating| {
        edit_skill(&rules, c, &id.into(), None, 0, |p| p.rating = rating)
    };
    let rated = |c: &Character| {
        let of = |id| c.skill_rating(&rules, &SkillId::new(id), None);
        let picks = c.skills.iter().map(|p| p.id.clone()).collect::<Vec<_>>();
        let stored = c.skill_groups.get(group).copied().unwrap_or(0);
        let members = ["skill/gymnastics", "skill/running", "skill/swimming"].map(of);
        (stored, members, picks, c.karma(&rules).active_skills)
    };
    for id in ["skill/gymnastics", "skill/running", "skill/swimming"] {
        rate(&mut c, id, 3);
    }
    assert_eq!(rated(&c), (3, [3, 3, 3], vec![], 30));
    // Nothing about the group.
    assert_eq!(c.check(&rules), problems);
    rate(&mut c, "skill/running", 4);
    let running = || vec![SkillId::new("skill/running")];
    let above = (3, [3, 4, 3], running(), 38);
    assert_eq!(rated(&c), above);

    // One that is lower lowers the group, the others stay.
    let mut lower = c.clone();
    rate(&mut lower, "skill/swimming", 2);
    let (stored, members, _, karma) = rated(&lower);
    assert_eq!((stored, members, karma), (2, [3, 4, 2], 35));

    // The group catches up with one that was above it, and takes it along from then on.
    rate_group(&rules, &mut c, group, 4);
    assert_eq!(rated(&c), (4, [4, 4, 4], vec![], 50));
    rate_group(&rules, &mut c, group, 3);
    assert_eq!(rated(&c), (3, [3, 3, 3], vec![], 30));
    rate(&mut c, "skill/running", 5);
    rate_group(&rules, &mut c, group, 4);
    assert_eq!(rated(&c), (4, [4, 5, 4], running(), 60));

    // To the other methods and back nothing is lost.
    for method in [CreationMethod::Priority, CreationMethod::PointBuy] {
        set_method(&rules, &mut c, method);
        assert_eq!(rated(&c).1, [4, 5, 4]);
    }
    assert_eq!(rated(&c), (4, [4, 5, 4], running(), 60));
}

#[test]
fn a_dearer_group_is_bought_as_single_skills() {
    let (rules, mut c) = rules_and_human();
    let group = "skill-group/outdoors";
    // Only one of its skills is a Technical one, which the quality doubles.
    c.qualities.push(QualityPick {
        id: "quality/uneducated".into(),
        ..Default::default()
    });
    rate_group(&rules, &mut c, group, 1);
    rate_group(&rules, &mut c, group, 3);
    assert!(c.skill_groups.is_empty());
    assert_eq!(group_range(&rules, &c, group).0, 3);
    assert_eq!(c.karma(&rules).active_skills, 48);
    // Without it the next edit makes them a group.
    c.qualities.clear();
    c.settle_groups(&rules);
    assert_eq!((c.skill_groups[group], c.skills.len()), (3, 0));
    rate_group(&rules, &mut c, group, 0);
    assert_eq!((c.skill_groups.len(), c.skills.len()), (0, 0));
}

#[test]
fn a_raised_group_takes_its_members_along() {
    let (rules, mut c) = rules_and_human();
    c.creation = new_character(&rules, None).unwrap().creation;
    let member = |id: &str, rating, specialization_points: u8| SkillPick {
        id: id.into(),
        rating,
        points: rating,
        custom_specializations: vec!["own".into(); specialization_points.into()],
        specialization_points,
        ..SkillPick::default()
    };
    c.skills = vec![
        member("skill/running", 1, 0),
        member("skill/gymnastics", 2, 1),
        member("skill/swimming", 5, 0),
        member("skill/pistols", 2, 0),
    ];
    rate_group(&rules, &mut c, "skill-group/athletics", 3);
    let left = c.skills.iter();
    let left: Vec<_> = left
        .map(|p| (&*p.id, p.rating, p.points, p.specialization_points))
        .collect();
    let expected = [
        ("skill/gymnastics", 3, 0, 0),
        ("skill/swimming", 5, 0, 0),
        ("skill/pistols", 2, 2, 0),
    ];
    assert_eq!(left, expected);
    assert_eq!(c.skills[0].custom_specializations, ["own"]);
}
