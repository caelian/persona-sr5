use persona_sr5_core::rules::Drake;

use super::*;

/// The edits of qualities, with mentors and drakes.
pub fn make(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    match edit {
        Edit::AddQuality { pick, .. } => {
            let quality = plain_quality(rules, c, pick, None)?;
            if quality.creation_only && c.career.is_some() {
                return Err(format!(
                    "quality `{}` is only to be had at creation",
                    pick.id
                ));
            }
            if qualities::clashes(c, None, pick, quality.repeatable) {
                return Err(format!("quality `{}` is listed already", pick.id));
            }
            let pick = (**pick).clone();
            qualities::add(rules, c, pick, quality.repeatable);
        }
        Edit::SetQuality {
            quality: place,
            pick,
            ..
        } => {
            let old = at(&c.qualities, *place, "quality")?;
            if old.id != pick.id {
                return Err(format!("the quality there is `{}`", old.id));
            }
            let quality = plain_quality(rules, c, pick, Some(*place))?;
            if qualities::clashes(c, Some(*place), pick, quality.repeatable) {
                return Err(format!("quality `{}` is listed like that already", pick.id));
            }
            let new = (**pick).clone();
            checked(rules, c, |c| c.qualities[*place] = new)?;
        }
        Edit::RemoveQuality { id, quality, .. } => {
            let places = c.qualities.iter().enumerate().filter(|(_, q)| q.id == *id);
            let places = places.map(|(i, _)| i);
            let places: Vec<_> = places.filter(|i| quality.is_none_or(|q| q == *i)).collect();
            match places[..] {
                [] => return Err(format!("the character has no quality `{id}` there")),
                [place] => qualities::remove(rules, c, place),
                _ => {
                    return Err(format!(
                        "quality `{id}` is there more than once: give its place as `quality`"
                    ));
                }
            }
        }
        Edit::SetWay { id, .. } => {
            let way = |id: &QualityId| {
                rules
                    .qualities
                    .iter()
                    .any(|q| q.id == *id && q.way.is_some())
            };
            if let Some(id) = id.as_ref().filter(|id| !way(id)) {
                return Err(format!("quality `{id}` is no Way"));
            }
            edit::set_way(rules, c, id.as_ref());
        }
        Edit::SetMentor { id, .. } => {
            if let Some(id) = id {
                known(rules, Category::MentorSpirits, id)?;
            }
            let quality = mentor_quality(rules, c).unwrap_or(MENTOR_SPIRIT.clone());
            edit::set_mentor(rules, c, &quality, id.clone());
        }
        Edit::SetMentorSide { side } => {
            let quality = mentor_quality(rules, c).ok_or("the character has no mentor")?;
            edit::set_mentor_side(rules, c, &quality, *side);
        }
        Edit::SetMentorAdvantage { advantage } => {
            edit_mentor(rules, c, |q| q.advantage.clone_from(advantage))?;
        }
        Edit::SetMentorSkill { skill } => {
            edit_mentor(rules, c, |q| q.skill.clone_from(skill))?;
        }
        Edit::SetDrakeOwed { karma } => edit_drake(rules, c, |q, _| q.owed = *karma)?,
        Edit::SetDrakeElement { id } => edit_drake(rules, c, |q, drake| {
            q.element = id.clone().filter(|id| *id != drake.element);
        })?,
        Edit::SetDrakePower { id, times } => edit_drake(rules, c, |q, _| {
            edit::set_or_remove(&mut q.drake_powers, id.clone(), *times);
        })?,
        Edit::SetDrake { id } => {
            if let Some(id) = id.as_ref().filter(|id| !edit::is_dracomorphosis(rules, id)) {
                return Err(format!("quality `{id}` makes no drake"));
            }
            edit::set_dracomorphosis(rules, c, id.as_ref());
        }
        Edit::SetDrakeType { id } => {
            known(rules, Category::DrakeTypes, id)?;
            let (pick, _) = c.drake(rules).ok_or("the character is no drake")?;
            let quality = pick.id.clone();
            edit::set_drake_type(rules, c, &quality, id);
        }
        _ => unreachable!("only called for the edits of qualities, with mentors and drakes"),
    }
    Ok(())
}

/// The quality that has the mentor.
fn mentor_quality(rules: &Rules, c: &Character) -> Option<QualityId> {
    let mut picks = c.qualities.iter();
    let pick = picks.find(|q| edit::mentor_kind(rules, q).is_some());
    pick.map(|q| q.id.clone())
}

/// The pick's quality, unless it has edits of its own; `place` is where it is listed.
fn plain_quality<'a>(
    rules: &'a Rules,
    c: &Character,
    pick: &QualityPick,
    place: Option<usize>,
) -> Result<&'a Quality, String> {
    let id = &pick.id;
    let quality = rules.qualities.iter().find(|q| q.id == *id);
    let quality = quality.ok_or_else(|| format!("no `{id}` in qualities"))?;
    is_listed(pick.unknown_detail(rules))?;
    let own_edit = if is_way(rules, pick) {
        Some("set-way")
    } else if quality.mentor.is_some() {
        Some("set-mentor")
    } else if edit::is_dracomorphosis(rules, id) {
        Some("set-drake")
    } else {
        None
    };
    if let Some(edit) = own_edit {
        return Err(format!("use {edit} for quality `{id}`"));
    }
    if pick.lacks_detail(quality) {
        let what = choice_name(rules, Category::Qualities, id, "detail");
        return Err(format!("quality `{id}` needs a `detail`: {what}"));
    }
    let mut chosen = quality.chosen_options(&pick.parts);
    if let Some(option) = chosen.find(|o| !o.allowed(&c.rules)) {
        let part = &option.id;
        return Err(format!(
            "quality `{id}`, `{part}`: not in the allowed books"
        ));
    }
    if let Some(problem) = c.choices_problem(rules, pick, place) {
        return Err(format!("quality `{id}`, `choices`: {problem}"));
    }
    Ok(quality)
}

fn edit_mentor(
    rules: &Rules,
    c: &mut Character,
    change: impl FnOnce(&mut QualityPick),
) -> Result<(), String> {
    let quality = mentor_quality(rules, c).ok_or("the character has no mentor")?;
    checked(rules, c, |c| edit::edit_pick(c, &quality, change))
}

fn edit_drake(
    rules: &Rules,
    c: &mut Character,
    change: impl FnOnce(&mut QualityPick, &Drake),
) -> Result<(), String> {
    let (pick, drake) = c.drake(rules).ok_or("the character is no drake")?;
    let quality = pick.id.clone();
    checked(rules, c, |c| {
        edit::edit_pick(c, &quality, |pick| change(pick, drake))
    })
}
