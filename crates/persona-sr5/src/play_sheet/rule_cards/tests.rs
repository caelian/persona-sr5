use super::*;

fn told<'a>(cards: &'a [Card], id: &str, row: &str) -> Option<&'a str> {
    let card = cards.iter().find(|card| card.id == id).unwrap();
    let row = card.rows.iter().find(|line| line.label == row)?;
    Some(&row.value)
}

#[test]
fn who_can_jump_in_is_told_what_it_gives() {
    let (rules, mut character) = rules_and_human();
    let row = |character: &Character| {
        let cards = RuleCards::of(&rules, character);
        told(&cards.gear, "vehicles-and-drones", "Jumped in").map(String::from)
    };
    assert_eq!(row(&character), None);
    let rig = "id = \"cyber/control-rig\"\nrating = 1";
    character.gear.push(toml::from_str(rig).unwrap());
    assert_eq!(row(&character), jumped_in_text(&rules, &character));
}

#[test]
fn cards_have_the_values_of_the_character() {
    let (rules, mut character) = rules_and_human();
    character.attributes.insert(Attribute::Body, 4);
    character.attributes.insert(Attribute::Willpower, 3);
    character.attributes.insert(Attribute::Logic, 4);
    let cards = RuleCards::of(&rules, &character);
    let healing = &cards.edge_and_healing;
    let rest = told(healing, "rest", "Physical").unwrap();
    assert!(rest.starts_with("BOD + BOD: 8 dice"), "{rest}");
    assert!(told(healing, "rest", "Stun").unwrap().contains(": 7 dice"));
    let untrained = told(healing, "first-aid", "Heals").unwrap();
    assert!(untrained.contains("Untrained"), "{untrained}");
    assert!(
        told(healing, "rest", "Medicine")
            .unwrap()
            .ends_with("Not in combat")
    );
    assert_eq!(told(&cards.how_to_roll, "attributes", "MAG"), None);

    for skill in [&FIRST_AID, &MEDICINE] {
        character.skills.push(SkillPick {
            id: skill.clone(),
            rating: 5,
            ..Default::default()
        });
    }
    let healer = "id = \"quality/quick-healer\"";
    character.qualities = vec![toml::from_str(healer).unwrap()];
    character.attributes.insert(Attribute::Magic, 2);
    let cards = RuleCards::of(&rules, &character);
    let healing = &cards.edge_and_healing;
    assert!(
        told(healing, "first-aid", "Heals")
            .unwrap()
            .contains("rating of 5")
    );
    assert!(
        told(healing, "first-aid", "Test")
            .unwrap()
            .contains("(2): 9 dice [")
    );
    let stabilize = told(healing, "dying", "Stabilize").unwrap();
    assert!(
        stabilize.contains(". Yours: First Aid 9 dice ["),
        "{stabilize}"
    );
    assert!(told(&cards.how_to_roll, "attributes", "MAG").is_some());
    let rest = healing.iter().find(|card| card.id == "rest").unwrap();
    assert!(
        rest.remarks.iter().any(|r| r.ends_with("+2 dice")),
        "{rest:?}"
    );
}

#[test]
fn combat_cards_have_what_the_character_can_do() {
    let (rules, mut character) = rules_and_human();
    let bare = RuleCards::of(&rules, &character);
    assert!(
        bare.action_phase
            .iter()
            .all(|card| card.id != "firing-modes")
    );
    assert_eq!(told(&bare.actions, "complex", "Reload"), None);
    assert!(bare.body_parts.is_empty() && bare.body_effects.is_empty());
    let off_hand = |cards: &RuleCards| {
        let card = cards.attack_modifiers.iter();
        let mut card = card.filter(|card| card.id == "melee-attack");
        card.next()
            .unwrap()
            .rows
            .iter()
            .any(|row| row.id == "off-hand")
    };
    assert!(off_hand(&bare));

    let gear = ["weapon/ares-predator-v", "ammo/apds", "vision/low-light"];
    let gear = gear.map(|id| toml::from_str(&format!("id = \"{id}\"")).unwrap());
    character.gear = gear.into();
    let ambidextrous = "id = \"quality/ambidextrous\"";
    character.qualities = vec![toml::from_str(ambidextrous).unwrap()];
    let core = RuleCards::of(&rules, &character);
    let modes = |cards: &RuleCards| {
        let card = cards.action_phase.iter().find(|c| c.id == "firing-modes");
        let card = card.unwrap();
        let rows: Vec<_> = card.rows.iter().map(|row| row.id.clone()).collect();
        (card.source.clone().unwrap(), rows)
    };
    let (source, rows) = modes(&core);
    assert_eq!(source, "SR5 p. 180");
    let all = [
        "semi-automatic",
        "semi-automatic-burst",
        "recoil",
        "below-zero",
        "several-targets",
        "too-few-rounds",
    ];
    assert_eq!(rows, all);
    assert!(told(&core.actions, "complex", "Reload").is_some());
    assert!(!off_hand(&core));
    let around = &core.attack_conditions[0].rows;
    assert!(around.iter().any(|row| row.id == "low-light"));
    assert!(around.iter().all(|row| row.id != "thermographic"));
    let shots = |cards: &RuleCards| {
        let mut cards = cards.attack_modifiers.iter();
        cards.any(|card| card.id == "shots-by-ammunition")
    };
    assert!(!shots(&core));

    character.rules = toml::from_str("books = [\"book/rg\"]").unwrap();
    let more = RuleCards::of(&rules, &character);
    let (source, rows) = modes(&more);
    assert_eq!(source, "SR5 p. 180, R&G p. 119");
    assert!(rows.contains(&"double-tap".into()) && !rows.contains(&"aimed-burst".into()));
    assert!(shots(&more));
    assert_eq!(more.body_parts[0].rows.len(), 16);
    let german = Language::German.during(|| RuleCards::of(&rules, &character));
    assert_eq!(modes(&german).0, "SR5 S. 181, KF S. 120");
    // Mounted on a vehicle it is not at hand.
    assert_eq!(told(&more.actions, "complex", "Mounted Weapon"), None);
}

