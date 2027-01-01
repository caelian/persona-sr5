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

#[test]
fn an_edit_that_fails_halfway_changes_nothing() {
    let (rules, before) = rules_and_human();
    let rename = |c: &mut Character| c.name = "B".into();
    let failed = edited(&rules, &before, |_, c| {
        rename(c);
        Err("no".into())
    });
    assert_eq!(failed, Err("no".into()));
    assert_eq!(before.name, "A");

    let made = edited(&rules, &before, |_, c| {
        rename(c);
        Ok(())
    });
    assert_eq!(made.unwrap().name, "B");
}
