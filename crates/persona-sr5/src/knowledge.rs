use super::*;

const KINDS: [KnowledgeKind; 5] = [
    KnowledgeKind::Street,
    KnowledgeKind::Academic,
    KnowledgeKind::Professional,
    KnowledgeKind::Interest,
    KnowledgeKind::Language,
];

/// The width of the column beside the name.
const KIND: f32 = 120.0;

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
            .child(cell(STEPPER).child("Rating"))
            .child(cell(STEPPER).child("From points"))
            .child(cell(REMOVE));
        rows.push(head);
    }
    let kinds: Vec<_> = KINDS.map(|k| (format!("{k:?}"), k)).to_vec();
    let natives_full = character.knowledge.iter().filter(|k| k.native).count()
        >= usize::from(character.native_languages_max(rules));
    for (i, (k, name)) in character.knowledge.iter().zip(names).enumerate() {
        let below = below_name(rules, i, k, natives_full, cx);
        let name = name_input_cell(name).v_flex().gap_1().child(below);
        let mut row =
            ruled_row(cx)
                .gap_2p5()
                .py_1()
                .child(name)
                .child(cell(KIND).flex_none().child(select(
                    format!("knowledge-{i}-kind"),
                    format!("{:?}", k.kind),
                    kinds.clone(),
                    cx,
                    move |r, c, kind| edit_knowledge(r, c, i, |k| k.kind = kind),
                )));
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
            .child(cell(STEPPER).flex_none().text_center().child(rating))
            .children([STEPPER, REMOVE].map(|width| cell(width).flex_none()));
        rows.push(row);
    }
    let listed = picker(
        "knowledge-add",
        "Add knowledge skill",
        offers(rules, character),
        cx,
    );
    let custom = add_button(
        "knowledge-add-custom",
        "Add custom",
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
        listed
            .into_iter()
            .chain([custom.into_any_element()])
            .collect(),
        cx,
    );
    magic_list(head, rows, "No knowledge skills added", cx)
        .w_full()
        .max_w(px(PAGE))
}

/// The line below a skill's name: its specialization, and whether a language is native.
fn below_name(
    rules: &Rules,
    i: usize,
    k: &KnowledgePick,
    natives_full: bool,
    cx: &mut Context<Persona>,
) -> Div {
    let key = format!("knowledge-{i}");
    let mut line = div().h_flex().flex_wrap().gap_2().text_xs();
    if !k.native {
        let chosen = k.specializations.first().cloned();
        let label = chosen.unwrap_or("No specialization".into());
        let listed = rules.knowledge_named(&k.name);
        let names = listed.map(|listed| specialization_names(rules, listed));
        let names = names.unwrap_or_default().into_iter();
        // One is stored by its name; an open one never is, so its id finds the answers.
        let names = names.map(|(id, name)| match asked_detail(&name) {
            Some(_) => (name, id),
            None => (name.clone(), name),
        });
        let names = names.collect();
        let answers = |id: &str| usual_answers(rules, id);
        let set = move |r: &Rules, c: &mut Character, listed: Option<String>, custom| {
            edit_knowledge(r, c, i, |k| {
                k.specializations = listed.or(custom).into_iter().collect()
            })
        };
        line = line.child(specialization_menu(
            &key, label, &k.name, names, answers, cx, set,
        ));
        if !k.specializations.is_empty() {
            let toggle = checkbox(
                format!("{key}-spec-points"),
                k.specialization_points > 0,
                cx,
                move |r, c, on| edit_knowledge(r, c, i, |k| k.specialization_points = on.into()),
            );
            line = line.child(paid_with_point(&key, toggle.label("Point")));
        }
    }
    if k.kind == KnowledgeKind::Language {
        let native = checkbox(format!("{key}-native"), k.native, cx, move |r, c, on| {
            edit_knowledge(r, c, i, |k| k.native = on)
        });
        line = line.child(native.label("Native").disabled(!k.native && natives_full));
    }
    line
}

/// The ids and names of a listed skill's specializations.
fn specialization_names(rules: &Rules, listed: &KnowledgeSkill) -> Vec<(String, String)> {
    let text = rules.text("en", "knowledge-skills", &listed.id);
    let ids = listed.specializations.iter();
    let names = ids.filter_map(|id| Some((id.clone(), text?.specializations.get(id)?.clone())));
    names.collect()
}

/// The usual names for what the open specialization `id` asks for.
fn usual_answers(rules: &Rules, id: &str) -> Vec<String> {
    let mut skills = rules.knowledge_skills.iter();
    let answering = skills.find(|k| k.answers.as_deref() == Some(id));
    let names = answering.map(|k| specialization_names(rules, k));
    let names = names.unwrap_or_default().into_iter();
    names.map(|(_, name)| name).collect()
}

/// The listed skills the character doesn't have yet.
fn offers(rules: &Rules, character: &Character) -> Vec<Offer> {
    let known = |k: &KnowledgeSkill| {
        let mut picks = character.knowledge.iter();
        picks.any(|pick| rules.names_knowledge(&k.id, &pick.name))
    };
    let listed = rules.knowledge_skills.iter().filter(|k| !known(k));
    listed
        .map(|k| {
            let name = display_name(rules, "knowledge-skills", &k.id);
            let kind = k.kind;
            let usual = specialization_names(rules, k).into_iter();
            let usual = usual.map(|(_, name)| match asked_detail(&name) {
                Some(detail) => format!("{detail}…"),
                None => name,
            });
            let usual = usual.collect::<Vec<_>>().join(", ");
            let about = [("Specializations", usual)];
            let about = about.into_iter().filter(|(_, names)| !names.is_empty());
            let add: MenuAction = {
                let name = name.clone();
                Rc::new(move |this, window, cx| {
                    edit_with_rules(this, cx, |r, c| {
                        add_named_knowledge(r, c, name.clone(), kind)
                    });
                    this.show_names(window, cx);
                })
            };
            Offer {
                note: format!("{kind:?}"),
                group: Some(format!("{kind:?}")),
                about: about.collect(),
                ..Offer::new(name, Pick::Add(add))
            }
        })
        .collect()
}

pub(super) const KNOWLEDGE_NAME: RowList = (|p| &p.knowledge_names, rename_knowledge);
