use super::*;

#[test]
fn later_stages_only_turn_up_in_a_search() {
    let offer = |label: &str, parent: Option<&str>| Offer {
        under: parent.map(|parent| Under {
            parent: parent.into(),
            stage: "Metavariant",
        }),
        note: "0 Karma".into(),
        ..Offer::new(label.into(), Pick::Choose("Version", Vec::new()))
    };
    let offers = [
        offer("Metahuman", None),
        offer("Ork", Some("Metahuman")),
        offer("Oni", Some("Ork")),
    ];
    let notes = |query: &str| -> Vec<String> {
        let shown = narrowed(&offers, query, None, false, None);
        shown.iter().map(row_note).collect()
    };
    assert_eq!(notes(""), ["0 Karma"]);
    assert_eq!(notes("on"), ["Ork"]);
    assert_eq!(path(&offers, "Oni"), ["Metahuman", "Ork", "Oni"]);
    assert_eq!(path(&offers, "None"), ["None"]);
}

#[test]
fn offers_narrow_by_name_group_and_price() {
    let offer = |label: &str, group: &str, affordable| Offer {
        group: Some(group.into()),
        affordable,
        ..Offer::new(label.into(), Pick::Choose("Version", Vec::new()))
    };
    let offers = [
        offer("Camouflage", "Illusion", None),
        offer("Fireball", "Combat", Some(true)),
        offer("Flamestrike", "Combat", Some(false)),
        offer("Fire Meat", "Health", None),
    ];
    let names = |query: &str, group, only_affordable| -> Vec<String> {
        let shown = narrowed(&offers, query, group, only_affordable, None);
        shown.into_iter().map(|o| o.label).collect()
    };
    assert_eq!(names("fla", None, false), ["Flamestrike", "Camouflage"]);
    assert_eq!(names("FIRE", None, false), ["Fireball", "Fire Meat"]);
    assert_eq!(
        names("", Some("Combat"), false),
        ["Fireball", "Flamestrike"]
    );
    assert_eq!(
        names("", None, true),
        ["Camouflage", "Fireball", "Fire Meat"]
    );
}

#[test]
fn groups_are_listed_once_in_name_order() {
    let offers = ["Tasers", "Bows", "Tasers"].map(|group| Offer {
        group: Some(group.into()),
        ..Offer::new(group.into(), Pick::Choose("Version", Vec::new()))
    });
    assert_eq!(groups(&offers), ["Bows", "Tasers"]);
}

#[test]
fn offers_narrow_by_availability() {
    let offers = [("Deck", 15), ("Link", 6), ("Paper", 0)].map(|(label, avail)| Offer {
        avail: Some((avail, 12)),
        ..Offer::new(label.into(), Pick::Choose("Version", Vec::new()))
    });
    let shown = |max| narrowed(&offers, "", None, false, max).len();
    assert_eq!(
        [None, Some(15), Some(5), Some(u32::MAX)].map(shown),
        [2, 3, 1, 3]
    );
}
