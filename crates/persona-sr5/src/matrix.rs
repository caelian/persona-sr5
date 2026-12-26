use super::*;
use persona_sr5_core::character::MatrixPersona;
use persona_sr5_core::edit::gear::{arrange, run_persona};

/// The width of the left column.
const DEVICE: f32 = 320.0;
/// The width of the number columns.
const NUMBER: f32 = 72.0;

/// The persona with its Matrix attributes, and the tests of the Matrix actions.
pub(super) fn matrix(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let Some(persona) = character.persona(rules) else {
        return div();
    };
    let left = device(rules, character, &persona, cx);
    columns(DEVICE, left, actions(rules, character, cx)).text_sm()
}

/// What the persona runs on, and the attributes that gives it.
fn device(
    rules: &Rules,
    character: &Character,
    persona: &MatrixPersona,
    cx: &mut Context<Persona>,
) -> Div {
    let label = |pick: Option<&GearPick>| match pick {
        Some(pick) => gear_label(rules, pick),
        None => "Living persona".into(),
    };
    let living = character.living_persona(rules).map(|_| (label(None), None));
    let devices = character.persona_devices(rules).into_iter();
    let devices = devices.map(|(place, pick)| (label(Some(pick)), Some(place)));
    let options: Vec<_> = living.into_iter().chain(devices).collect();
    let current = label(persona.device.as_ref().map(|(_, pick)| *pick));
    let runs_on = match options.len() {
        1 => current.into_any_element(),
        _ => select("matrix-device", current, options, cx, |_, c, place| {
            run_persona(c, place.as_ref())
        }),
    };
    let mut lines = vec![
        line("Runs on".into(), runs_on, false, cx),
        line(
            "Device Rating".into(),
            persona.device_rating.to_string(),
            false,
            cx,
        ),
    ];
    for attribute in MatrixAttribute::ALL {
        let value = attribute_value(rules, persona, attribute, cx);
        let name = matrix_attribute_name(attribute).into();
        lines.push(line(name, value, false, cx));
    }
    let array = |pick: &GearPick| pick.gear(rules)?.attribute_array;
    let about = match &persona.device {
        None => "They follow from Charisma, Intuition, Logic and Willpower.",
        Some((_, pick)) if array(pick).is_some() => {
            "Choosing a value trades it with the attribute that has it."
        }
        Some(_) => "Attack and Sleaze need a cyberdeck.",
    };
    div()
        .v_flex()
        .child(list_head("Persona", String::new(), Vec::new(), cx))
        .children(lines)
        .child(muted(about, cx).pt_2().text_xs())
}

/// The number; on a deck with a menu of the values it can have instead.
fn attribute_value(
    rules: &Rules,
    persona: &MatrixPersona,
    attribute: MatrixAttribute,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let value = persona.attribute(attribute);
    let label = value.map_or("–".into(), |n| n.to_string());
    let deck = persona.device.as_ref().and_then(|(place, pick)| {
        let array = pick.gear(rules)?.attribute_array?;
        Some((place.clone(), array))
    });
    let Some((place, array)) = deck else {
        return label.into_any_element();
    };
    let mut steps: Vec<_> = array.into_iter().enumerate().collect();
    // Highest first, so equal ones are next to each other.
    steps.dedup_by_key(|(_, n)| *n);
    steps.retain(|(_, n)| Some(*n) != value);
    let options = steps.into_iter().map(|(step, n)| (n.to_string(), step));
    let id = format!("matrix-{attribute:?}");
    select(id, label, options.collect(), cx, move |_, c, step| {
        arrange(c, &place, attribute, step)
    })
}

/// The actions with a test: its dice and its limit.
fn actions(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let title = |text: &'static str| cell(NUMBER).flex_none().child(text);
    let head = head_row(cx)
        .child(div().flex_1().child("Action"))
        .children([title("Dice"), title("Limit")]);
    let mut tests: Vec<_> = rules.matrix_actions.iter().collect();
    tests.sort_by_cached_key(|a| display_name(rules, "matrix-actions", &a.id));
    let rows = tests.into_iter().filter_map(|action| {
        let test = action.test.as_ref()?;
        let name = display_name(rules, "matrix-actions", &action.id);
        let pool = character.matrix_pool(rules, &action.id).map(|pool| {
            let of = Breakdown::pool(rules, name.clone(), &pool);
            of.button(format!("{}-dice", action.id), cx)
        });
        let limit = character.matrix_limit(rules, &action.id).map(|limit| {
            let title = format!("{name}: limit");
            let of = Breakdown::value(rules, title, limit.total().to_string(), &limit);
            of.button(format!("{}-limit", action.id), cx)
        });
        let numbers = [pool, limit].map(|n| {
            let n = n.unwrap_or("–".into_any_element());
            cell(NUMBER).flex_none().font_semibold().child(n)
        });
        let about = format!(
            "{} + {} [{}]",
            display_name(rules, "skills", &test.skill),
            abbreviation(test.attribute),
            matrix_attribute_name(test.limit)
        );
        let name = name_cell(name, about, false, cx);
        Some(ruled_row(cx).child(name).children(numbers))
    });
    let rows: Vec<_> = rows.collect();
    div()
        .v_flex()
        .child(list_head("Matrix actions", String::new(), Vec::new(), cx))
        .child(head)
        .children(rows)
}
