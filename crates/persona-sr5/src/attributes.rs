use super::*;

/// Column widths beside the steppers; the name takes the rest.
const AUGMENTED: f32 = 64.0;
const KARMA: f32 = 36.0;

/// The attributes by kind, beside the values they lead to.
pub(super) fn attributes(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let Some(metatype) = rules.metatypes.iter().find(|m| m.id == character.metatype) else {
        return div().child("Unknown metatype");
    };
    let mut header = head_row(cx)
        .gap_2p5()
        .pl_2()
        .child(div().flex_1().child("Attribute"))
        .child(cell(STEPPER).child("Rating"))
        .child(cell(AUGMENTED).child("Augmented"));
    if has_points(character) {
        header = header.child(cell(STEPPER).child("From points"));
    }
    let mut table = div()
        .v_flex()
        .child(header.child(cell(KARMA).child("Karma")));
    // Magic/Resonance starts at the magic type's rating; no row while the type is unavailable.
    let magic = character
        .magic_start(rules)
        .and_then(|(a, start)| Some((a, start, character.attribute_max(rules, a)?)));
    let natural = |attributes: &[Attribute]| -> Vec<_> {
        attributes
            .iter()
            .map(|&a| {
                let range = metatype.attributes.get(a).unwrap();
                let max = character.attribute_max(rules, a).unwrap_or(range.max);
                (a, range.min, max)
            })
            .collect()
    };
    let special = natural(&NATURAL[8..]).into_iter().chain(magic).collect();
    for (title, rows) in [
        ("Physical", natural(&NATURAL[..4])),
        ("Mental", natural(&NATURAL[4..8])),
        ("Special", special),
    ] {
        table = table.child(heading(title, cx).text_base().pt_4().pb_1());
        for (attribute, min, max) in rows {
            table = table.child(attribute_row(rules, character, attribute, min, max, cx));
        }
    }
    let stats = checked_stats(rules, character, cx);
    columns(480.0, table, stats).text_sm()
}

fn attribute_row(
    rules: &Rules,
    character: &Character,
    attribute: Attribute,
    min: u8,
    max: u8,
    cx: &mut Context<Persona>,
) -> Div {
    let bought = character.attributes.get(&attribute).copied().unwrap_or(min);
    let rating = bought - character.rating_loss(rules, attribute).min(bought);
    let special = matches!(attribute, Attribute::Magic | Attribute::Resonance);
    let loss = Some(character.essence_loss(rules)).filter(|n| special && *n > 0);
    let lowest = min.saturating_sub(loss.unwrap_or(0));
    let mut range = if lowest == max {
        max.to_string()
    } else {
        format!("{lowest} to {max}")
    };
    if let Some(loss) = loss {
        range += &format!(", Essence -{loss}");
    }
    let augmented = Some(character.attribute(rules, attribute))
        .filter(|&a| character.attributes.contains_key(&attribute) && a != rating)
        .map(|a| a.to_string());
    let mut row = ruled_row(cx)
        .gap_2p5()
        .pl_2()
        .child(name_cell(format!("{attribute:?}"), range, false, cx))
        .child(cell(STEPPER).child(stepper(
            format!("{attribute:?}-rating"),
            rating,
            lowest..=max,
            cx,
            move |r, c, rating| rate_attribute(r, c, attribute, min, rating),
        )))
        .child(
            cell(AUGMENTED)
                .font_semibold()
                .text_color(cx.theme().primary)
                .children(augmented),
        );
    if has_points(character) {
        let points = character
            .attribute_points
            .get(&attribute)
            .copied()
            .unwrap_or(0);
        let mut paid = cell(STEPPER);
        if max > lowest || points > 0 {
            paid = paid.child(stepper(
                format!("{attribute:?}-points"),
                points,
                0..=bought.saturating_sub(min),
                cx,
                move |r, c, points| set_attribute_points(r, c, attribute, points),
            ));
        }
        row = row.child(paid);
    }
    let karma = character.attribute_karma(rules, attribute).to_string();
    row.child(muted(karma, cx).w(px(KARMA)))
}
