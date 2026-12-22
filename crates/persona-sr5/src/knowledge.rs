use super::*;

const KINDS: [KnowledgeKind; 5] = [
    KnowledgeKind::Street,
    KnowledgeKind::Academic,
    KnowledgeKind::Professional,
    KnowledgeKind::Interest,
    KnowledgeKind::Language,
];

/// Knowledge and language skills; points come from the free pool in every method.
pub(super) fn knowledge(
    rules: &Rules,
    character: &Character,
    names: &[Entity<InputState>],
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let mut section = div().v_flex().gap_1().child(
        div()
            .h_flex()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child(cell(200.0).child("Name"))
            .child(cell(140.0).child("Kind"))
            .child(cell(100.0))
            .child(cell(120.0).child("Rating"))
            .child(cell(120.0).child("From points")),
    );
    let kinds: Vec<_> = KINDS.map(|k| (format!("{k:?}"), k)).to_vec();
    let natives_full = character.knowledge.iter().filter(|k| k.native).count()
        >= usize::from(character.native_languages_max(rules));
    for (i, (k, name)) in character.knowledge.iter().zip(names).enumerate() {
        let mut row = div()
            .h_flex()
            .child(cell(200.0).pr_2().child(Input::new(name)))
            .child(cell(140.0).child(select(
                format!("knowledge-{i}-kind"),
                format!("{:?}", k.kind),
                kinds.clone(),
                cx,
                move |r, c, kind| edit_knowledge(r, c, i, |k| k.kind = kind),
            )));
        let mut native = cell(100.0).pl_2();
        if k.kind == KnowledgeKind::Language {
            native = native.child(
                checkbox(
                    format!("knowledge-{i}-native"),
                    k.native,
                    cx,
                    move |r, c, on| edit_knowledge(r, c, i, |k| k.native = on),
                )
                .label("native")
                .disabled(!k.native && natives_full),
            );
        }
        row = row.child(native);
        if let Some(rating) = k.rating {
            row = row
                .child(cell(120.0).child(stepper(
                    format!("knowledge-{i}-rating"),
                    rating,
                    1..=character.skill_max(rules, SkillKey::Knowledge(&k.name)),
                    cx,
                    move |r, c, v| edit_knowledge(r, c, i, |k| k.rating = Some(v)),
                )))
                .child(cell(120.0).child(stepper(
                    format!("knowledge-{i}-points"),
                    k.points,
                    0..=rating,
                    cx,
                    move |r, c, v| edit_knowledge(r, c, i, |k| k.points = v),
                )));
        } else {
            row = row.child(cell(240.0));
        }
        section = section.child(row.child(remove_button(
            format!("knowledge-{i}-remove"),
            cx,
            move |this, window, cx| {
                let remove = move |_: &Rules, c: &mut Character| remove_knowledge(c, i);
                confirm_losses(this, window, cx, remove, move |this, cx| {
                    this.knowledge_names.remove(i);
                    this.edit(cx, |c| remove_knowledge(c, i))
                })
            },
        )));
    }
    section.child(add_button(
        "knowledge-add",
        "Add knowledge skill",
        cx,
        |this, window, cx| {
            this.knowledge_names
                .push(row_input(String::new(), KNOWLEDGE_NAME, window, cx));
            edit_with_rules(this, cx, add_knowledge);
        },
    ))
}

fn add_knowledge(rules: &Rules, c: &mut Character) {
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
fn edit_knowledge(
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
pub(super) fn remove_knowledge(c: &mut Character, i: usize) {
    let name = c.knowledge.remove(i).name;
    if !c.knowledge.iter().any(|k| k.name == name) {
        c.qualities.retain(|q| q.knowledge.as_ref() != Some(&name));
    }
}

/// Qualities naming the knowledge skill follow the rename, unless another skill
/// still has the name: typing "Law enforcement" passes "Law".
pub(super) const KNOWLEDGE_NAME: RowList = (
    |p| &p.knowledge_names,
    |c, i, value| {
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
    },
);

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
        let (_, rename) = KNOWLEDGE_NAME;
        let named = |c: &Character| c.qualities[0].knowledge.clone().unwrap();
        // Another skill passing through the name does not take the quality along.
        rename(&mut c, 1, "Law".into());
        rename(&mut c, 1, "Law enforcement".into());
        assert_eq!(named(&c), "Law");
        rename(&mut c, 0, "UCAS law".into());
        assert_eq!(named(&c), "UCAS law");
        remove_knowledge(&mut c, 1);
        assert_eq!(named(&c), "UCAS law");
        remove_knowledge(&mut c, 0);
        assert!(c.qualities.is_empty());
    }
}
