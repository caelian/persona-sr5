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
    let mut section = div()
        .v_flex()
        .gap_1()
        .pt_4()
        .child(div().font_semibold().child("Knowledge skills"))
        .child(
            div()
                .h_flex()
                .font_semibold()
                .child(cell(200.0).child("Name"))
                .child(cell(140.0).child("Kind"))
                .child(cell(100.0).child("Native"))
                .child(cell(120.0).child("Rating"))
                .child(cell(120.0).child("Points")),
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
                move |c, kind| edit_knowledge(c, i, |k| k.kind = kind),
            )));
        let mut native = cell(100.0);
        if k.kind == KnowledgeKind::Language {
            let entity = cx.entity();
            native = native.child(
                Checkbox::new(SharedString::from(format!("knowledge-{i}-native")))
                    .checked(k.native)
                    .disabled(!k.native && natives_full)
                    .on_click(move |&on, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.edit(cx, |c| edit_knowledge(c, i, |k| k.native = on))
                        })
                    }),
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
                    move |c, v| edit_knowledge(c, i, |k| k.rating = Some(v)),
                )))
                .child(cell(120.0).child(stepper(
                    format!("knowledge-{i}-points"),
                    k.points,
                    0..=rating,
                    cx,
                    move |c, v| edit_knowledge(c, i, |k| k.points = v),
                )));
        } else {
            row = row.child(cell(240.0));
        }
        section = section.child(row.child(remove_button(
            format!("knowledge-{i}-remove"),
            cx,
            move |this, cx| {
                this.knowledge_names.remove(i);
                this.edit(cx, |c| {
                    c.knowledge.remove(i);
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
            this.edit(cx, |c| {
                c.knowledge.push(KnowledgePick {
                    name: String::new(),
                    kind: KnowledgeKind::Street,
                    rating: Some(1),
                    points: 0,
                    native: false,
                })
            });
        },
    ))
}

/// Only a language can be native, and a native language has neither rating nor points.
fn edit_knowledge(character: &mut Character, i: usize, change: impl FnOnce(&mut KnowledgePick)) {
    let Some(k) = character.knowledge.get_mut(i) else {
        return;
    };
    change(k);
    k.native &= k.kind == KnowledgeKind::Language;
    if k.native {
        k.rating = None;
        k.points = 0;
    } else if k.rating.is_none() {
        k.rating = Some(1);
    }
}

/// Qualities naming the knowledge skill follow the rename.
pub(super) const KNOWLEDGE_NAME: RowList = (
    |p| &p.knowledge_names,
    |c, i, value| {
        let Some(k) = c.knowledge.get_mut(i) else {
            return;
        };
        let old = std::mem::replace(&mut k.name, value);
        for q in &mut c.qualities {
            if q.knowledge.as_ref() == Some(&old) {
                q.knowledge = Some(k.name.clone());
            }
        }
    },
);
