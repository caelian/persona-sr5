use super::*;

#[test]
fn a_rate_is_a_number_with_decimals() {
    let read = |text| parse_decimal(text).map(Rate::from).map(f64::from);
    assert_eq!([read("2.5"), read("0,9")], [Some(2.5), Some(0.9)]);
    for wrong in ["", ".", "-1", "1e5", "inf", "NaN", "1.000,5"] {
        assert_eq!(read(wrong), None, "{wrong}");
    }
}

#[test]
fn only_currencies_without_a_printed_rate_ask_for_one() {
    let (rules, mut c) = rules_and_human();
    let of = |id: &str| Choice::Of(Picked::listed(id));
    let proteus = of("currency/proteus-scrip");
    assert!(!needs_rate(&rules, &Choice::Nuyen));
    assert!(!needs_rate(&rules, &of("currency/euro")));
    assert!(needs_rate(&rules, &proteus) && needs_rate(&rules, &Choice::New));
    assert_eq!(own_rate(&rules, &c, &proteus), "");
    set_rate(
        &rules,
        &mut c,
        Picked::listed("currency/proteus-scrip"),
        2.5.into(),
    )
    .unwrap();
    assert_eq!(own_rate(&rules, &c, &proteus), "2.5");
}

#[test]
fn a_purchase_and_its_rate_are_one_change() {
    let (rules, mut c) = rules_and_human();
    c.career = Some(Career::new(c.clone()));
    let chips = Picked::custom("Barter chips");
    let payment = Payment {
        currency: Some(chips.clone()),
        rate: Some(2.0.into()),
        fee: 10,
    };
    let start = nuyen_left(&rules, &c);
    let knife = rules.gear.iter().find(|g| g.id == "weapon/knife");
    let knife = persona_sr5_core::edit::gear::new_pick(knife.unwrap());
    let buy = |c: &mut Character| {
        c.change_in_play(&rules, InPlay::Paid(100), |c| c.gear.push(knife));
        Ok(())
    };
    payment.pay(&rules, &mut c, buy).unwrap();
    assert_eq!(nuyen_left(&rules, &c), start);
    assert_eq!(currencies_held(&c).collect::<Vec<_>>(), [(&chips, -220)]);
    assert_eq!(known_rate(&rules, &c, &chips), Ok(2.0.into()));
    // Taken back, it says what returns.
    let gone = |_: &Rules, c: &mut Character| c.gear.clear();
    let back = Deal::of(&rules, &c, &gone).unwrap().back;
    assert_eq!(back.as_deref(), Some("+220 Barter chips"));
}
