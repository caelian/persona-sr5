use super::*;

#[test]
fn a_lost_level_loses_its_choice() {
    let (rules, _) = rules_and_human();
    let pick = QualityPick {
        id: "quality/illusionist".into(),
        rating: Some(2),
        choices: vec!["mana".into(), "physical".into()],
        ..Default::default()
    };
    assert_eq!(at_rating(&rules, &pick, 1).choices, ["mana"]);
    assert_eq!(at_rating(&rules, &pick, 3).choices, pick.choices);
}

#[test]
fn remove_cleans_up() {
    let (rules, mut c) = rules_and_human();
    set_magic_type(&rules, &mut c, Some(ADEPT.into()));
    set_mentor(&rules, &mut c, &MENTOR_SPIRIT, Some("mentor/shark".into()));
    c.magic.as_mut().unwrap().powers = vec![PowerPick {
        id: "adept-power/killing-hands".into(),
        mentor: true,
        ..Default::default()
    }];
    remove(&rules, &mut c, 0);
    assert!(c.qualities.is_empty());
    assert!(c.magic.unwrap().powers.is_empty());
}
