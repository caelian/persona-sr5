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

/// The resonance priority's free skills and the learned complex forms.
pub(super) fn resonance(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let Some(magic) = character.magic.as_ref() else {
        return div();
    };
    // Learned forms stay listed after a type change so they can be removed.
    let available = character.magic_attribute(rules) == Some(Attribute::Resonance);
    let forms = complex_forms(rules, character, available, &magic.complex_forms, cx);
    div()
        .v_flex()
        .gap_6()
        .w_full()
        .max_w(px(PAGE))
        .text_sm()
        .children(free_skills(rules, character, Attribute::Resonance, cx))
        .child(forms)
}

pub(super) fn form_label(rules: &Rules, pick: &ComplexFormPick) -> String {
    let name = display_name(rules, "complex-forms", &pick.id);
    let version = pick.matrix_attribute.map(matrix_attribute_name);
    versioned(name, version.map(str::to_owned))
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
    let rows: Vec<_> = learned
        .iter()
        .enumerate()
        .map(|(i, pick)| {
            let label = form_label(rules, pick);
            magic_row(label, String::new(), format!("form-{i}"), cx, move |m| {
                m.complex_forms.remove(i);
            })
        })
        .collect();
    let add = |pick: ComplexFormPick| -> MenuAction {
        Rc::new(move |this, _, cx| {
            let pick = pick.clone();
            this.edit(cx, |c| learn(c, |m| &mut m.complex_forms, pick))
        })
    };
    let forms = rules
        .complex_forms
        .iter()
        .filter(|form| available && allowed(rules, character, "complex-forms", &form.id))
        .filter_map(|form| {
            let pick = |matrix_attribute| ComplexFormPick {
                id: form.id.clone(),
                matrix_attribute,
            };
            let new = |p: &ComplexFormPick| !learned.contains(p);
            let action = if form.per_matrix_attribute {
                let versions: Vec<_> = MATRIX_ATTRIBUTES
                    .into_iter()
                    .map(|a| (a, pick(Some(a))))
                    .filter(|(_, p)| new(p))
                    .map(|(a, p)| (matrix_attribute_name(a).to_string(), add(p)))
                    .collect();
                (!versions.is_empty()).then_some(Pick::Choose("Matrix attribute", versions))
            } else {
                let p = pick(None);
                new(&p).then(|| Pick::Add(add(p)))
            };
            let source = source_text(rules, "complex-forms", &form.id);
            Some(Offer {
                about: source.into_iter().collect(),
                ..Offer::new(name(&form.id), action?)
            })
        })
        .collect();
    let (free, max) = character.complex_form_limits(rules);
    let about = format!("{} learned: {free} free, at most {max}", learned.len());
    let add = picker("form-add", "Add complex form", forms, cx);
    let add = add.into_iter().collect();
    let head = list_head("Complex forms", about, add, cx);
    magic_list(head, rows, "No complex forms learned", cx)
}
