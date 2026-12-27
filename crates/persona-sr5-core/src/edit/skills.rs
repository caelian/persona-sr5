use super::*;

/// A skill group's rating and what it can be set to. In point-buy it is that of the lowest
/// member, also where buying them one by one is cheaper than the group. In play the group stays
/// as it is unless all members are at one rating without a specialization (Core p.89, p.129 /
/// GRW p.73, p.129), and only what the career's log bought as a group can be given back.
pub fn group_range(rules: &Rules, c: &Character, id: &str) -> (u8, RangeInclusive<u8>) {
    let max = c.group_max(rules);
    if let Some(career) = &c.career {
        let Some(rating) = c.even_group(rules, id) else {
            let rating = c.group_rating(rules, id);
            return (rating, rating..=rating);
        };
        let bought = |rating| Advance::SkillGroup {
            id: id.to_owned(),
            rating,
        };
        return (rating, career.least(rating, bought)..=max);
    }
    if c.groups_by_rating() {
        let ratings = rules
            .members(id)
            .map(|s| c.skill_rating(rules, &s.id, None));
        return (ratings.min().unwrap_or(0), 0..=max);
    }
    (
        c.group_rating(rules, id),
        c.free_group_rating(rules, id)..=max,
    )
}

/// Sets a group rating; the free one of an aspected magician is not stored. Members below
/// it rise with it, and none keeps points: a member of a rated group takes none (Core p.88).
pub fn rate_group(rules: &Rules, c: &mut Character, id: &str, rating: u8) {
    if c.groups_by_rating() {
        // Those above the group stay there until it reaches them.
        let (old, _) = group_range(rules, c, id);
        c.split_groups(rules);
        for skill in rules.members(id) {
            edit_listed(rules, c, &skill.id, None, 0, |p| {
                if p.rating == old || p.rating < rating {
                    p.rating = rating;
                }
            });
        }
        c.settle_groups(rules);
        return;
    }
    // In play, members that caught up one by one before the group rose again are apart once
    // more when that is given back.
    let lowered = c.career.as_ref();
    let lowered = lowered.filter(|_| rating < c.group_rating(rules, id));
    let group = lowered.map_or(rating, |career| career.group_bought(rules, id, rating));
    let apart = rating > group;
    let free = c.free_group_rating(rules, id);
    let bought = if group > free { group } else { 0 };
    set_or_remove(&mut c.skill_groups, id.to_owned(), bought);
    if apart {
        for skill in rules.members(id) {
            edit_listed(rules, c, &skill.id, None, group, |p| p.rating = rating);
        }
        return;
    }
    if c.group_rating(rules, id) == 0 {
        return;
    }
    for skill in rules.members(id) {
        let floor = skill_floor(rules, c, skill);
        if c.skills.iter().any(|p| p.id == skill.id) {
            edit_listed(rules, c, &skill.id, None, floor, |p| {
                p.rating = p.rating.max(floor);
                p.points = 0;
                p.specialization_points = 0;
            });
        }
    }
}

/// The least the skill can be rated: its group's rating or the free one. In point-buy a lower
/// member lowers the group.
pub fn skill_floor(rules: &Rules, c: &Character, skill: &Skill) -> u8 {
    if c.groups_by_rating() {
        return 0;
    }
    let group = skill.group.as_ref().map_or(0, |g| c.group_rating(rules, g));
    group.max(c.free_skill_rating(rules, &skill.id))
}

/// The ratings the skill can be set to: from its [`skill_floor`], in play from what the
/// career's log leaves when its ranks are given back.
pub fn skill_range(
    rules: &Rules,
    c: &Character,
    skill: &Skill,
    detail: Option<&str>,
) -> RangeInclusive<u8> {
    let mut min = skill_floor(rules, c, skill);
    if let Some(career) = &c.career {
        let bought = |rating| Advance::Skill {
            id: skill.id.clone(),
            detail: detail.map(str::to_owned),
            rating,
        };
        let rating = c.skill_rating(rules, &skill.id, detail);
        min = min.max(career.least(rating, bought));
    }
    min..=c
        .skill_max(rules, SkillKey::Active(&skill.id, detail))
        .max(min)
}

