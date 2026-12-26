use super::drugs::dependency_name;
use super::*;

/// Column widths beside the steppers; the name takes the rest.
const AUGMENTED: f32 = 64.0;
const KARMA: f32 = 36.0;

/// The attributes by kind, beside the values they lead to.
pub(super) fn attributes(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    if rules.metatype(&character.metatype).is_none() {
        return div().child("Unknown metatype");
    }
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
    for (title, attributes) in [
        ("Physical", &NATURAL[..4]),
        ("Mental", &NATURAL[4..8]),
        // No row for Magic or Resonance while the type is unavailable.
        (
            "Special",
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

fn attribute_row(
    rules: &Rules,
    character: &Character,
    attribute: Attribute,
    min: u8,
    cx: &mut Context<Persona>,
) -> Div {
    let bought = character.attributes.get(&attribute).copied().unwrap_or(min);
    let rating = bought - character.rating_loss(rules, attribute).min(bought);
    let special = matches!(attribute, Attribute::Magic | Attribute::Resonance);
    let loss = Some(character.essence_loss(rules)).filter(|n| special && *n > 0);
    let ratings = attribute_range(rules, character, attribute, min);
    let (lowest, max) = (*ratings.start(), *ratings.end());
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
    let test = |label: &str, t| pool(label, &character.test_pool(rules, t));
    let text = |label: &str, value: String| (label.to_owned(), value.into_any_element());
    let mut combat = vec![
        explained(
            "Initiative",
            initiative_text(&d.initiative),
            character.initiative(rules),
        ),
        text("Astral initiative", initiative_text(&d.astral_initiative)),
        value(
            "Physical monitor",
            character.monitor(rules, Attribute::Body),
        ),
        value(
            "Stun monitor",
            character.monitor(rules, Attribute::Willpower),
        ),
        value("Overflow", character.overflow(rules)),
        text("Wound modifier", wound_text(&d)),
        test("Damage Resistance", Test::DamageResistance),
        test("Toxin Resistance", Test::ToxinResistance),
        test("Surprise (3)", Test::Surprise),
    ];
    let drain = drain_tests(rules, character);
    combat.extend(drain.map(|(label, t)| test(label, t)));
    let mut limits = vec![
        value("Physical limit", character.limit(rules, Limit::Physical)),
        value("Mental limit", character.limit(rules, Limit::Mental)),
        value("Social limit", character.limit(rules, Limit::Social)),
    ];
    if d.unlisted_limits != 0 {
        let by = format!("{:+}", d.unlisted_limits);
        limits.push(explained(
            "Unlisted limits",
            by,
            character.other_limits(rules),
        ));
    }
    let tests = attribute_tests(rules, character).into_iter();
    let mut tests: Vec<_> = tests.map(|(label, dice)| pool(&label, &dice)).collect();
    tests.push(text("Lift / carry", format!("{} / {} kg", d.lift, d.carry)));
    tests.push(text("Walk / run", format!("{} / {} m", d.walk, d.run)));
    tests.push(text("Sprint, per hit", format!("+{} m", d.sprint_per_hit)));
    tests.push(text("Essence", character.essence(rules).to_string()));
    // What most characters have none of is listed only when there is some.
    if d.armor > 0 {
        combat.push(explained("Armor", armor_text(&d), character.armor(rules)));
    }
    let some = |(label, stat)| {
        let of = character.stat_value(rules, stat);
        (of.total() > 0).then(|| value(label, of))
    };
    combat.extend(COMBAT_EXTRAS.into_iter().filter_map(some));
    tests.extend(some(("Notoriety", Stat::Notoriety)));
    let situational = character.situational_dice(rules);
    if !situational.is_empty() {
        let label = "Situational dice";
        let of = Breakdown::situations(rules, label.into(), &situational);
        tests.push((label.into(), button(of, label)));
    }
    let limbs = character.working_limbs(rules).map(|(pick, _)| {
        let values = LIMB_ATTRIBUTES.map(|attribute| {
            let value = pick.limb_attribute(rules, attribute).unwrap_or(0);
            format!("{attribute:?} {value}")
        });
        text(&gear_label(rules, pick), values.join(" · "))
    });
    let limbs: Vec<_> = limbs.collect();
    let limbs = (!limbs.is_empty()).then_some(("Cyberlimbs", limbs));
    let sections = [
        ("Combat", combat),
        ("Limits", limits),
        ("Tests and movement", tests),
    ];
    // First, to stand beside the body's attributes.
    let sections = limbs.into_iter().chain(sections);
    div()
        .v_flex()
        .gap_5()
        .text_sm()
        .children(sections.map(|(title, lines)| titled_lines(title, lines, cx)))
}

/// Combat values most characters have none of.
pub(super) const COMBAT_EXTRAS: [(&str, Stat); 3] = [
    ("Hardened mystic armor", Stat::HardenedMysticArmor),
    ("Reach", Stat::Reach),
    ("Biofeedback filtering", Stat::BiofeedbackFiltering),
];

/// The tests of attributes alone the character makes outside of combat, with their thresholds.
pub(super) fn attribute_tests<'a>(
    rules: &'a Rules,
    character: &'a Character,
) -> Vec<(String, DicePool<'a>)> {
    let mut tests = vec![
        ("Composure".to_owned(), Test::Composure),
        ("Judge Intentions".to_owned(), Test::JudgeIntentions),
        ("Memory".to_owned(), Test::Memory),
    ];
    let ids = character.quality_ids(rules);
    let has = |id: &str| ids.contains(id);
    if has("quality/unsteady-hands") {
        tests.push(("Unsteady Hands (4)".to_owned(), Test::UnsteadyHands));
    }
    if has("quality/sensitive-system") && character.magic_attribute(rules).is_some() {
        tests.push(("Sensitive System (4)".to_owned(), Test::SensitiveSystem));
    }
    if has("quality/symbiosis") {
        tests.push(("Attunement (3)".to_owned(), Test::Attunement));
    }
    if let Some(t) = character.mentor_test(rules) {
        let threshold = t.threshold.map(|n| format!(" ({n})"));
        let label = format!("Mentor{}", threshold.unwrap_or_default());
        tests.push((label, Test::Mentor));
    }
    let tests = tests.into_iter();
    let tests = tests.map(|(label, test)| (label, character.test_pool(rules, test)));
    tests.chain(addiction_tests(rules, character)).collect()
}

/// The Addiction Tests for what the character has that is addictive and the Withdrawal Tests of
/// an addict.
fn addiction_tests<'a>(rules: &'a Rules, character: &'a Character) -> Vec<(String, DicePool<'a>)> {
    let habits = character.habits(rules);
    let mut tests: Vec<(String, DicePool)> = Vec::new();
    for habit in &habits {
        for (kind, pool) in character.addiction_pools(rules, habit) {
            // Whatever it is of, the dice are the same but for a technomancer's hot sim.
            let own = pool
                .base
                .iter()
                .any(|(part, _)| *part == BasePart::Attribute(Attribute::Resonance));
            let of = own.then(|| format!(" to {}", habit_name(rules, habit.of)));
            let of = of.unwrap_or_default();
            let label = format!("Addiction{of}, {}", dependency_name(kind));
            if tests.iter().all(|(other, _)| *other != label) {
                tests.push((label, pool));
            }
        }
    }
    for habit in habits.iter().filter(|habit| habit.pick.is_some()) {
        let name = habit_name(rules, habit.of);
        let threshold = habit.threshold.map(|n| format!(" ({n})"));
        let threshold = threshold.unwrap_or_default();
        let pools = character.withdrawal_pools(rules, habit).into_iter();
        tests.extend(pools.map(|(kind, pool)| {
            let kind = dependency_name(kind);
            (format!("Withdrawal: {name}, {kind}{threshold}"), pool)
        }));
    }
    tests
}

/// "10 + 1D6"
pub(super) fn initiative_text(initiative: &Initiative) -> String {
    format!("{} + {}D6", initiative.base, initiative.dice)
}

pub(super) fn armor_text(d: &Derived) -> String {
    match d.hardened_armor {
        0 => d.armor.to_string(),
        hardened => format!("{} ({hardened} hardened)", d.armor),
    }
}

/// "-1 per 3 boxes, 2 ignored, 4 more on either monitor or split"
pub(super) fn wound_text(d: &Derived) -> String {
    if d.no_wound_modifiers {
        return "none".into();
    }
    let mut text = format!("-1 per {} boxes", d.wound_interval);
    let (ignored, shared) = (d.wound_boxes_ignored, d.wound_boxes_shared);
    if ignored > 0 {
        text += &format!(", {ignored} ignored");
    }
    if shared > 0 {
        let word = if ignored > 0 { "more" } else { "ignored" };
        text += &format!(", {shared} {word} on either monitor or split");
    }
    text
}

/// The tests to resist Drain or Fading the character makes.
pub(super) fn drain_tests(
    rules: &Rules,
    character: &Character,
) -> impl Iterator<Item = (&'static str, Test)> + use<> {
    // An adept's tradition gives no spellcasting Drain.
    let casts = character.follows_tradition(rules) && character.tradition(rules).is_some();
    let magic = character.magic.as_ref();
    let adept = magic.is_some_and(|m| matches!(m.kind.as_str(), ADEPT | MYSTIC_ADEPT));
    let fades = character.living_persona(rules).is_some();
    let drain = casts.then_some(("Drain", Test::Drain));
    drain
        .into_iter()
        .chain(adept.then_some(("Adept Drain", Test::AdeptDrain)))
        .chain(fades.then_some(("Fading", Test::Fading)))
}
