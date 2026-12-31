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
mod tests {
    use super::*;

    fn add_knowledge(rules: &Rules, c: &mut Character) {
        add_named_knowledge(rules, c, Picked::default(), KnowledgeKind::Street);
    }

    #[test]
    fn new_ranks_take_free_points() {
        let (rules, mut c) = rules_and_human();
        // (1 + 1) x 2 free points, in point-buy too.
        c.attributes = NATURAL.map(|a| (a, 1)).into();
        add_knowledge(&rules, &mut c);
        add_knowledge(&rules, &mut c);
        let points = |c: &Character| [c.knowledge[0].points, c.knowledge[1].points];
        assert_eq!(points(&c), [1, 1]);
        edit_knowledge(&rules, &mut c, 0, |k| k.rating = Some(5));
        assert_eq!(points(&c), [3, 1]);
        edit_knowledge(&rules, &mut c, 0, |k| k.rating = Some(2));
        assert_eq!(points(&c), [2, 1]);
        // Further ranks don't take skill points unasked.
        c.creation = Creation::Priority {
            level: None,
            priorities: Priorities {
                metatype: Priority::D,
                attributes: Priority::E,
                magic: Priority::B,
                skills: Priority::A,
                resources: Priority::C,
            },
        };
        edit_knowledge(&rules, &mut c, 1, |k| k.rating = Some(6));
        assert_eq!(points(&c), [2, 2]);
    }

    #[test]
    fn first_rank_is_paid_by_kind() {
        let (rules, mut c) = rules_and_human();
        c.attributes = NATURAL.map(|a| (a, 1)).into();
        c.qualities.push(QualityPick {
            id: "quality/uneducated".into(),
            ..Default::default()
        });
        add_knowledge(&rules, &mut c);
        edit_knowledge(&rules, &mut c, 0, |k| k.rating = Some(3));
        // The one free point left doesn't pay for an academic rank, which costs two.
        add_named_knowledge(
            &rules,
            &mut c,
            Picked::listed("knowledge-skill/law"),
            KnowledgeKind::Academic,
        );
        assert_eq!((c.knowledge[0].points, c.knowledge[1].points), (3, 0));
    }

    #[test]
    fn half_price_makes_every_other_point_free() {
        let (rules, mut c) = rules_and_human();
        // (1 + 1) x 2 free points pay for 8 ranks.
        c.attributes = NATURAL.map(|a| (a, 1)).into();
        c.qualities.push(QualityPick {
            id: "quality/school-of-hard-knocks".into(),
            ..Default::default()
        });
        add_knowledge(&rules, &mut c);
        add_knowledge(&rules, &mut c);
        edit_knowledge(&rules, &mut c, 0, |k| k.rating = Some(5));
        edit_knowledge(&rules, &mut c, 1, |k| k.rating = Some(5));
        assert_eq!((c.knowledge[0].points, c.knowledge[1].points), (5, 3));
        assert_eq!(c.karma(&rules).knowledge, 5);
    }

    #[test]
    fn specializations_take_free_points() {
        let (rules, mut c) = rules_and_human();
        // (1 + 1) x 2 free points: 2 ranks, a specialization and one left.
        c.attributes = NATURAL.map(|a| (a, 1)).into();
        add_knowledge(&rules, &mut c);
        let special =
            |k: &mut KnowledgePick, name: &str| k.custom_specializations = vec![name.into()];
        edit_knowledge(&rules, &mut c, 0, |k| {
            k.kind = KnowledgeKind::Language;
            k.rating = Some(2);
            special(k, "Speak");
        });
        let paid = |c: &Character| (c.knowledge[0].points, c.knowledge[0].specialization_points);
        assert_eq!(paid(&c), (2, 1));
        // One paid with Karma stays so when it is replaced.
        edit_knowledge(&rules, &mut c, 0, |k| k.specialization_points = 0);
        edit_knowledge(&rules, &mut c, 0, |k| special(k, "Read/Write"));
        assert_eq!(paid(&c), (2, 0));
        edit_knowledge(&rules, &mut c, 0, |k| k.specialization_points = 1);
        edit_knowledge(&rules, &mut c, 0, |k| k.native = true);
        assert_eq!(paid(&c), (0, 0));
        assert!(c.knowledge[0].custom_specializations.is_empty());
    }

    #[test]
    fn a_pick_set_up_beforehand_takes_free_points() {
        let (rules, mut c) = rules_and_human();
        // (1 + 1) x 2 free points.
        c.attributes = NATURAL.map(|a| (a, 1)).into();
        let pick = KnowledgePick {
            name: Picked::listed("knowledge-skill/law"),
            kind: KnowledgeKind::Academic,
            rating: Some(3),
            custom_specializations: vec!["UCAS".into()],
            ..Default::default()
        };
        add_knowledge_pick(&rules, &mut c, pick.clone());
        let paid = KnowledgePick {
            points: 3,
            specialization_points: 1,
            ..pick
        };
        assert_eq!(c.knowledge, [paid]);
    }

    #[test]
    fn qualities_follow_knowledge() {
        let (_, mut c) = rules_and_human();
        for name in ["Law", ""] {
            c.knowledge.push(KnowledgePick {
                name: Picked::custom(name),
                kind: KnowledgeKind::Academic,
                rating: Some(4),
                ..Default::default()
            });
        }
        c.qualities.push(QualityPick {
            id: "quality/aptitude".into(),
            knowledge: Some(Picked::custom("Law")),
            ..Default::default()
        });
        let named = |c: &Character| c.qualities[0].knowledge.clone().unwrap();
        // Another skill that had the name for a while does not take the quality along.
        rename_knowledge(&mut c, 1, Picked::custom("Law"));
        rename_knowledge(&mut c, 1, Picked::custom("Law enforcement"));
        assert_eq!(named(&c), Picked::custom("Law"));
        rename_knowledge(&mut c, 0, Picked::custom("UCAS law"));
        assert_eq!(named(&c), Picked::custom("UCAS law"));
        remove_knowledge(&mut c, 1);
        assert_eq!(named(&c), Picked::custom("UCAS law"));
        remove_knowledge(&mut c, 0);
        assert!(c.qualities.is_empty());
        // Nothing there any more.
        remove_knowledge(&mut c, 0);
    }
}
