use super::*;

#[test]
fn hard_targets_changes_what_is_offered() {
    let (rules, mut c) = rules_and_human();
    c.gear_karma = 100;
    c.rules.allow_book("book/rf", true);
    let mut home = LifestylePick::new("lifestyle/middle".into());
    // All four points are spent.
    let picks = ["entertainment/gym", "entertainment/zen-den"];
    home.entertainments = picks.map(|id| EntertainmentPick::new(id.into())).into();
    c.lifestyles = vec![home];
    let offer = |c: &Character, name: &str| {
        let mut offers = extra_offers(&rules, c, 0, &c.lifestyles[0]).into_iter();
        let offer = offers.find(|o| o.label == name);
        offer.map(|o| (o.note, o.affordable))
    };
    let pool = |c: &Character| offer(c, "Swimming Pool").unwrap();
    assert_eq!(pool(&c), ("1 point".into(), Some(false)));
    assert!(offer(&c, "Grid Subscription").is_some());

    c.rules.allow_book("book/ht", true);
    assert_eq!(pool(&c), ("no points · 100¥".into(), Some(true)));
    // Below High it still takes points.
    let armory = offer(&c, "Armory").unwrap();
    assert_eq!(armory, ("2 points · 1,000¥".into(), Some(false)));
    assert!(offer(&c, "Grid Subscription").is_none());
    assert!(offer(&c, "Grid Subscription: Local Grid").is_some());

    // Its additions build on Run Faster.
    c.rules.allow_book("book/rf", false);
    assert!(offer(&c, "Lax Security").is_none());
    assert!(offer(&c, "Cramped").is_some());
}
