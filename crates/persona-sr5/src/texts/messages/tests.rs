use super::*;
use crate::rules_and_human;

#[test]
fn messages_show_names_for_ids() {
    let (rules, _) = rules_and_human();
    for (message, shown) in [
        (
            "magic type `magic-type/mystic-adept`: not available at priority E",
            "magic type Mystic Adept: not available at priority E",
        ),
        ("unknown metatype `dragon`", "unknown metatype \"dragon\""),
        ("knowledge `Law`: above 6", "knowledge \"Law\": above 6"),
        ("book `book/sg`: x", "book Street Grimoire: x"),
        (
            "gear `vision/contacts`: `vision/smartlink` is not at its rating",
            "gear Contacts: Smartlink is not at its rating",
        ),
        (
            "power `adept-power/improved-ability`: level 3, at most 2 for `skill/pistols` rated 4",
            "power Improved Ability (Skill): level 3, at most 2 for Pistols rated 4",
        ),
        (
            "the drake type has `drake-power/dual-natured` already",
            "the drake type has Dual Natured already",
        ),
        ("a lone ` stays", "a lone ` stays"),
    ] {
        assert_eq!(with_names(&rules, message), shown);
    }
}

#[test]
fn a_budget_says_what_is_left_or_over() {
    let shown = |left| left_of(left, "25".into(), |n| n.to_string());
    assert_eq!(shown(5), ("5".into(), "left of 25".into()));
    assert_eq!(shown(-3), ("3".into(), "over 25".into()));
}
