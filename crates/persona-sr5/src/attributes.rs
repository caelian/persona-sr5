use super::*;

pub(super) fn attributes(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let Some(metatype) = rules.metatypes.iter().find(|m| m.id == character.metatype) else {
        return div().child(Label::new("Unknown metatype"));
    };
    let with_points = !matches!(character.creation, Creation::PointBuy { .. });
    let mut header = div()
        .h_flex()
        .font_semibold()
        .child(cell(120.0).child("Attribute"))
        .child(cell(120.0).child("Rating"));
    if with_points {
        header = header.child(cell(120.0).child("Points"));
    }
    let mut table = div()
        .v_flex()
        .gap_1()
        .child(header.child(cell(80.0).child("Karma")));
    // Magic/Resonance starts at the magic type's rating; no row while the type is unavailable.
    let magic = character
        .magic_start(rules)
        .and_then(|(a, start)| Some((a, start, character.attribute_max(rules, a)?)));
    let rows = NATURAL
        .into_iter()
        .map(|a| {
            let range = metatype.attributes.get(a).unwrap();
            let max = character.attribute_max(rules, a).unwrap_or(range.max);
            (a, range.min, max)
        })
        .chain(magic);
    for (attribute, min, max) in rows {
        let rating = character.attributes.get(&attribute).copied().unwrap_or(min);
        let points = character
            .attribute_points
            .get(&attribute)
            .copied()
            .unwrap_or(0);
        // SR5 notation "5 (6)": natural rating, augmented in brackets.
        let augmented = Some(character.attribute(rules, attribute))
            .filter(|&a| character.attributes.contains_key(&attribute) && a != rating)
            .map(|a| format!("({a})"));
        let mut row = div()
            .h_flex()
            .child(cell(120.0).child(format!("{attribute:?}")))
            .child(
                cell(120.0)
                    .h_flex()
                    .gap_1()
                    .child(stepper(
                        format!("{attribute:?}-rating"),
                        rating,
                        min..=max,
                        cx,
                        move |c, rating| set_attribute(c, attribute, min, rating),
                    ))
                    .children(augmented),
            );
        if with_points {
            row = row.child(cell(120.0).child(stepper(
                format!("{attribute:?}-points"),
                points,
                0..=rating.saturating_sub(min),
                cx,
                move |c, points| set_or_remove(&mut c.attribute_points, attribute, points),
            )));
        }
        table = table.child(
            row.child(cell(80.0).child(character.attribute_karma(rules, attribute).to_string())),
        );
    }
    table
}

/// Lowering a rating clamps its points; nothing else is adjusted.
fn set_attribute(character: &mut Character, attribute: Attribute, min: u8, rating: u8) {
    character.attributes.insert(attribute, rating);
    let points = character
        .attribute_points
        .get(&attribute)
        .copied()
        .unwrap_or(0);
    set_or_remove(
        &mut character.attribute_points,
        attribute,
        points.min(rating.saturating_sub(min)),
    );
}
