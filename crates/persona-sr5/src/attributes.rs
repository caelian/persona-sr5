use super::*;

/// Column widths beside the steppers; the name takes the rest.
const AUGMENTED: f32 = 64.0;
const KARMA: f32 = 36.0;

/// The attributes by kind, beside the values they lead to.
pub(super) fn attributes(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    if rules.metatype(&character.metatype).is_none() {
        return div().child(tr!("Unknown metatype"));
    }
    let mut header = head_row(cx)
        .gap_2p5()
        .pl_2()
        .child(div().flex_1().child(tr!("Attribute")))
        .child(cell(STEPPER).child(tr!("Rating")))
        .child(cell(AUGMENTED).child(tr!("Augmented")));
    if has_points(character) {
        header = header.child(cell(STEPPER).child(tr!("From points")));
    }
    let price = match character.career {
        Some(_) => cell(NEXT).child(tr!("Next rank")),
        None => cell(KARMA).child(tr!("Karma")),
    };
    let mut table = div().v_flex().child(header.child(price));
    for (title, attributes) in [
        (tr!("Physical"), &NATURAL[..4]),
        (tr!("Mental"), &NATURAL[4..8]),
        // No row for Magic or Resonance while the type is unavailable.
        (
            tr!("Special"),
            &[Attribute::Edge, Attribute::Magic, Attribute::Resonance],
        ),
    ] {
        table = table.child(heading(title, cx).text_base().pt_4().pb_1());
        for &attribute in attributes {
            if let Some(min) = attribute_start(rules, character, attribute) {
                table = table.child(attribute_row(rules, character, attribute, min, cx));
            }
        }
    }
    let stats = stats(rules, character, cx);
    columns(480.0, table, stats).text_sm()
}

/// What broken strictures took off the attribute, for good and until atoned for.
fn stricture_notes(character: &Character, attribute: Attribute) -> Vec<String> {
    let lost = character.lost_to_groups(attribute);
    let lost = (lost > 0).then(|| tr!("Stricture broken: -{lost} for good", lost));
    let loss = character.stricture_loss(attribute);
    let loss = (loss > 0).then(|| tr!("Stricture broken: -{loss} until atoned for", loss));
    lost.into_iter().chain(loss).collect()
}

fn attribute_row(
    rules: &Rules,
    character: &Character,
    attribute: Attribute,
    min: u8,
    cx: &mut Context<Persona>,
) -> Div {
    let bought = character.attributes.get(&attribute).copied().unwrap_or(min);
    let rating = bought - character.rating_loss(rules, attribute).min(bought);
    let ratings = attribute_range(rules, character, attribute, min);
    let (lowest, max) = (*ratings.start(), *ratings.end());
    let mut range = if lowest == max {
        max.to_string()
    } else {
        tr!("{lowest} to {max}", lowest, max)
    };
    let special = matches!(attribute, Attribute::Magic | Attribute::Resonance);
    let loss = character.essence_loss(rules);
    if special && loss > 0 {
        range += &tr!(", Essence -{loss}", loss);
    }
    let name = name_cell(attribute_name(attribute).to_owned(), range, false, cx);
    let notes = stricture_notes(character, attribute).into_iter();
    // On lines of their own: beside the range they would leave the name no room.
    let notes: Vec<_> = notes.map(|text| note(text, cx)).collect();
    let augmented = Some(character.attribute(rules, attribute))
        .filter(|&a| character.attributes.contains_key(&attribute) && a != rating)
        .map(|a| a.to_string());
    let mut row = ruled_row(cx)
        .gap_2p5()
        .pl_2()
        .child(
            div()
                .v_flex()
                .flex_1()
                .min_w_0()
                .child(name.flex_none())
                .children(notes),
        )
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
    if character.career.is_some() {
        let rate = rules.point_buy.attribute.into();
        return row.child(next_rank(next_price(rate, rating, max), cx));
    }
    let karma = character.attribute_karma(rules, attribute).to_string();
    row.child(muted(karma, cx).w(px(KARMA)))
}

