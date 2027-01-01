use super::*;

/// The shipped rules and a point-buy human, for the edits' tests.
pub(crate) fn rules_and_human() -> (Rules, Character) {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    let rules = Rules::load(data.as_ref()).unwrap();
    let c = Character::from_toml(
        "name = \"A\"\nmetatype = \"metatype/human\"\ncreation.method = \"point-buy\"",
    )
    .unwrap();
    (rules, c)
}
