use super::*;

pub fn add_knowledge(rules: &Rules, c: &mut Character) {
    c.knowledge.push(KnowledgePick {
        name: String::new(),
        kind: KnowledgeKind::Street,
        rating: None,
        points: 0,
        native: false,
    });
    // Gives it its first rank.
    edit_knowledge(rules, c, c.knowledge.len() - 1, |_| ());
}

/// Only a language can be native, and a native language has neither rating nor points.
/// New ranks take free points while there are any.
pub fn edit_knowledge(
    rules: &Rules,
    character: &mut Character,
    i: usize,
    change: impl FnOnce(&mut KnowledgePick),
) {
    let Some(k) = character.knowledge.get_mut(i) else {
        return;
    };
    let old = k.rating.unwrap_or(0);
    change(k);
    k.native &= k.kind == KnowledgeKind::Language;
    if k.native {
        k.rating = None;
        k.points = 0;
    } else if k.rating.is_none() {
        k.rating = Some(1);
    }
    let rating = k.rating.unwrap_or(0);
    k.points = k.points.min(rating);
    let ranks = rating.saturating_sub(old);
    character.spend_points(rules, "free knowledge points", ranks, |c| {
        c.knowledge[i].points += 1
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
/// still has the name: typing "Law enforcement" passes "Law".
pub fn rename_knowledge(c: &mut Character, i: usize, value: String) {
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
    fn qualities_follow_knowledge() {
        let (_, mut c) = rules_and_human();
        for name in ["Law", ""] {
            c.knowledge.push(KnowledgePick {
                name: name.into(),
                kind: KnowledgeKind::Academic,
                rating: Some(4),
                points: 0,
                native: false,
            });
        }
        c.qualities.push(QualityPick {
            id: "aptitude".into(),
            knowledge: Some("Law".into()),
            ..Default::default()
        });
        let named = |c: &Character| c.qualities[0].knowledge.clone().unwrap();
        // Another skill passing through the name does not take the quality along.
        rename_knowledge(&mut c, 1, "Law".into());
        rename_knowledge(&mut c, 1, "Law enforcement".into());
        assert_eq!(named(&c), "Law");
        rename_knowledge(&mut c, 0, "UCAS law".into());
        assert_eq!(named(&c), "UCAS law");
        remove_knowledge(&mut c, 1);
        assert_eq!(named(&c), "UCAS law");
        remove_knowledge(&mut c, 0);
        assert!(c.qualities.is_empty());
        // Nothing there any more.
        remove_knowledge(&mut c, 0);
    }
}
