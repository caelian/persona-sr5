use super::*;

/// The edits of attributes, skills and knowledge.
pub fn make(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    match edit {
        Edit::SetAttribute {
            attribute,
            rating,
            points,
        } => {
            let start = c
                .attribute_start(rules, *attribute)
                .ok_or_else(|| format!("the character has no {attribute:?}"))?;
            if let Some(rating) = *rating {
                let range = edit::attribute_range(rules, c, *attribute, start);
                within("the rating", rating, range)?;
                edit::rate_attribute(rules, c, *attribute, start, rating);
            }
            if let Some(points) = *points {
                let bought = c.attributes.get(attribute).copied().unwrap_or(start);
                within("points", points, 0..=bought.saturating_sub(start))?;
                edit::set_attribute_points(rules, c, *attribute, points);
            }
        }
        Edit::SetSkillGroup { id, rating } => {
            known(rules, Category::SkillGroups, id)?;
            within("the rating", *rating, edit::group_range(rules, c, id).1)?;
            edit::rate_group(rules, c, id, *rating);
        }
        Edit::SetSkill { .. } => set_skill(rules, c, edit)?,
        Edit::SetKnowledge { .. } => set_knowledge(rules, c, edit)?,
        Edit::RemoveKnowledge { name } => {
            let i = c.knowledge.iter().position(|k| k.name == *name);
            let i = i.ok_or_else(|| format!("no knowledge skill `{}`", name.stored()))?;
            edit::remove_knowledge(c, i);
        }
        _ => unreachable!("only called for the edits of attributes, skills and knowledge"),
    }
    Ok(())
}

fn set_skill(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    let Edit::SetSkill {
        id,
        detail,
        rating,
        points,
        specializations,
        custom_specializations,
        specialization_points,
    } = edit
    else {
        unreachable!("only called for its own edit")
    };
    let skill = rules.skills.iter().find(|s| s.id == *id);
    let skill = skill.ok_or_else(|| format!("no `{id}` in skills"))?;
    let detail = detail.as_ref();
    match (skill.specific, detail) {
        (true, None) => return Err(format!("skill `{id}` needs a detail")),
        (false, Some(_)) => return Err(format!("skill `{id}` takes no detail")),
        _ => {}
    }
    is_listed(unknown_detail(&rules.exotic_uses(id), detail))?;
    let mut ids = specializations.iter().flatten();
    if let Some(id) = ids.find(|id| !skill.specializations.contains(id)) {
        return Err(format!("no specialization `{id}` in skill `{}`", skill.id));
    }
    let floor = edit::skill_floor(rules, c, skill);
    if let Some(rating) = *rating {
        let range = edit::skill_range(rules, c, skill, detail);
        within("the rating", rating, range)?;
    }
    edit::edit_skill(rules, c, id, detail, floor, |p| {
        p.rating = rating.unwrap_or(p.rating);
        if let Some(ids) = specializations {
            p.specializations.clone_from(ids);
        }
        if let Some(names) = custom_specializations {
            p.custom_specializations.clone_from(names);
        }
    });
    // After the ranks, which take points by themselves.
    if let Some(points) = *points {
        let ranks = c.skill_rating(rules, id, detail).saturating_sub(floor);
        within("points", points, 0..=ranks)?;
        edit::edit_skill(rules, c, id, detail, floor, |p| p.points = points);
    }
    if let Some(points) = *specialization_points {
        let mut picks = c.skills.iter();
        let pick = picks.find(|p| p.id == *id && p.detail.as_ref() == detail);
        let count = pick.map_or(0, SkillPick::specialization_count);
        within("specialization points", points, 0..=count as u8)?;
        edit::edit_skill(rules, c, id, detail, floor, |p| {
            p.specialization_points = points
        });
    }
    Ok(())
}

fn set_knowledge(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    let Edit::SetKnowledge {
        name,
        new_name,
        kind,
        rating,
        points,
        native,
        needs_reading,
        specializations,
        custom_specializations,
        specialization_points,
    } = edit
    else {
        unreachable!("only called for its own edit")
    };
    for id in [Some(name), new_name.as_ref()].into_iter().flatten() {
        id.id()
            .map_or(Ok(()), |id| known(rules, Category::KnowledgeSkills, id))?;
    }
    let i = match c.knowledge.iter().position(|k| k.name == *name) {
        Some(i) => i,
        None => {
            let listed = || Some(rules.knowledge_skill(name.id()?)?.kind);
            let kind = kind.or_else(listed);
            let kind = kind.ok_or("a new knowledge skill needs a kind")?;
            edit::add_named_knowledge(rules, c, name.clone(), kind);
            c.knowledge.len() - 1
        }
    };
    if let Some(rating) = *rating {
        let range = edit::knowledge_range(rules, c, &c.knowledge[i]);
        within("the rating", rating, range)?;
    }
    if needs_reading.is_some() && !edit::can_need_reading(rules, c, &c.knowledge[i]) {
        return Err("`needs-reading` is for illiterate characters in play".into());
    }
    edit::edit_knowledge(rules, c, i, |k| {
        k.kind = kind.unwrap_or(k.kind);
        k.native = native.unwrap_or(k.native);
        k.needs_reading = needs_reading.unwrap_or(k.needs_reading);
        k.rating = rating.or(k.rating);
        if let Some(ids) = specializations {
            k.specializations.clone_from(ids);
        }
        if let Some(names) = custom_specializations {
            k.custom_specializations.clone_from(names);
        }
    });
    // After the ranks, which take points by themselves.
    if let Some(points) = *points {
        within("points", points, 0..=c.knowledge[i].rating.unwrap_or(0))?;
        edit::edit_knowledge(rules, c, i, |k| k.points = points);
    }
    if let Some(points) = *specialization_points {
        let count = c.knowledge[i].specialization_count();
        within("specialization points", points, 0..=count as u8)?;
        edit::edit_knowledge(rules, c, i, |k| k.specialization_points = points);
    }
    if let Some(new_name) = new_name {
        edit::rename_knowledge(c, i, new_name.clone());
    }
    // Also those it had before it became another skill.
    let k = &c.knowledge[i];
    let skill = k.name.id().unwrap_or_default();
    let mut ids = k.specializations.iter();
    if let Some(id) = ids.find(|id| listed_specialization(rules, skill, id).is_none()) {
        return Err(format!(
            "no specialization `{id}` to choose for that skill: one that isn't listed, or that \
             an open one asks for, goes in `custom-specializations`"
        ));
    }
    Ok(())
}
