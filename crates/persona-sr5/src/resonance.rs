use super::*;

const MATRIX_ATTRIBUTES: [MatrixAttribute; 4] = [
    MatrixAttribute::Attack,
    MatrixAttribute::Sleaze,
    MatrixAttribute::DataProcessing,
    MatrixAttribute::Firewall,
];

fn matrix_attribute_name(a: MatrixAttribute) -> &'static str {
    match a {
        MatrixAttribute::Attack => "Attack",
        MatrixAttribute::Sleaze => "Sleaze",
        MatrixAttribute::DataProcessing => "Data Processing",
        MatrixAttribute::Firewall => "Firewall",
    }
}

/// Complex form limits, the resonance priority's free skills, and the learned
/// complex forms.
pub(super) fn resonance(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let Some(magic) = character.magic.as_ref() else {
        return div();
    };
    let (free, max) = character.complex_form_limits(rules);
    let list = DescriptionList::new().columns(1).item(
        "Complex forms",
        format!(
            "learned {}, free {free}, at most {max}",
            magic.complex_forms.len()
        ),
        1,
    );
    // Learned forms stay listed after a type change so they can be removed.
    let available = character.magic_attribute(rules) == Some(Attribute::Resonance);
    div()
        .v_flex()
        .gap_4()
        .child(list)
        .children(free_skills(rules, character, Attribute::Resonance, cx))
        .child(complex_forms(
            rules,
            character,
            available,
            &magic.complex_forms,
            cx,
        ))
}

pub(super) fn form_label(rules: &Rules, pick: &ComplexFormPick) -> String {
    let name = display_name(rules, "complex-forms", &pick.id);
    match pick.matrix_attribute {
        Some(a) => format!("{name} ({})", matrix_attribute_name(a)),
        None => name,
    }
}

/// Learned complex forms; each Matrix attribute version is learned on its own.
fn complex_forms(
    rules: &Rules,
    character: &Character,
    available: bool,
    learned: &[ComplexFormPick],
    cx: &mut Context<Persona>,
) -> Div {
    let name = |id: &str| display_name(rules, "complex-forms", id);
    let mut section = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child("Complex forms"));
    for (i, pick) in learned.iter().enumerate() {
        let label = form_label(rules, pick);
        section = section.child(magic_row(label, format!("form-{i}"), cx, move |m| {
            m.complex_forms.remove(i);
        }));
    }
    if !available {
        return section;
    }
    let add = |pick: ComplexFormPick| -> MenuAction {
        Rc::new(move |this, _, cx| {
            let pick = pick.clone();
            this.edit(cx, |c| {
                if let Some(m) = &mut c.magic
                    && !m.complex_forms.contains(&pick)
                {
                    m.complex_forms.push(pick);
                }
            })
        })
    };
    let forms = rules
        .complex_forms
        .iter()
        .filter(|form| allowed(rules, character, "complex-forms", &form.id))
        .filter_map(|form| {
            let pick = |matrix_attribute| ComplexFormPick {
                id: form.id.clone(),
                matrix_attribute,
            };
            let new = |p: &ComplexFormPick| !learned.contains(p);
            if !form.per_matrix_attribute {
                let p = pick(None);
                return new(&p).then(|| Node::Item(name(&form.id), add(p)));
            }
            let versions: Vec<Node> = MATRIX_ATTRIBUTES
                .into_iter()
                .map(|a| (a, pick(Some(a))))
                .filter(|(_, p)| new(p))
                .map(|(a, p)| Node::Item(matrix_attribute_name(a).into(), add(p)))
                .collect();
            (!versions.is_empty()).then(|| Node::Sub(name(&form.id), versions))
        })
        .collect();
    section.child(
        div()
            .h_flex()
            .child(tree_menu("form-add", "Add complex form".into(), forms, cx)),
    )
}
