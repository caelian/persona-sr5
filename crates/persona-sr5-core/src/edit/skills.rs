use super::*;

/// Sets a group rating; the free one of an aspected magician is not stored. Members below
/// it rise with it, and none keeps points: a member of a rated group takes none (Core p.88).
pub fn rate_group(rules: &Rules, c: &mut Character, id: &str, rating: u8) {
    let free = c.free_group_rating(rules, id);
    let bought = if rating > free { rating } else { 0 };
    set_or_remove(&mut c.skill_groups, id.to_owned(), bought);
    if c.group_rating(rules, id) == 0 {
        return;
    }
    for skill in rules.members(id) {
        let floor = skill_floor(rules, c, skill);
        if c.skills.iter().any(|p| p.id == skill.id) {
            edit_skill(rules, c, &skill.id, None, floor, |p| {
                p.rating = p.rating.max(floor);
                p.points = 0;
                p.specialization_points = 0;
            });
        }
    }
}

/// The rating the skill has without a pick of its own: its group's or the free one.
pub fn skill_floor(rules: &Rules, c: &Character, skill: &Skill) -> u8 {
    let group = skill.group.as_ref().map_or(0, |g| c.group_rating(rules, g));
    group.max(c.free_skill_rating(rules, &skill.id))
}

/// Edits the skill's pick, creating it at the group rating `floor`. Clamps points
/// to what the rating and specializations allow, and drops a pick that no longer
/// adds anything to its group. New ranks and a first specialization take skill points
/// while there are any.
pub fn edit_skill(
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
    fn a_raised_group_takes_its_members_along() {
        let (rules, mut c) = rules_and_human();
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