#[test]
fn explosives_and_barriers_are_for_those_who_use_them() {
    let (rules, mut character) = rules_and_human();
    let rows = |character: &Character, id: &str| -> Vec<String> {
        let cards = RuleCards::of(&rules, character).attack_modifiers;
        let card = cards.into_iter().find(|card| card.id == id);
        card.map_or(Vec::new(), |card| {
            card.rows.into_iter().map(|row| row.id).collect()
        })
    };
    let explosives = "grenades-and-rockets";
    let has = |rows: &[String], id: &str| rows.iter().any(|row| row == id);
    assert!(rows(&character, explosives).is_empty());
    assert!(!has(&rows(&character, "barriers"), "physical-barrier"));

    let grenade = "id = \"explosive/fragmentation-grenade\"";
    character.gear.push(toml::from_str(grenade).unwrap());
    let thrown = rows(&character, explosives);
    assert!(has(&thrown, "scatter-thrown") && !has(&thrown, "scatter-launched"));

    let rocket = "id = \"explosive/fragmentation-rocket\"";
    let launcher = rules.gear.iter().find(|gear| {
        let mut weapons = gear.weapons.iter();
        weapons.any(|weapon| weapon.specializations.contains(&"rocket-launchers".into()))
    });
    let launcher = format!("id = \"{}\"", launcher.unwrap().id);
    character.gear = [rocket, &launcher]
        .map(|pick| toml::from_str(pick).unwrap())
        .into();
    let launched = rows(&character, explosives);
    assert!(has(&launched, "scatter-launched") && !has(&launched, "scatter-thrown"));

    let mage = "type = \"magic-type/magician\"\nspell = [{ id = \"spell/physical-barrier\" }]";
    character.magic = Some(toml::from_str(mage).unwrap());
    assert!(has(&rows(&character, "barriers"), "physical-barrier"));
}

/// Core p.69: every magician perceives, only full ones project, adepts need the power.
#[test]
fn the_astral_plane_is_for_those_who_see_it() {
    let (rules, mut character) = rules_and_human();
    let mut shown = |kind: &str, magic: u8| {
        character.magic = Some(toml::from_str(kind).unwrap());
        character.attributes.insert(Attribute::Magic, magic);
        RuleCards::of(&rules, &character).astral_space
    };
    assert!(shown("type = \"magic-type/adept\"", 4).is_empty());
    let adept = "type = \"magic-type/adept\"\npower = [{ id = \"adept-power/astral-perception\" }]";
    assert_eq!(shown(adept, 4).len(), 4);
    assert_eq!(shown("type = \"magic-type/aspected-magician\"", 4).len(), 4);
    let mage = shown("type = \"magic-type/magician\"", 4);
    assert_eq!(mage.len(), 5);
    let time = told(&mage, "astral-projection", "Time").unwrap();
    assert!(time.starts_with("At most 8 hours"), "{time}");
    assert_eq!(told(&mage, "reading-auras", "Test"), None);

    character.skills.push(SkillPick {
        id: ASSENSING.clone(),
        rating: 3,
        ..Default::default()
    });
    let cards = RuleCards::of(&rules, &character).astral_space;
    let test = told(&cards, "reading-auras", "Test").unwrap();
    assert!(test.starts_with("Assensing + INT [Astral]: "), "{test}");
    assert_eq!(told(&cards, "reading-auras", "Without Assensing"), None);
}

/// `filled` leaves out what it does not know.
#[test]
fn all_values_in_the_texts_are_known() {
    let (rules, character) = rules_and_human();
    let values = values(&rules, &character);
    for texts in rules.texts.values() {
        for (id, text) in &texts[&Category::RuleCards] {
            for (row, text) in &text.choices {
                assert!(text.contains(": "), "{id} {row}: no title");
                for name in text.split('{').skip(1) {
                    let name = name.split('}').next().unwrap();
                    assert!(values.contains_key(name), "{id} {row}: {name}");
                }
            }
        }
    }
}
