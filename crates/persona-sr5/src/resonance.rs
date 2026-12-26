use super::*;

/// The resonance priority's free skills, the learned complex forms and the Resonance actions.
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
        .children(available.then(|| actions(rules, character, cx)))
}

/// The Resonance actions with a test.
fn actions(rules: &Rules, character: &Character, cx: &App) -> Div {
    let rows = resonance_tests(rules).into_iter().map(|(name, id, test)| {
        let pool = character.resonance_pool(rules, id);
        let limit = match test.limit {
            Some(limit) => action_limit(rules, id, &name, &character.limit(rules, limit), cx),
            None => LEVEL.into_any_element(),
        };
        let about = resonance_test_text(rules, test);
        action_row(rules, id, name, about, pool, Some(limit), cx)
    });
    let rows = rows.collect();
    let hint =
        "The Level is that of the complex form or sprite. The persona has to be the living one.";
    action_list("Resonance actions", rows, cx).child(muted(hint, cx).pt_2().text_xs())
}

/// The limit of tests that go by the Level of a complex form or sprite.
pub(super) const LEVEL: &str = "Level";

/// The Resonance actions with a test, by name, each with its id.
pub(super) fn resonance_tests(rules: &Rules) -> Vec<(String, &str, &ResonanceTest)> {
    let actions = rules.resonance_actions.iter();
    let tests = actions.filter_map(|a| {
        let name = display_name(rules, "resonance-actions", &a.id);
        Some((name, a.id.as_str(), a.test.as_ref()?))
    });
    let mut tests: Vec<_> = tests.collect();
    tests.sort_by(|(a, ..), (b, ..)| a.cmp(b));
    tests
}

/// "Software + RES [Level]"
pub(super) fn resonance_test_text(rules: &Rules, test: &ResonanceTest) -> String {
    let limit = test.limit.map_or(LEVEL.into(), |l| format!("{l:?}"));
    let skill = display_name(rules, "skills", &test.skill);
    format!("{skill} + {} [{limit}]", abbreviation(Attribute::Resonance))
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
                let versions: Vec<_> = MatrixAttribute::ALL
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
                about: [
                    ("Target", target_text(form.target)),
                    ("Duration", format!("{:?}", form.duration)),
                    ("Fading", level_text("Level", form.fading)),
                ]
                .into_iter()
                .chain(source)
                .collect(),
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
