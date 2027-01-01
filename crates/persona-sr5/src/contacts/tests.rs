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
