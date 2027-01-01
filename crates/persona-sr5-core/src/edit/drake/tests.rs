use super::*;

#[test]
fn drake_edits() {
    let (rules, mut c) = rules_and_human();
    c.rules.books = vec!["book/hs".into(), "book/rf".into()];
    let magic = |c: &Character| c.attributes.get(&Attribute::Magic).copied();
    let ids = |c: &Character| -> Vec<_> { c.qualities.iter().map(|q| q.id.clone()).collect() };
    set_dracomorphosis(&rules, &mut c, Some(&LATENT_DRACOMORPHOSIS));
    assert_eq!(
        (ids(&c), magic(&c)),
        (vec!["quality/latent-dracomorphosis".into()], None)
    );
    assert_eq!(c.qualities[0].drake_type, None);
    set_dracomorphosis(&rules, &mut c, Some(&QualityId::new("quality/drake")));
    assert_eq!(
        (ids(&c), magic(&c)),
        (vec!["quality/drake".into()], Some(1))
    );

    // Only the powers the new type can't buy go: a western drake has horns.
    let powers = [
        "drake-power/magical-flight",
        "drake-power/horns",
        "drake-power/venom",
    ];
    c.qualities[0].drake_powers = powers.map(|id| (id.into(), 1)).into();
    set_drake_type(
        &rules,
        &mut c,
        &QualityId::new("quality/drake"),
        "drake-type/western",
    );
    assert_eq!(
        c.qualities[0].drake_type.as_deref(),
        Some("drake-type/western")
    );
    let kept: Vec<_> = c.qualities[0].drake_powers.keys().cloned().collect();
    assert_eq!(kept, ["drake-power/venom"]);

    // A drake keeps Magic without a magic type.
    let mage = Magic {
        kind: "magic-type/magician".into(),
        ..Default::default()
    };
    refit(&rules, &mut c, |c| c.magic = Some(mage));
    refit(&rules, &mut c, |c| c.magic = None);
    assert_eq!(magic(&c), Some(1));
    set_dracomorphosis(&rules, &mut c, None);
    assert_eq!((ids(&c), magic(&c)), (vec![], None));
}
