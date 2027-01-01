use super::*;

#[test]
fn spirits_are_for_who_can_summon_them() {
    let (rules, mut character) = rules_and_human();
    let kind = "type = \"magic-type/magician\"\ntradition = \"tradition/hermetic\"\n\
        initiation = [{ metamagic = \"metamagic/spirit-expansion-umt-beasts\" }]";
    character.magic = Some(toml::from_str(kind).unwrap());
    character.attributes.insert(Attribute::Magic, 5);
    assert!(Spirits::of(&rules, &character).is_none());
    let learned = |id: &SkillId| SkillPick {
        id: id.clone(),
        rating: 4,
        ..Default::default()
    };
    character.skills.push(learned(&SUMMONING));
    let affinity = "id = \"quality/spirit-affinity\"\nspirit = \"spirit/fire\"";
    character.qualities = vec![toml::from_str(affinity).unwrap()];
    let spirits = Spirits::of(&rules, &character).unwrap();
    assert!(spirits.binding.is_none());
    assert_eq!((spirits.highest, spirits.summoning.dice), (10, 9));
    let forces: Vec<_> = spirits.forces.iter().map(|one| one.force).collect();
    assert_eq!(forces, [3, 4, 5, 6, 7]);
    let physical: Vec<_> = spirits
        .forces
        .iter()
        .map(|one| one.physical_drain)
        .collect();
    assert_eq!(physical, [false, false, false, true, true]);

    let of = |name: &str| spirits.types.iter().find(|t| t.name == name).unwrap();
    let fire = of("Spirits of Fire");
    assert_eq!(fire.helps, ["Combat"]);
    assert_eq!(fire.remarks, ["Services: +1"]);
    assert_eq!(fire.skills, "Exotic Ranged Weapon, Running");
    assert!(!fire.powers.contains("Sapience") && fire.powers.contains("Engulf"));
    assert_eq!(fire.forces[2].attributes, [6, 7, 8, 3, 5, 5, 6, 5]);
    assert_eq!(fire.forces[2].initiative, "13 + 2D6");
    assert_eq!((fire.forces[2].physical, fire.forces[2].unarmed), (11, 12));
    let beasts = of("Spirits of Beasts");
    assert!(beasts.helps.is_empty());
    assert!(beasts.optional.contains("Natural Weapon (DV Force P)"));
    let senses = "Enhanced Senses (Hearing, Low-Light Vision, Smell)";
    assert!(beasts.powers.contains(senses), "{}", beasts.powers);

    character.skills.push(learned(&BINDING));
    let binds = Spirits::of(&rules, &character).unwrap();
    assert_eq!(binds.binding.unwrap().dice, 9);
    let fire = binds.types.iter().find(|t| t.name == "Spirits of Fire");
    assert_eq!(fire.unwrap().remarks, ["Binding: +1 die", "Services: +1"]);
}

#[test]
fn a_tradition_can_have_every_type() {
    let (rules, mut character) = rules_and_human();
    let tradition = rules.traditions.iter();
    let mut tradition = tradition.filter(|t| {
        let spirits = t.spirits.as_ref();
        spirits.is_some_and(|s| s.combat == ["any"])
    });
    let kind = format!(
        "type = \"magic-type/magician\"\ntradition = \"{}\"",
        tradition.next().unwrap().id
    );
    character.magic = Some(toml::from_str(&kind).unwrap());
    let types = character.spirit_types(&rules);
    assert_eq!(types.len(), 10);
    assert!(types.iter().all(|(_, helps)| helps.len() == 5));
    let task = types.iter().find(|(spirit, _)| spirit.id == "spirit/task");
    let told = |power| covers(&rules, task.unwrap().0, power).unwrap();
    assert_eq!(
        told(ENHANCED_SENSES),
        "one of: Hearing, Low-Light Vision, Thermographic Vision, Smell"
    );
    assert_eq!(
        told(SKILL_POWER),
        "one of: Technical skills, Physical skills"
    );
}
