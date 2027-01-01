use super::*;
use crate::rules::shipped_rules;

/// The shipped rules and a point-buy human, for the edits' tests.
pub(crate) fn rules_and_human() -> (Rules, Character) {
    let rules = shipped_rules();
    let c = Character::from_toml(
        "name = \"A\"\nmetatype = \"metatype/human\"\ncreation.method = \"point-buy\"",
    )
    .unwrap();
    (rules, c)
}