/// The derived values and test pools of the character, or of its dracoform.
pub(super) fn stats(rules: &Rules, character: &Character, cx: &App) -> Div {
    let d = character.derived(rules);
    // Every value that opens a breakdown is named by its label.
    let button = |of: Breakdown, label: &str| of.button(format!("stat-{label}"), cx);
    let explained = |label: &str, total: String, value: Value| {
        let of = Breakdown::value(rules, label.into(), total, &value);
        (label.to_owned(), button(of, label))
    };
    let value = |label: &str, value: Value| explained(label, value.total().to_string(), value);
    let pool = |label: &str, pool: &DicePool| {
        let of = Breakdown::pool(rules, label.into(), pool);
        (label.to_owned(), button(of, label))
    };
    let text = |label: &str, value: String| (label.to_owned(), value.into_any_element());
    let mut combat = vec![explained(
        tr!("Initiative"),
        initiative_text(&d.initiative),
        character.initiative(rules),
    )];
    let astral = d.astral_initiative.as_ref().map(initiative_text);
    combat.extend(astral.map(|value| text(tr!("Astral initiative"), value)));
    combat.extend([
        value(
            tr!("Physical monitor"),
            character.monitor(rules, Attribute::Body),
        ),
        value(
            tr!("Stun monitor"),
            character.monitor(rules, Attribute::Willpower),
        ),
        value(tr!("Overflow"), character.overflow(rules)),
        text(tr!("Wound modifier"), wound_text(&d)),
    ]);
    combat.extend(combat_tests(rules, character).map(|(label, dice)| pool(&label, &dice)));
    let mut limits = vec![
        value(
            tr!("Physical limit"),
            character.limit(rules, Limit::Physical),
        ),
        value(tr!("Mental limit"), character.limit(rules, Limit::Mental)),
        value(tr!("Social limit"), character.limit(rules, Limit::Social)),
    ];
    if d.unlisted_limits != 0 {
        let by = format!("{:+}", d.unlisted_limits);
        limits.push(explained(
            tr!("Unlisted limits"),
            by,
            character.other_limits(rules),
        ));
    }
    let tests = attribute_tests(rules, character).into_iter();
    let mut tests: Vec<_> = tests.map(|(label, dice)| pool(&label, &dice)).collect();
    tests.push(text(
        tr!("Lift / carry"),
        format!("{} / {} kg", d.lift, d.carry),
    ));
    tests.push(text(tr!("Walk / run"), format!("{} / {} m", d.walk, d.run)));
    tests.push(text(
        tr!("Sprint, per hit"),
        format!("+{} m", d.sprint_per_hit),
    ));
    tests.push(text(tr!("Essence"), character.essence(rules).to_string()));
    // What most characters have none of is listed only when there is some.
    if d.armor > 0 {
        combat.push(explained(
            tr!("Armor"),
            armor_text(&d),
            character.armor(rules),
        ));
    }
    let some = |(label, stat)| {
        let of = character.stat_value(rules, stat);
        (of.total() > 0).then(|| value(label, of))
    };
    combat.extend(combat_extras().into_iter().filter_map(some));
    let known = reputation(rules, character).into_iter();
    let known = known.filter(|(_, of)| of.total() > 0);
    tests.extend(known.map(|(label, of)| value(label, of)));
    let situational = character.situational_dice(rules);
    if !situational.is_empty() {
        let label = tr!("Situational dice");
        let of = Breakdown::situations(rules, label.into(), &situational);
        tests.push((label.into(), button(of, label)));
    }
    let limbs = limb_tests(rules, character).into_iter();
    let limbs = limbs.map(|(name, test)| {
        let [strength, agility] = LIMB_ATTRIBUTES.map(attribute_name);
        let values = format!(
            "{strength} {} · {agility} {}",
            test.values[0], test.values[1]
        );
        text(&name, values)
    });
    let limbs: Vec<_> = limbs.collect();
    let limbs = (!limbs.is_empty()).then_some((tr!("Cyberlimbs"), limbs));
    let sections = [
        (tr!("Combat"), combat),
        (tr!("Limits"), limits),
        (tr!("Tests and movement"), tests),
    ];
    // First, to stand beside the body's attributes.
    let sections = limbs.into_iter().chain(sections);
    div()
        .v_flex()
        .gap_5()
        .text_sm()
        .children(sections.map(|(title, lines)| titled_lines(title, lines, cx)))
}

#[cfg(test)]
mod tests;
