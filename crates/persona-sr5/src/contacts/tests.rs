use super::*;

#[test]
fn contacts_go_by_name() {
    let (_, mut c) = rules_and_human();
    c.contacts = ["Zoë", "Änne", "", "bob"]
        .map(|name| Contact {
            name: name.into(),
            ..Contact::default()
        })
        .into();
    assert_eq!(contact_order(&c), [2, 1, 3, 0]);
}

#[test]
fn a_contact_is_read_within_the_scale() {
    let read = |connection: &str, loyalty: &str| {
        let picked = Contact {
            family: true,
            ..Contact::default()
        };
        let texts = ["Fixer", connection, loyalty].map(str::to_owned);
        read_contact(&texts, (12, 6), &picked)
    };
    assert_eq!(
        read("12", "6").map(|c| (c.connection, c.loyalty, c.family)),
        Ok((12, 6, true))
    );
    for (connection, loyalty) in [("0", "1"), ("13", "1"), ("1", "7"), ("", "1"), ("x", "1")] {
        assert!(read(connection, loyalty).is_err(), "{connection} {loyalty}");
    }
}

#[test]
fn an_organization_needs_a_name_and_a_price() {
    let read = |name: &str, karma: &str| read_organization(name, karma).ok();
    assert_eq!(read("Draco Foundation", "0"), Some(0));
    assert_eq!(read("Draco Foundation", "25"), Some(25));
    for (name, karma) in [
        ("", "5"),
        ("Draco Foundation", ""),
        ("Draco Foundation", "-1"),
    ] {
        assert_eq!(read(name, karma), None, "{name} {karma}");
    }
}

#[test]
fn a_bad_reputation_is_paid_in_karma_or_chips() {
    let (rules, mut c) = rules_and_human();
    c.career = Some(Career::new(c.clone()));
    let ways = |c: &Character, chips| {
        let fixer = Contact {
            loyalty: 2,
            chips,
            ..Contact::default()
        };
        let ways = ways_to_improve(&rules, c, &fixer).into_iter();
        ways.map(|(label, _, price)| (label, price.chips, price.karma))
            .collect::<Vec<_>>()
    };
    assert_eq!(ways(&c, 2), []);
    assert_eq!(ways(&c, 3), [("Improve", 3, 0)]);

    let infamous = LogEntry {
        notoriety: i32::from(c.street_cred().total()) + 5,
        ..LogEntry::default()
    };
    add_reward(&mut c, infamous);
    assert_eq!(ways(&c, 2), []);
    assert_eq!(ways(&c, 6), [("Pay Karma", 3, 2)]);
    assert_eq!(ways(&c, 7), [("Pay Karma", 3, 2), ("Pay chips", 7, 0)]);

    c.career = None;
    assert_eq!(ways(&c, 7), []);
}

#[test]
fn the_price_of_loyalty_names_karma_only_when_it_costs_some() {
    let price = |karma| LoyaltyPrice {
        chips: 3,
        karma,
        weeks: 3,
    };
    let free = "Loyalty 2 → 3: 3 chips, 3 weeks with the contact";
    assert_eq!(improvement(2, price(0)), free);
    assert_eq!(improvement(2, price(2)), format!("{free}, 2 Karma"));
}
