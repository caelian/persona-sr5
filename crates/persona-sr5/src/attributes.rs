use super::*;

/// Column widths beside the steppers; the name takes the rest.
const AUGMENTED: f32 = 64.0;
const KARMA: f32 = 36.0;

/// The attributes by kind, beside the values they lead to.
pub(super) fn attributes(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let Some(metatype) = rules.metatypes.iter().find(|m| m.id == character.metatype) else {
        return div().child(Label::new("Unknown metatype"));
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
                move |r, c, points| {
                    let rating = c.natural(r, attribute);
                    set_or_remove(&mut c.attribute_points, attribute, points);
                    c.set_natural(r, attribute, rating);
                },
            ));
        }
        row = row.child(paid);
    }
    let karma = character.attribute_karma(rules, attribute).to_string();
    row.child(muted(karma, cx).w(px(KARMA)))
}

/// Sets a natural rating; new ranks take points while there are any, and first fill what
/// Essence loss eats beyond the start.
fn rate_attribute(rules: &Rules, c: &mut Character, attribute: Attribute, min: u8, rating: u8) {
    c.attributes.entry(attribute).or_insert(min);
    let pool = if NATURAL[..8].contains(&attribute) {
        "attribute points"
    } else {
        "special attribute points"
    };
    while c.natural(rules, attribute) < rating {
        *c.attributes.entry(attribute).or_default() += 1;
        c.spend_points(rules, pool, 1, |c| {
            *c.attribute_points.entry(attribute).or_default() += 1
        });
    }
    if c.natural(rules, attribute) > rating {
        let bought = rating + c.rating_loss(rules, attribute);
        set_attribute(c, attribute, min, bought);
    }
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

/// The ranks of a natural attribute above the metatype's start.
pub(super) fn attribute_ranks(rules: &Rules, character: &Character, attribute: Attribute) -> u8 {
    let metatype = rules.metatypes.iter().find(|m| m.id == character.metatype);
    let range = metatype.and_then(|m| m.attributes.get(attribute));
    let rating = character.attributes.get(&attribute).copied().unwrap_or(0);
    range.map_or(0, |range| rating.saturating_sub(range.min))
}

/// The natural ratings start from the new metatype's minimums and keep their ranks, up
/// to its maximums.
pub(super) fn set_metatype(rules: &Rules, character: &mut Character, id: String) {
    let Some(metatype) = rules.metatypes.iter().find(|m| m.id == id) else {
        return;
    };
    let ranks = NATURAL.map(|a| (a, attribute_ranks(rules, character, a)));
    character.metatype = id;
    for (attribute, ranks) in ranks {
        let Some(range) = metatype.attributes.get(attribute) else {
            continue;
        };
        if !character.attributes.contains_key(&attribute) {
            continue;
        }
        let max = character
            .attribute_max(rules, attribute)
            .unwrap_or(range.max);
        let rating = range.min.saturating_add(ranks).min(max);
        set_attribute(character, attribute, range.min, rating);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_ranks_take_free_points() {
        let (rules, mut c) = rules_and_human();
        c.attributes = NATURAL.map(|a| (a, 1)).into();
        let body = Attribute::Body;
        let points = |c: &Character, a| c.attribute_points.get(&a).copied().unwrap_or(0);
        // Point-buy has none.
        rate_attribute(&rules, &mut c, body, 1, 3);
        assert_eq!(points(&c, body), 0);
        // E gives 12 attribute points, D gives a human 3 special ones.
        c.creation = Creation::Priority {
            level: None,
            priorities: Priorities {
                metatype: Priority::D,
                attributes: Priority::E,
                magic: Priority::A,
                skills: Priority::B,
                resources: Priority::C,
            },
        };
        // Ranks already paid with Karma stay that way.
        rate_attribute(&rules, &mut c, body, 1, 4);
        assert_eq!(points(&c, body), 1);
        c.attribute_points.insert(Attribute::Agility, 9);
        rate_attribute(&rules, &mut c, Attribute::Logic, 1, 6);
        assert_eq!(points(&c, Attribute::Logic), 2);
        rate_attribute(&rules, &mut c, Attribute::Edge, 2, 6);
        assert_eq!(points(&c, Attribute::Edge), 3);
        // Karma ranks go first.
        rate_attribute(&rules, &mut c, Attribute::Logic, 1, 3);
        assert_eq!(points(&c, Attribute::Logic), 2);
        // A broken file's points don't overflow.
        c.attribute_points.insert(Attribute::Edge, u8::MAX);
        c.spend_points(&rules, "special attribute points", 1, |c| {
            *c.attribute_points.get_mut(&Attribute::Edge).unwrap() += 1
        });
        assert_eq!(points(&c, Attribute::Edge), u8::MAX);
    }

    #[test]
    fn magic_is_rated_with_its_essence_loss() {
        let (rules, mut c) = rules_and_human();
        c.magic = Some(Magic {
            kind: "adept".into(),
            ..Magic::default()
        });
        let magic = Attribute::Magic;
        c.attributes.insert(magic, 1);
        // 2.5 Essence lost: 3 points, of which the start covers 1.
        let implants = "[[gear]]\nid = \"control-rig\"\nrating = 2\n\
            [[gear]]\nid = \"cybereyes\"\nrating = 4\n";
        let mut c = Character::from_toml(&(c.to_toml().unwrap() + implants)).unwrap();
        for rating in [3, 1, 0, 2] {
            rate_attribute(&rules, &mut c, magic, 1, rating);
            assert_eq!(c.natural(&rules, magic), rating);
            assert_eq!(c.attributes[&magic], rating + 1);
        }
        // Special points fill the rest of the hole before they add a rank.
        let mut c = c.clone();
        c.creation = Creation::Priority {
            level: None,
            priorities: Priorities {
                metatype: Priority::A,
                attributes: Priority::B,
                magic: Priority::D,
                skills: Priority::C,
                resources: Priority::E,
            },
        };
        let start = c.magic_start(&rules).unwrap().1;
        assert!(start < 3);
        c.attributes.insert(magic, start);
        c.attribute_points.clear();
        rate_attribute(&rules, &mut c, magic, start, 2);
        assert_eq!(c.natural(&rules, magic), 2);
        assert_eq!(c.attribute_points[&magic], 3 - start + 2);
        assert_eq!(c.attribute_karma(&rules, magic), 0);
        rate_attribute(&rules, &mut c, magic, start, 1);
        assert_eq!(c.natural(&rules, magic), 1);
        assert_eq!(c.attribute_points[&magic], 3 - start + 1);
    }

    #[test]
    fn a_new_metatype_moves_the_ratings_with_its_start() {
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
        // The two ranks and their points stay.
        let body = range(Attribute::Body).min + 2;
        assert_eq!(c.attributes[&Attribute::Body], body);
        assert_eq!(c.attribute_points[&Attribute::Body], 2);
        // Back to human, only the rank above the troll's maximum is gone.
        let mut human = c.clone();
        set_metatype(&rules, &mut human, "human".into());
        assert_eq!(human.attributes[&Attribute::Body], 3);
        assert_eq!(human.attributes[&Attribute::Logic], 5);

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
