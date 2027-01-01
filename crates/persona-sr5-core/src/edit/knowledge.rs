use super::*;

/// Adds the skill at its first rank.
pub fn add_named_knowledge(rules: &Rules, c: &mut Character, name: Picked, kind: KnowledgeKind) {
    let pick = KnowledgePick {
        name,
        kind,
        ..Default::default()
    };
    add_knowledge_pick(rules, c, pick);
}

/// Adds the skill as set up; free points pay for it while there are any, whatever `pick`
/// says of points.
pub fn add_knowledge_pick(rules: &Rules, c: &mut Character, pick: KnowledgePick) {
    c.knowledge.push(KnowledgePick {
        name: pick.name,
        kind: pick.kind,
        ..Default::default()
    });
    // The price of the ranks goes by the kind, so that comes first.
    edit_knowledge(rules, c, c.knowledge.len() - 1, |k| {
        k.rating = pick.rating;
        k.native = pick.native;
        k.needs_reading = pick.needs_reading;
        k.specializations = pick.specializations;
        k.custom_specializations = pick.custom_specializations;
    });
}

/// The ratings the knowledge skill can be set to, in play from what the career's log leaves
/// when its ranks are given back.
pub fn knowledge_range(rules: &Rules, c: &Character, k: &KnowledgePick) -> RangeInclusive<u8> {
    let bought = |rating| Advance::Knowledge {
        name: k.name.clone(),
        rating,
    };
    let rating = k.rating.unwrap_or(0);
    let career = c.career.as_ref();
    let min = career.map_or(1, |career| career.least(rating, bought).max(1));
    min..=c.skill_max(rules, SkillKey::Knowledge(&k.name)).max(min)
}

/// Whether it matters that the skill can't be learned without reading: it costs an illiterate
/// character more in play, and at creation can't be chosen (RF p.155, SL-DE p.130).
pub fn can_need_reading(rules: &Rules, c: &Character, k: &KnowledgePick) -> bool {
    c.career.is_some() && !k.native && c.reading_costs(rules)
}

/// Only a language can be native, and a native language has neither rating, points nor
/// specializations. New ranks and a first specialization take free points while there
/// are any.
pub fn edit_knowledge(
    rules: &Rules,
    character: &mut Character,
    i: usize,
    change: impl FnOnce(&mut KnowledgePick),
) {
    let Some(k) = character.knowledge.get_mut(i) else {
        return;
    };
    let (old, had) = (k.rating.unwrap_or(0), k.specialization_count());
    change(k);
    k.native &= k.kind == KnowledgeKind::Language;
    if k.native {
        k.rating = None;
        k.points = 0;
        k.needs_reading = false;
        k.specializations.clear();
        k.custom_specializations.clear();
    } else if k.rating.is_none() {
        k.rating = Some(1);
    }
    let rating = k.rating.unwrap_or(0);
    k.points = k.points.min(rating);
    let specs = k.specialization_count();
    k.specialization_points = k.specialization_points.min(specs as u8);
    let ranks = rating.saturating_sub(old);
    let pool = KNOWLEDGE_POINTS;
    character.spend_points(rules, pool, ranks, |c| c.knowledge[i].points += 1);
    let first = u8::from(had == 0 && specs > 0);
    character.spend_points(rules, pool, first, |c| {
        c.knowledge[i].specialization_points += 1
    });
}

/// Removes the knowledge skill and the qualities naming it.
pub fn remove_knowledge(c: &mut Character, i: usize) {
    if i >= c.knowledge.len() {
        return;
    }
    let name = c.knowledge.remove(i).name;
    if !c.knowledge.iter().any(|k| k.name == name) {
        c.qualities.retain(|q| q.knowledge.as_ref() != Some(&name));
    }
}

/// Qualities naming the knowledge skill follow the rename, unless another skill
/// still has the name.
pub fn rename_knowledge(c: &mut Character, i: usize, value: Picked) {
    let Some(k) = c.knowledge.get_mut(i) else {
        return;
    };
    let old = std::mem::replace(&mut k.name, value);
    let name = k.name.clone();
    if c.knowledge.iter().any(|k| k.name == old) {
        return;
    }
    for q in &mut c.qualities {
        if q.knowledge.as_ref() == Some(&old) {
            q.knowledge = Some(name.clone());
        }
    }
}

#[cfg(test)]
mod tests;
