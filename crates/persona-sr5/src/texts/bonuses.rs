use persona_sr5_core::character::{Bonus, BonusKind};
use persona_sr5_core::names::{bonus_condition, bonus_source, by_text};
use persona_sr5_core::rules::Rules;
use persona_sr5_core::tr;
use std::collections::BTreeMap;

/// What applies under one condition, or always: sources and what each adds.
#[derive(Debug, PartialEq)]
pub(crate) struct BonusGroup {
    pub(crate) condition: Option<String>,
    pub(crate) bonuses: Vec<(String, String)>,
}

pub(crate) fn below_zero_text(sum: i32) -> String {
    tr!("Adds up to {sum}: more dice make up for that first", sum)
}

/// By condition, what always applies first.
pub(crate) fn bonus_groups(rules: &Rules, bonuses: &[Bonus]) -> Vec<BonusGroup> {
    let mut groups: BTreeMap<Option<String>, Vec<(String, String)>> = BTreeMap::new();
    for bonus in bonuses {
        let condition = bonus_condition(rules, bonus);
        let text = (bonus_source(rules, bonus), by_text(bonus.kind, bonus.by));
        groups.entry(condition).or_default().push(text);
    }
    let groups = groups.into_iter().map(|(condition, mut bonuses)| {
        bonuses.sort();
        BonusGroup { condition, bonuses }
    });
    groups.collect()
}

/// "Semi-Automatics +2 dice", "+1 limit (Skillwires 3)": what a pool's total and the
/// values beside it leave out, see `Bonus::is_counted`.
pub(crate) fn left_out(rules: &Rules, bonuses: &[Bonus], counted: &[BonusKind]) -> Vec<String> {
    let bonuses = bonuses.iter().filter(|b| !b.is_counted(counted));
    let bonuses: Vec<_> = bonuses.cloned().collect();
    let texts = bonus_groups(rules, &bonuses).into_iter().flat_map(|group| {
        let by = group.bonuses.iter();
        match group.condition {
            Some(condition) => {
                let by: Vec<_> = by.map(|(_, by)| by.as_str()).collect();
                vec![format!("{condition} {}", by.join(", "))]
            }
            None => by.map(|(from, by)| format!("{by} ({from})")).collect(),
        }
    });
    texts.collect()
}