/// Edits the skill's pick, creating it at its [`skill_floor`]. In point-buy the change can break
/// up its group or complete one.
pub fn edit_skill(
    rules: &Rules,
    c: &mut Character,
    id: &str,
    detail: Option<&str>,
    floor: u8,
    change: impl FnOnce(&mut SkillPick),
) {
    if c.groups_by_rating() {
        c.split_groups(rules);
    }
    edit_listed(rules, c, id, detail, floor, change);
    c.settle_groups(rules);
}

/// Edits the skill's pick, creating it at the group rating `floor`. Clamps points
/// to what the rating and specializations allow, and drops a pick that no longer
/// adds anything to its group. New ranks and a first specialization take skill points
/// while there are any.
fn edit_listed(
    rules: &Rules,
    character: &mut Character,
    id: &str,
    detail: Option<&str>,
    floor: u8,
    change: impl FnOnce(&mut SkillPick),
) {
    let skills = &mut character.skills;
    let i = match skills
        .iter()
        .position(|p| p.id == id && p.detail.as_deref() == detail)
    {
        Some(i) => i,
        None => {
            skills.push(SkillPick {
                id: id.to_string(),
                detail: detail.map(str::to_string),
                rating: floor,
                ..SkillPick::default()
            });
            skills.len() - 1
        }
    };
    let pick = &mut skills[i];
    let count = |p: &SkillPick| p.specializations.len() + p.custom_specializations.len();
    let (old, had) = (pick.rating, count(pick));
    change(pick);
    let specs = count(pick);
    let ranks = pick.rating.saturating_sub(old.max(floor));
    pick.points = pick.points.min(pick.rating.saturating_sub(floor));
    pick.specialization_points = pick.specialization_points.min(specs as u8);
    // A free priority skill keeps its pick: the free list needs one entry per skill.
    let free = character
        .magic
        .as_ref()
        .is_some_and(|m| m.free_skills.iter().any(|s| s == id));
    if pick.rating <= floor && specs == 0 && !free {
        skills.remove(i);
        return;
    }
    // Core p.88: a member of a rated group takes no points.
    let skill = rules.skills.iter().find(|s| s.id == id);
    let group = skill.and_then(|s| s.group.as_ref());
    if group.is_some_and(|g| character.group_rating(rules, g) > 0) {
        return;
    }
    character.spend_points(rules, "skill points", ranks, |c| c.skills[i].points += 1);
    character.spend_points(
        rules,
        "skill points",
        u8::from(had == 0 && specs > 0),
        |c| c.skills[i].specialization_points += 1,
    );
}

#[cfg(test)]
mod tests {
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
            edit_skill(&rules, c, id, None, 0, |p| p.rating = rating)
        };
        rate(&mut c, "skill/pistols", 6);
        rate(&mut c, "skill/perception", 6);
        rate(&mut c, "skill/etiquette", 5);
        let special = |p: &mut SkillPick| p.specializations = vec!["visual".into()];
        edit_skill(&rules, &mut c, "skill/perception", None, 0, special);
        let points =
            |c: &Character, i: usize| (c.skills[i].points, c.skills[i].specialization_points);
        assert_eq!([0, 1, 2].map(|i| points(&c, i)), [(6, 0), (6, 1), (5, 0)]);
        // None left.
        rate(&mut c, "skill/etiquette", 6);
        assert_eq!(points(&c, 2), (5, 0));
        // Unticked, it stays with Karma when another one is chosen.
        let untick = |p: &mut SkillPick| p.specialization_points = 0;
        edit_skill(&rules, &mut c, "skill/perception", None, 0, untick);
        edit_skill(&rules, &mut c, "skill/perception", None, 0, special);
        assert_eq!(points(&c, 1), (6, 0));

        // A member of a rated group takes no points.
        c.skill_groups.insert("skill-group/athletics".into(), 2);
        edit_skill(&rules, &mut c, "skill/running", None, 2, |p| p.rating = 3);
        assert_eq!(points(&c, 3), (0, 0));
    }

    #[test]
    fn point_buy_finds_the_groups_by_itself() {
        let (rules, mut c) = rules_and_human();
        let problems = c.check(&rules);
        let group = "skill-group/athletics";
        let rate = |c: &mut Character, id: &str, rating| {
            edit_skill(&rules, c, id, None, 0, |p| p.rating = rating)
        };
        let rated = |c: &Character| {
            let of = |id| c.skill_rating(&rules, id, None);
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
        let running = || vec!["skill/running".to_owned()];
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
}
