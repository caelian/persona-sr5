use super::*;

const KINDS: [KnowledgeKind; 5] = [
    KnowledgeKind::Street,
    KnowledgeKind::Academic,
    KnowledgeKind::Professional,
    KnowledgeKind::Interest,
    KnowledgeKind::Language,
];

/// The widths of the columns beside the name.
const KIND: f32 = 120.0;
const NATIVE: f32 = 80.0;

/// Knowledge and language skills; points come from the free pool in every method.
pub(super) fn knowledge(
    rules: &Rules,
    character: &Character,
    names: &[Entity<InputState>],
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let mut rows = Vec::new();
    let softs = character.skillsoft_knowledge(rules);
    if !character.knowledge.is_empty() || !softs.is_empty() {
        let head = head_row(cx)
            .gap_2p5()
            .child(div().flex_1().child("Name"))
            .child(cell(KIND).child("Kind"))
            .child(cell(NATIVE))
            .child(cell(STEPPER).child("Rating"))
            .child(cell(STEPPER).child("From points"))
            .child(cell(REMOVE));
        rows.push(head);
    }
    let kinds: Vec<_> = KINDS.map(|k| (format!("{k:?}"), k)).to_vec();
    let natives_full = character.knowledge.iter().filter(|k| k.native).count()
        >= usize::from(character.native_languages_max(rules));
    for (i, (k, name)) in character.knowledge.iter().zip(names).enumerate() {
        let mut row = ruled_row(cx).gap_2p5().child(name_input_cell(name)).child(
            cell(KIND).flex_none().child(select(
                format!("knowledge-{i}-kind"),
                format!("{:?}", k.kind),
                kinds.clone(),
                cx,
                move |r, c, kind| edit_knowledge(r, c, i, |k| k.kind = kind),
            )),
        );
        let mut native = cell(NATIVE).flex_none();
        if k.kind == KnowledgeKind::Language {
            native = native.child(
                checkbox(
                    format!("knowledge-{i}-native"),
                    k.native,
                    cx,
                    move |r, c, on| edit_knowledge(r, c, i, |k| k.native = on),
                )
                .label("Native")
                .disabled(!k.native && natives_full),
            );
        }
        row = row.child(native);
        if let Some(rating) = k.rating {
            row = row
                .child(cell(STEPPER).flex_none().child(stepper(
                    format!("knowledge-{i}-rating"),
                    rating,
                    1..=character.skill_max(rules, SkillKey::Knowledge(&k.name)),
                    cx,
                    move |r, c, v| edit_knowledge(r, c, i, |k| k.rating = Some(v)),
                )))
                .child(cell(STEPPER).flex_none().child(stepper(
                    format!("knowledge-{i}-points"),
                    k.points,
                    0..=rating,
                    cx,
                    move |r, c, v| edit_knowledge(r, c, i, |k| k.points = v),
                )));
        } else {
            row = row.children([STEPPER; 2].map(|width| cell(width).flex_none()));
        }
        let remove = remove_button(
            format!("knowledge-{i}-remove"),
            cx,
            move |this, window, cx| {
                let remove = move |_: &Rules, c: &mut Character| remove_knowledge(c, i);
                confirm_losses(this, window, cx, remove, move |this, cx| {
                    this.knowledge_names.remove(i);
                    this.edit(cx, |c| remove_knowledge(c, i))
                })
            },
        );
        rows.push(row.child(cell(REMOVE).flex_none().child(remove)));
    }
    for soft in softs {
        let skill = soft.skill.as_ref();
        let name = skill.map(|id| skill_label(rules, id, &soft.detail));
        let name = name.or(soft.detail.clone()).unwrap_or_default();
        let rating = soft.rating.unwrap_or(0).to_string();
        let row = ruled_row(cx)
            .gap_2p5()
            .py_1()
            .child(div().flex_1().min_w_0().child(name))
            .child(
                cell(KIND)
                    .flex_none()
                    .child(note(display_name(rules, "gear", &soft.id), cx)),
            )
            .child(cell(NATIVE).flex_none())
            .child(cell(STEPPER).flex_none().text_center().child(rating))
            .children([STEPPER, REMOVE].map(|width| cell(width).flex_none()));
        rows.push(row);
    }
    let add = add_button(
        "knowledge-add",
        "Add knowledge skill",
        cx,
        |this, window, cx| {
            this.knowledge_names
                .push(new_row_input(KNOWLEDGE_NAME, window, cx));
            edit_with_rules(this, cx, add_knowledge);
        },
    );
    let head = list_head(
        "Knowledge and languages",
        String::new(),
        vec![add.into_any_element()],
        cx,
    );
    magic_list(head, rows, "No knowledge skills added", cx)
        .w_full()
        .max_w(px(PAGE))
}

pub(super) const KNOWLEDGE_NAME: RowList = (|p| &p.knowledge_names, rename_knowledge);
