use super::*;
use crate::rules_and_human;
use persona_sr5_core::language::Language;

#[test]
fn a_keyword_is_named_by_its_category() {
    let (rules, _) = rules_and_human();
    let keywords = |id: &str| {
        let spell = rules.spells.iter().find(|s| s.id == id).unwrap();
        keyword_text(&rules, &spell.keywords, |rule| rule.applies_to(spell)).unwrap()
    };
    let mut area = rules.spells.iter();
    let area = |category| {
        let of = |s: &&Spell| s.category == category && s.keywords.iter().any(|k| k == "area");
        area.find(of).unwrap().id.as_str()
    };
    let [combat, detection] = [SpellCategory::Combat, SpellCategory::Detection].map(area);
    assert!(keywords(combat).contains("Area"));
    assert!(!keywords(combat).contains("(A)"));
    Language::German.during(|| {
        assert!(keywords(combat).contains("Fläche"));
        assert!(keywords(detection).contains("Ungerichtet"));
    });
}
