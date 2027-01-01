use persona_sr5_core::character::{GearPick, Side};
use persona_sr5_core::described::bonus_texts;
use persona_sr5_core::names::{capitalized, display_name, focus_text};
use persona_sr5_core::rules::{Category, Effect, Grade, Rules};
use persona_sr5_core::tr;

pub(crate) fn side_title(side: Side) -> String {
    capitalized(side.name())
}

pub(crate) fn grade_title(grade: Grade) -> String {
    capitalized(match grade {
        Grade::Standard => tr!("Standard"),
        Grade::Alphaware => tr!("Alphaware"),
        Grade::Used => tr!("Used"),
    })
}

pub(crate) fn effects_text(rules: &Rules, pick: &GearPick) -> String {
    let Some(gear) = pick.gear(rules) else {
        return String::new();
    };
    let granted = gear.effects.iter().filter_map(|e| match e {
        Effect::Grant { quality, .. } => Some(display_name(rules, Category::Qualities, quality)),
        _ => None,
    });
    let focus = focus_text(rules, pick);
    // The text tells those of a focus itself, not those of the power in it.
    let told = gear.is_focus() && pick.power.is_none();
    let bonuses = if told {
        Vec::new()
    } else {
        pick.bonuses(rules)
    };
    let bonuses = bonus_texts(rules, &bonuses);
    let alone = gear.conflicts.contains(&gear.id);
    let alone = alone.then(|| tr!("Only one works at a time").to_owned());
    let conflicts = gear.conflicts.iter().filter(|id| **id != gear.id);
    let conflicts = conflicts.map(|id| display_name(rules, Category::Gear, id));
    let conflicts = conflicts.collect::<Vec<_>>().join(", ");
    let conflicts =
        (!conflicts.is_empty()).then(|| tr!("Doesn't work with {conflicts}", conflicts));
    let mut texts: Vec<_> = focus
        .into_iter()
        .chain(granted)
        .chain(bonuses)
        .chain(alone)
        .chain(conflicts)
        .collect();
    // One condition may cover several skills.
    texts.dedup();
    texts.join(" · ")
}
