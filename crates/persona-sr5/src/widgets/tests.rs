use super::*;

#[test]
fn amounts_follow_the_language() {
    assert_eq!(Language::German.during(|| nuyen(1450000)), "1.450.000¥");
}

#[test]
fn amounts_are_whole_and_never_guessed() {
    for (text, shown) in [
        ("100000", Some("100,000¥")),
        ("1500,50", None),
        ("1500.00", None),
        ("1,500", None),
        ("1.500", None),
        ("-5", None),
        ("+5", None),
        ("", None),
    ] {
        assert_eq!(parse_nuyen(text).map(nuyen).as_deref(), shown, "{text}");
    }
}
