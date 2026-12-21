use super::*;

/// What the resonance priority gives for free.
pub(super) fn resonance(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let mut list = DescriptionList::new().columns(1);
    let option = character.magic_option(rules);
    if let Some(o) = option.filter(|o| o.complex_forms > 0) {
        list = list.item("Free complex forms", o.complex_forms.to_string(), 1);
    }
    div().v_flex().gap_4().child(list).children(free_skills(
        rules,
        character,
        Attribute::Resonance,
        cx,
    ))
}
