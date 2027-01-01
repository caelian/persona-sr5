use super::*;

#[test]
fn a_reward_is_read_as_whole_amounts() {
    let (rules, c) = rules_and_human();
    let nuyen = Payment::default();
    let read = |karma: &str, amount: &str, note: &str| {
        let texts = [karma, amount, "", "", "", note].map(str::to_owned);
        let read = read_reward(&rules, &c, &nuyen, &texts);
        read.map(|(reward, text)| ((reward.karma, reward.nuyen), text))
    };
    let both = Ok(((5, 3000), "+5 Karma, +3,000¥".into()));
    assert_eq!(read("5", "3000", "Run"), both);
    assert_eq!(read("-2", "", ""), Ok(((-2, 0), "-2 Karma".into())));
    // Nothing typed yet is nothing wrong.
    assert_eq!(read("", "", ""), Ok(((0, 0), String::new())));
    for (karma, nuyen, note) in [
        ("", "", "Run"),
        ("0", "", ""),
        ("-", "", ""),
        ("5.5", "", ""),
        ("5", "3,000", ""),
        ("", "4000000000", ""),
    ] {
        assert!(read(karma, nuyen, note).is_err(), "{karma} {nuyen}");
    }
    let fame = ["", "", "1", "-1", "2", "On the news"].map(str::to_owned);
    let (reward, text) = read_reward(&rules, &c, &nuyen, &fame).unwrap();
    assert_eq!(text, "+1 Street Cred, -1 Notoriety, +2 Public Awareness");
    assert_eq!(reward.note, "On the news");
    let euro = Payment {
        currency: Some(Picked::listed("currency/euro")),
        ..Payment::default()
    };
    let texts = ["1", "500", "", "", "", ""].map(str::to_owned);
    let (reward, text) = read_reward(&rules, &c, &euro, &texts).unwrap();
    assert_eq!((reward.nuyen, &*text), (0, "+1 Karma, +500 Euro"));
}

#[test]
fn an_essence_loss_is_read_with_what_it_takes() {
    let (rules, mut c) = rules_and_human();
    c.career = Some(Career::new(c.clone()));
    let read = |essence: &str| {
        let texts = [essence, "Vampire"].map(str::to_owned);
        read_essence_loss(&rules, &c, &texts).map(|(_, text)| text)
    };
    for text in ["0.5", "0,5"] {
        assert_eq!(read(text).as_deref(), Ok("Essence -0.5"));
    }
    assert!(read("6").is_ok());
    for text in ["", "0", "-1", "6.1", "x"] {
        assert!(read(text).is_err(), "{text}");
    }
}

#[test]
fn a_roll_is_what_the_dice_can_add_up_to() {
    let read = |text| read_roll(text, &(3..=18));
    assert_eq!(
        [read("3"), read("18"), read("0")],
        [Some(3), Some(18), Some(0)]
    );
    assert_eq!([read("2"), read("19"), read("x"), read("")], [None; 4]);
}

#[test]
fn what_went_in_play_is_asked_where_it_matters() {
    let (rules, mut c) = rules_and_human();
    let ways = |c: &Character, goes, set: &dyn Fn(&Rules, &mut Character)| {
        let ways = ways_in_play(&rules, c, goes, set).into_iter();
        ways.map(|(how, karma, _)| (how, karma)).collect::<Vec<_>>()
    };
    let none = |_: &Rules, c: &mut Character| c.qualities.clear();
    let gremlins = |rating| {
        vec![QualityPick {
            id: "quality/gremlins".into(),
            rating: Some(rating),
            ..Default::default()
        }]
    };
    c.qualities = gremlins(1);
    assert_eq!(ways(&c, true, &none), []);
    c.career = Some(Career::new(c.clone()));
    let both = [(InPlay::Edited, -8), (InPlay::Given, 0)];
    assert_eq!(ways(&c, true, &none), both);
    let worse = |_: &Rules, c: &mut Character| c.qualities = gremlins(2);
    assert_eq!(ways(&c, false, &worse), [(InPlay::Edited, 0)]);
    c.change_in_play(&rules, InPlay::Edited, |c| worse(&rules, c));
    let better = |_: &Rules, c: &mut Character| c.qualities = gremlins(1);
    let both = [(InPlay::Edited, 0), (InPlay::Bought, -8)];
    assert_eq!(ways(&c, false, &better), both);
    let warrior =
        |r: &Rules, c: &mut Character| set_way(r, c, Some(&QualityId::new("quality/warriors-way")));
    let both = [(InPlay::Edited, -20), (InPlay::Given, 0)];
    assert_eq!(ways(&c, true, &warrior), both);
    // Nothing to ask about what creation gave.
    c.contacts = vec![Contact {
        name: "Fixer".into(),
        connection: 1,
        loyalty: 1,
        role: None,
        ..Contact::default()
    }];
    let lost = |_: &Rules, c: &mut Character| c.contacts.clear();
    assert_eq!(ways(&c, true, &lost), [(InPlay::Edited, 0)]);
    // Only a group that is really left keeps what broken strictures took.
    c.magic = Some(toml::from_str("type = 'magic-type/magician'").unwrap());
    c.attributes.insert(Attribute::Magic, 3);
    let group = "name = 'Lodge'\nstrictures = { deed = true }\npenalties = ['magic-loss']";
    let group = toml::from_str(group).unwrap();
    c.change_in_play(&rules, InPlay::Bought, |c| join_group(c, group));
    let leave = |_: &Rules, c: &mut Character| leave_group(c, 0);
    let ways = ways_in_play(&rules, &c, true, &leave).into_iter();
    let lost = ways.map(|(how, _, after)| (how, new_loss(&c, &after).is_some()));
    let expected = [
        (InPlay::Edited, false),
        (InPlay::Bought, true),
        (InPlay::Given, true),
    ];
    assert_eq!(lost.collect::<Vec<_>>(), expected);
}

#[test]
fn the_career_has_its_tab_in_play() {
    let (rules, mut c) = rules_and_human();
    assert!(!shown_tabs(&rules, &c).contains(&Tab::Career));
    c.career = Some(Career::new(c.clone()));
    assert_eq!(shown_tabs(&rules, &c)[1], Tab::Career);
}
