use super::*;

#[test]
fn a_street_lifestyle_drops_the_options_and_says_so() {
    let (rules, mut c) = rules_and_human();
    c.lifestyles = ["lifestyle/low", "lifestyle/middle", "lifestyle/high"]
        .map(|id| LifestylePick::new(id.into()))
        .into();
    c.lifestyles[1].options = vec!["lifestyle-option/cramped".into()];
    let before = c.clone();
    set_lifestyle(&rules, &mut c, 1, "lifestyle/squatter".into());
    assert!(losses(&rules, &before, &c).is_empty());
    set_lifestyle(&rules, &mut c, 1, "lifestyle/street".into());
    assert_eq!(losses(&rules, &before, &c), ["Cramped"]);
    // Taking one off by hand loses nothing else.
    let mut without = before.clone();
    without.lifestyles[1].options.clear();
    assert!(losses(&rules, &before, &without).is_empty());

    set_primary_lifestyle(&mut c, 2);
    let ids: Vec<_> = c.lifestyles.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["lifestyle/high", "lifestyle/low", "lifestyle/street"]);
}

#[test]
fn another_lifestyle_drops_what_it_cannot_have() {
    let (rules, mut c) = rules_and_human();
    c.rules.allow_book("book/rf", true);
    let mut home = LifestylePick::new("lifestyle/traveler".into());
    home.options = vec![
        "lifestyle-option/thrifty".into(),
        "lifestyle-option/hotel-california".into(),
    ];
    set_raised(&mut home, LifestyleCategory::Security, 2);
    let picks = ["entertainment/gym", "entertainment/railway-pass"];
    home.entertainments = picks.map(|id| EntertainmentPick::new(id.into())).into();
    home.entertainments[0].options = vec!["lifestyle-option/one-good-thing".into()];
    c.lifestyles = vec![home];
    let before = c.clone();
    set_lifestyle(&rules, &mut c, 0, "lifestyle/bolt-hole".into());
    let lost = ["Thrifty", "One Good Thing About This Place", "Railway Pass"];
    assert_eq!(losses(&rules, &before, &c), lost);
    assert_eq!(c.lifestyles[0].raised[&LifestyleCategory::Security], 2);
    c.lifestyles[0].months = 0;
    // At most level 3 there, and it has to be paid.
    set_lifestyle(&rules, &mut c, 0, "lifestyle/low".into());
    assert_eq!(c.lifestyles[0].raised[&LifestyleCategory::Security], 1);
    assert_eq!(c.lifestyles[0].months, 1);
    let mut low = before.clone();
    low.lifestyles[0].id = "lifestyle/low".into();
    let mut trimmed = low.clone();
    trimmed.lifestyles[0].id = "lifestyle/middle".into();
    trimmed.lifestyles[0].raised.clear();
    assert_eq!(losses(&rules, &low, &trimmed), ["2 levels of Security"]);
}
