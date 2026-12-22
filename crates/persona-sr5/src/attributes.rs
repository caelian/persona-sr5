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

/// Moves natural ratings outside the new metatype's range to its nearest end.
pub(super) fn set_metatype(rules: &Rules, character: &mut Character, id: String) {
    let Some(metatype) = rules.metatypes.iter().find(|m| m.id == id) else {
        return;
    };
    character.metatype = id;
    for attribute in NATURAL {
        let (Some(range), Some(&rating)) = (
            metatype.attributes.get(attribute),
            character.attributes.get(&attribute),
        ) else {
            continue;
        };
        let max = character
            .attribute_max(rules, attribute)
            .unwrap_or(range.max);
        let rating = rating.min(max).max(range.min);
        set_attribute(character, attribute, range.min, rating);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_metatype_fits_the_ratings_to_its_range() {
        let (rules, mut c) = rules_and_human();
        c.attributes = NATURAL.map(|a| (a, 3)).into();
        c.attributes.insert(Attribute::Logic, 6);
        c.attribute_points = [(Attribute::Logic, 5), (Attribute::Body, 2)].into();
        set_metatype(&rules, &mut c, "troll".into());
        let troll = rules.metatypes.iter().find(|m| m.id == "troll").unwrap();
        let range = |a| troll.attributes.get(a).unwrap();
        let logic = range(Attribute::Logic);
        assert!(logic.max < 6);
        assert_eq!(c.attributes[&Attribute::Logic], logic.max);
        assert_eq!(c.attribute_points[&Attribute::Logic], logic.max - logic.min);
        // At the new minimum there are no ranks left to pay.
        assert_eq!(c.attributes[&Attribute::Body], range(Attribute::Body).min);
        assert!(!c.attribute_points.contains_key(&Attribute::Body));
        assert_eq!(c.attributes[&Attribute::Intuition], 3);

        // Exceptional Attribute raises the maximum by one.
        c.attributes.insert(Attribute::Logic, 6);
        c.qualities.push(QualityPick {
            id: "exceptional-attribute".into(),
            attribute: Some(Attribute::Logic),
            ..Default::default()
        });
        set_metatype(&rules, &mut c, "troll".into());
        assert_eq!(c.attributes[&Attribute::Logic], logic.max + 1);
    }
}
