use super::*;

#[test]
fn power_bonuses_are_named() {
    let (rules, mut c) = rules_and_human();
    let mut texts = |id: &str, level| {
        let pick = PowerPick {
            id: id.into(),
            level,
            attribute: Some(Attribute::Agility),
            skill: Some("skill/pistols".into()),
            limit: Some(Limit::Mental),
            ..Default::default()
        };
        c.magic = Some(Magic {
            kind: ADEPT.into(),
            powers: vec![pick],
            ..Default::default()
        });
        let mut texts: Vec<_> = c
            .power_bonuses(&rules)
            .iter()
            .map(|b| (b.when.is_some(), bonus_text(&rules, b)))
            .collect();
        texts.sort();
        texts
    };
    for (id, level, label, value) in [
        (
            "adept-power/improved-physical-attribute",
            2,
            "Agility",
            "+2",
        ),
        ("adept-power/improved-potential", 1, "Mental limit", "+1"),
        (
            "adept-power/improved-reflexes",
            2,
            "Initiative dice",
            "+2D6",
        ),
        ("adept-power/improved-ability", 1, "Pistols", "+1 die"),
        ("adept-power/combat-sense", 2, "Defense", "+2 dice"),
        (
            "adept-power/flexibility",
            2,
            "Escape Artist",
            "-2 threshold",
        ),
        ("adept-power/mystic-armor", 3, "Armor", "+3"),
    ] {
        let first = texts(id, Some(level)).remove(0);
        assert_eq!(first, (false, (label.into(), value.into())));
    }
    // None falls back to the name in the code, such as `Category(Social)`.
    for power in &rules.adept_powers {
        for (conditional, (label, _)) in texts(&power.id, None) {
            assert!(conditional || !label.contains('('), "{}: {label}", power.id);
        }
    }
}

#[test]
fn a_keyword_is_named_by_its_category() {
    let (rules, _) = rules_and_human();
    let keywords = |id: &str| {
        let spell = rules.spells.iter().find(|s| s.id == id).unwrap();
        keyword_text(&rules, &spell.keywords, |rule| rule.applies_to(spell)).unwrap()
    };
    let mut area = rules.spells.iter();
    let area = |category| {
        let of = |s: &&Spell| s.category == category && s.keywords.iter().any(|k| k == "area");
        area.find(of).unwrap().id.as_str()
    };
    let [combat, detection] = [SpellCategory::Combat, SpellCategory::Detection].map(area);
    assert!(keywords(combat).contains("Area"));
    assert!(!keywords(combat).contains("(A)"));
    Language::German.during(|| {
        assert!(keywords(combat).contains("Fläche"));
        assert!(keywords(detection).contains("Ungerichtet"));
    });
}

#[test]
fn a_power_names_the_implant_it_gives_way_to() {
    let (rules, mut c) = rules_and_human();
    let pick = PowerPick {
        id: "adept-power/improved-reflexes".into(),
        level: Some(1),
        ..Default::default()
    };
    assert_eq!(outdone_text(&rules, &c, &pick), None);
    let implant = "[[gear]]\nid = \"cyber/wired-reflexes\"\nrating = 1\n";
    c = Character::from_toml(&(c.to_toml().unwrap() + implant)).unwrap();
    assert_eq!(
        outdone_text(&rules, &c, &pick).unwrap(),
        "Improved Reflexes gives way to Wired reflexes, which is in use"
    );
}

#[test]
fn a_power_is_set_up_within_its_limits_before_it_is_added() {
    let (rules, mut c) = rules_and_human();
    set_magic_type(&rules, &mut c, Some("magic-type/adept".into()));
    c.attributes.insert(Attribute::Magic, 3);
    let power = |id: &str| rules.adept_powers.iter().find(|p| p.id == id).unwrap();
    let attribute = power("adept-power/improved-physical-attribute");
    let base = PowerPick {
        id: attribute.id.clone(),
        level: Some(9),
        ..Default::default()
    };
    let choices = power_choices(&rules, &c, attribute, &base);
    let (after, pick) = with_power(&rules, &c, attribute, choices[0].1.clone());
    // Magic caps the level.
    assert_eq!(pick.level, Some(3));
    assert_eq!(after.power_points(&rules).0, 3.0);
    // Its choice is gone then, the others are not.
    let left = power_choices(&rules, &after, attribute, &base);
    assert_eq!(left.len(), choices.len() - 1);
    assert!(!power_open(&rules, &after, attribute, &pick));
    // One listed already is still shown as itself, not as the last of the list.
    let mut listed = after.clone();
    let other = PowerPick {
        id: "adept-power/improved-sense".into(),
        ..Default::default()
    };
    listed.magic.as_mut().unwrap().powers.push(other);
    let shown = with_power(&rules, &listed, attribute, pick.clone()).1;
    assert_eq!(shown.id, pick.id);
}

#[test]
fn the_power_points_say_what_strictures_took() {
    let (rules, mut c) = rules_and_human();
    c.magic = Some(toml::from_str("type = 'magic-type/mystic-adept'\npower-points = 2").unwrap());
    c.attributes.insert(Attribute::Magic, 3);
    c.career = Some(Career::new(c.clone()));
    assert_eq!(power_point_losses(&c), "");
    let group = "name = 'Lodge'\nstrictures = { deed = true }\npenalties = ['magic-loss']";
    let join = |c: &mut Character| join_group(c, toml::from_str(group).unwrap());
    c.change_in_play(&rules, InPlay::Bought, join);
    assert_eq!(power_point_losses(&c), "1 until atoned for");
    c.change_in_play(&rules, InPlay::Given, |c| leave_group(c, 0));
    c.change_in_play(&rules, InPlay::Bought, join);
    let both = "1 lost for good, 1 until atoned for";
    assert_eq!(power_point_losses(&c), both);
}
