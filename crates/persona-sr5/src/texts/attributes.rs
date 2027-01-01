use super::drugs::dependency_name;
use persona_sr5_core::character::{BasePart, Character, Derived, DicePool};
use persona_sr5_core::names::{habit_name, test_name};
use persona_sr5_core::rules::{Attribute, Rules, Stat, Test};
use persona_sr5_core::tr;

/// Combat values most characters have none of.
pub(crate) fn combat_extras() -> [(&'static str, Stat); 3] {
    [
        (tr!("Hardened mystic armor"), Stat::HardenedMysticArmor),
        (tr!("Reach"), Stat::Reach),
        (tr!("Biofeedback filtering"), Stat::BiofeedbackFiltering),
    ]
}

/// The dice of the tests under their names, with their thresholds and limits: "Surprise (3)", "Wall Running [6]".
pub(crate) fn test_pools<'a>(
    rules: &'a Rules,
    character: &'a Character,
    tests: Vec<Test>,
) -> impl Iterator<Item = (String, DicePool<'a>)> {
    tests.into_iter().map(|test| {
        let threshold = character.test_threshold(rules, test);
        let threshold = threshold.map(|n| format!(" ({n})")).unwrap_or_default();
        let limit = character.test_limit(rules, test);
        let limit = limit.map(|n| format!(" [{n}]")).unwrap_or_default();
        let label = format!("{}{threshold}{limit}", test_name(test));
        (label, character.test_pool(rules, test))
    })
}

/// The tests of attributes alone the character makes in combat.
pub(crate) fn combat_tests<'a>(
    rules: &'a Rules,
    character: &'a Character,
) -> impl Iterator<Item = (String, DicePool<'a>)> {
    let mut tests = Character::COMBAT_TESTS.to_vec();
    tests.extend(character.drain_tests(rules));
    test_pools(rules, character, tests)
}

/// The tests of attributes alone the character makes outside of combat.
pub(crate) fn attribute_tests<'a>(
    rules: &'a Rules,
    character: &'a Character,
) -> Vec<(String, DicePool<'a>)> {
    let tests = test_pools(rules, character, character.attribute_tests(rules));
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
            let of = own.then(|| tr!(" to {habit}", habit = habit_name(rules, habit.of)));
            let of = of.unwrap_or_default();
            let label = tr!("Addiction{of}, {kind}", of, kind = dependency_name(kind));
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
            (
                tr!(
                    "Withdrawal: {name}, {kind}{threshold}",
                    name,
                    kind,
                    threshold
                ),
                pool,
            )
        }));
    }
    tests
}

pub(crate) fn armor_text(d: &Derived) -> String {
    match d.hardened_armor {
        0 => d.armor.to_string(),
        hardened => tr!("{armor} ({hardened} hardened)", armor = d.armor, hardened),
    }
}

/// "-1 per 3 boxes, 2 ignored, 4 more on either monitor or split"
pub(crate) fn wound_text(d: &Derived) -> String {
    if d.no_wound_modifiers {
        return tr!("none").into();
    }
    let mut text = tr!("-1 per {interval} boxes", interval = d.wound_interval);
    let (ignored, shared) = (d.wound_boxes_ignored, d.wound_boxes_shared);
    if ignored > 0 {
        text += &tr!(", {ignored} ignored", ignored);
    }
    if shared > 0 {
        text += &if ignored > 0 {
            tr!(", {shared} more on either monitor or split", shared)
        } else {
            tr!(", {shared} ignored on either monitor or split", shared)
        };
    }
    text
}

/// A box of a condition monitor, by what filling it does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum WoundBox {
    /// Never counts for wound modifiers.
    Ignored,
    Counted,
    /// The wound modifier becomes this.
    Step(u8),
}

pub(crate) fn wound_boxes(count: u8, d: &Derived) -> Vec<WoundBox> {
    let ignored = d.wound_boxes_ignored;
    let interval = d.wound_interval.max(1);
    let filling = |n: u8| match n {
        _ if d.no_wound_modifiers => WoundBox::Counted,
        _ if n <= ignored => WoundBox::Ignored,
        _ if (n - ignored).is_multiple_of(interval) => WoundBox::Step((n - ignored) / interval),
        _ => WoundBox::Counted,
    };
    (1..=count).map(filling).collect()
}

#[cfg(test)]
mod tests;
