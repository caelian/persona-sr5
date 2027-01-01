use super::*;

/// The shipped rules and a point-buy human, for the tabs' tests.
pub(crate) fn rules_and_human() -> (Rules, Character) {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    let rules = Rules::load(data.as_ref()).unwrap();
    let c = Character::from_toml(
        "name = \"A\"\nmetatype = \"metatype/human\"\ncreation.method = \"point-buy\"",
    )
    .unwrap();
    (rules, c)
}

/// The same with this gear, as "gear = [...]".
pub(crate) fn with_gear(gear: &str) -> (Rules, Character) {
    let (rules, mut character) = rules_and_human();
    #[derive(serde::Deserialize)]
    struct Bag {
        gear: Vec<GearPick>,
    }
    character.gear = toml::from_str::<Bag>(gear).unwrap().gear;
    (rules, character)
}

#[test]
fn tabs_go_round() {
    let shown = [Tab::Overview, Tab::Creation, Tab::Contacts];
    assert_eq!(tab_beside(&shown, Tab::Overview, 1), Tab::Creation);
    assert_eq!(tab_beside(&shown, Tab::Contacts, 1), Tab::Overview);
    assert_eq!(tab_beside(&shown, Tab::Overview, -1), Tab::Contacts);
}
