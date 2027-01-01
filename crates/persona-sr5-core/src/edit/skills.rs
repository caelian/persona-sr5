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
    detail: Option<&Picked>,
) -> RangeInclusive<u8> {
    let mut min = skill_floor(rules, c, skill);
    if let Some(career) = &c.career {
        let bought = |rating| Advance::Skill {
            id: skill.id.clone(),
            detail: detail.cloned(),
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
    id: &SkillId,
    detail: Option<&Picked>,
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
    id: &SkillId,
    detail: Option<&Picked>,
    floor: u8,
    change: impl FnOnce(&mut SkillPick),
) {
    let skills = &mut character.skills;
    let i = match skills
        .iter()
        .position(|p| p.id == *id && p.detail.as_ref() == detail)
    {
        Some(i) => i,
        None => {
            skills.push(SkillPick {
                id: id.clone(),
                detail: detail.cloned(),
                rating: floor,
                ..SkillPick::default()
            });
            skills.len() - 1
        }
    };
    let pick = &mut skills[i];
    let (old, had) = (pick.rating, pick.specialization_count());
    change(pick);
    let specs = pick.specialization_count();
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
    let skill = rules.skills.iter().find(|s| s.id == *id);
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
mod tests;
