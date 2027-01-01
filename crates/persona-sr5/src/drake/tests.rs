use super::*;

#[test]
fn a_drake_type_tells_its_dracoform() {
    let (rules, c) = rules_and_human();
    let entry = |id| drake_type_entry(&rules, &c, id).unwrap();
    let feathered = entry("drake-type/feathered");
    assert_eq!(lines(&feathered, "Attributes in dracoform").len(), 5);
    let powers = lines(&feathered, "Powers");
    assert!(powers.contains(&"Hardened Armor: +2".into()), "{powers:?}");
    assert!(powers.contains(&"Natural Weapon (Tail): STR + 3P, AP -1, Reach +1: ".into()));
    let jumping = |p: &String| p.starts_with("Vestigial Wings: Gymnastics tests to jump");
    assert!(powers.iter().any(jumping));
    let sea = entry("drake-type/sea");
    let buys = lines(&sea, "Can buy in play, unlike some types");
    assert_eq!(buys, ["Adaptive Coloration: 9 Karma"]);
}

#[test]
fn only_technomancers_cannot_be_drakes() {
    let (rules, mut c) = rules_and_human();
    let blocked = |c: &Character| {
        ["quality/drake", "quality/latent-dracomorphosis"].map(|id| {
            let quality = rules.qualities.iter().find(|q| *q.id == *id).unwrap();
            dracomorphosis_problem(&rules, c, quality).is_some()
        })
    };
    set_dracomorphosis(
        &rules,
        &mut c,
        Some(&QualityId::new("quality/latent-dracomorphosis")),
    );
    for kind in std::iter::once(None).chain(rules.magic_types.iter().map(|t| Some(&t.id))) {
        set_magic_type(&rules, &mut c, kind.cloned());
        let technomancer = kind.is_some_and(|k| k == "magic-type/technomancer");
        assert_eq!(blocked(&c), [technomancer, false], "{kind:?}");
    }
}

#[test]
fn a_drake_tells_its_cost() {
    let (rules, c) = rules_and_human();
    let drake = dracomorphosis_entry(&rules, &c, "quality/drake").unwrap();
    assert_eq!(lines(&drake, "Cost")[0], "Karma: 75");
    assert!(lines(&drake, "Effects")[0].ends_with(": granted"));
    let latent = dracomorphosis_entry(&rules, &c, "quality/latent-dracomorphosis").unwrap();
    assert_eq!(lines(&latent, "Cost"), ["Karma: 5"]);
}
