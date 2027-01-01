use super::*;

#[test]
fn way_and_mentor_edits() {
    let (rules, mut c) = rules_and_human();
    let mentor = |c: &Character| {
        let mut picks = c.qualities.iter().map(|q| (q.id.clone(), q.mentor.clone()));
        (picks.next(), picks.next())
    };
    let pick = |id: &str, mentor: Option<&str>| Some((id.into(), mentor.map(Into::into)));
    let powers = |c: &Character| c.magic.as_ref().unwrap().powers.clone();
    let power = |way, mentor| PowerPick {
        id: "adept-power/killing-hands".into(),
        way,
        mentor,
        ..Default::default()
    };
    c.magic = Some(Magic {
        kind: ADEPT.into(),
        powers: vec![power(true, false), power(false, true)],
        ..Default::default()
    });
    // Without a mentor of its own a Way leaves the Mentor Spirit quality alone.
    set_mentor(&rules, &mut c, &MENTOR_SPIRIT, Some("mentor/shark".into()));
    set_way(
        &rules,
        &mut c,
        Some(&QualityId::new("quality/warriors-way")),
    );
    let kept = (
        pick(&MENTOR_SPIRIT, Some("mentor/shark")),
        pick("quality/warriors-way", None),
    );
    assert_eq!(mentor(&c), kept);
    assert_eq!(powers(&c), [power(false, false), power(false, true)]);
    // One with a mentor replaces it, and the free powers go.
    set_way(&rules, &mut c, Some(&QualityId::new("quality/beasts-way")));
    assert_eq!(mentor(&c), (pick("quality/beasts-way", None), None));
    assert_eq!(powers(&c), [power(false, false)]);
    // Only the Mentor Spirit quality goes with its mentor.
    set_mentor(
        &rules,
        &mut c,
        &QualityId::new("quality/beasts-way"),
        Some("mentor/cat".into()),
    );
    assert_eq!(
        mentor(&c),
        (pick("quality/beasts-way", Some("mentor/cat")), None)
    );
    set_mentor(&rules, &mut c, &QualityId::new("quality/beasts-way"), None);
    assert_eq!(mentor(&c), (pick("quality/beasts-way", None), None));
    set_way(&rules, &mut c, None);
    set_mentor(&rules, &mut c, &MENTOR_SPIRIT, Some("mentor/cat".into()));
    set_mentor(&rules, &mut c, &MENTOR_SPIRIT, None);
    assert_eq!(mentor(&c), (None, None));
}

#[test]
fn tradition_edits() {
    let (rules, mut c) = rules_and_human();
    let free = |id: &str| PowerPick {
        id: id.into(),
        mentor: true,
        ..Default::default()
    };
    c.magic = Some(Magic {
        kind: ADEPT.into(),
        ..Default::default()
    });
    // Shark grants Killing Hands, the tradition Berserk.
    set_mentor(&rules, &mut c, &MENTOR_SPIRIT, Some("mentor/shark".into()));
    c.magic.as_mut().unwrap().powers = vec![
        free("adept-power/killing-hands"),
        free("adept-power/berserk"),
    ];
    let powers = |c: &Character| c.magic.as_ref().unwrap().powers.clone();
    set_tradition(&rules, &mut c, Some("tradition/norse-berserker".into()));
    assert_eq!(
        powers(&c),
        [
            free("adept-power/killing-hands"),
            free("adept-power/berserk")
        ]
    );
    // A new mentor drops only its predecessor's.
    set_mentor(&rules, &mut c, &MENTOR_SPIRIT, Some("mentor/cat".into()));
    assert_eq!(powers(&c), [free("adept-power/berserk")]);
    set_mentor(&rules, &mut c, &MENTOR_SPIRIT, Some("mentor/shark".into()));
    c.magic.as_mut().unwrap().powers = vec![
        free("adept-power/killing-hands"),
        free("adept-power/berserk"),
    ];
    set_tradition(&rules, &mut c, None);
    assert_eq!(powers(&c), [free("adept-power/killing-hands")]);
}

#[test]
fn a_power_takes_the_discount_it_needs() {
    let (rules, mut c) = rules_and_human();
    c.magic = Some(Magic {
        kind: ADEPT.into(),
        ..Default::default()
    });
    set_way(
        &rules,
        &mut c,
        Some(&QualityId::new("quality/warriors-way")),
    );
    c.attributes.insert(Attribute::Magic, 2);
    let pick = |id: &str, level| PowerPick {
        id: id.into(),
        level,
        ..Default::default()
    };
    // 1.75 of the 2 Power Points.
    add_power(
        &rules,
        &mut c,
        pick("adept-power/combat-sense", Some(3)),
        true,
    );
    add_power(
        &rules,
        &mut c,
        pick("adept-power/enhanced-accuracy", None),
        false,
    );
    // The last 0.25 pays for one with the only discount, not for another.
    let last = pick("adept-power/killing-hands", None);
    let next = pick("adept-power/critical-strike", None);
    assert!(affordable(&rules, &c, &last).is_some_and(|p| p.way));
    add_power(&rules, &mut c, last, false);
    assert_eq!(affordable(&rules, &c, &next), None);
    add_power(&rules, &mut c, next, false);
    let powers = &c.magic.as_ref().unwrap().powers;
    let discounts: Vec<bool> = powers.iter().map(|p| p.way).collect();
    assert_eq!(discounts, [false, false, true, false]);
}
