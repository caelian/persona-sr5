use super::*;

fn implant(id: &str, rating: u8) -> GearPick {
    let rating = if rating > 0 {
        format!("rating = {rating}")
    } else {
        String::new()
    };
    let text = format!("{BRICK}\n[[gear]]\nid = \"{id}\"\n{rating}\n");
    Character::from_toml(&text).unwrap().gear.remove(0)
}

/// Brick, a troll, with the implants all in use.
fn with(implants: &[(&str, u8)]) -> Character {
    let mut c = Character::from_toml(BRICK).unwrap();
    c.gear = implants.iter().map(|(id, r)| implant(id, *r)).collect();
    c
}

fn more(c: &Character, rules: &Rules, attribute: Attribute) -> i32 {
    i32::from(c.attribute(rules, attribute)) - i32::from(c.natural(rules, attribute))
}

fn about_gear(c: &Character, rules: &Rules) -> Vec<String> {
    let errors = c.creation_report(rules).errors.texts().into_iter();
    let apart = |e: &String| !e.contains("availability") && !e.contains("nuyen");
    errors
        .filter(|e| e.starts_with("gear") && apart(e))
        .collect()
}

#[test]
fn implants_raise_attributes_and_values() {
    let rules = rules();
    let bare = with(&[]).derived(&rules);
    let c = with(&[
        ("cyber/muscle-replacement", 2),
        ("bio/cerebral-booster", 3),
        ("cyber/wired-reflexes", 1),
        ("bio/damage-compensators", 4),
        ("bio/enhanced-articulation", 0),
        ("cyber/bone-lacing-titanium", 0),
        ("bio/synthacardium", 2),
    ]);
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    for (attribute, by) in [
        (Attribute::Strength, 2),
        (Attribute::Agility, 2),
        (Attribute::Logic, 3),
        (Attribute::Reaction, 1),
        (Attribute::Body, 0),
    ] {
        assert_eq!(more(&c, &rules, attribute), by, "{attribute:?}");
    }
    let d = c.derived(&rules);
    assert_eq!(d.initiative.dice, bare.initiative.dice + 1);
    assert_eq!(d.wound_boxes_ignored, bare.wound_boxes_ignored);
    assert_eq!(d.wound_boxes_shared, 4);
    assert_eq!(d.armor, bare.armor + 3);
    let bonuses = c.limit(&rules, Limit::Physical).bonuses;
    assert_eq!(bonuses.iter().map(|b| b.by).sum::<i32>(), 1);
    let running = skill_dice(&c, &rules, "skill/running");
    assert!(of(&running, BonusKind::Dice).contains(&(None, 2)));
}

#[test]
fn skin_armor_replaces_the_trolls_own() {
    let rules = rules();
    let armor = |implants: &[(&str, u8)]| with(implants).derived(&rules).armor;
    assert_eq!(armor(&[("bio/orthoskin", 3)]), armor(&[]) + 3 - 1);
    // Switched off, it is still in the skin.
    let mut c = with(&[("bio/orthoskin", 3)]);
    c.gear[0].stowed = true;
    assert_eq!(c.derived(&rules).armor, armor(&[]) - 1);
}

#[test]
fn one_of_incompatible_implants_is_in_use() {
    let rules = rules();
    let mut c = with(&[]);
    c.add_gear(&rules, implant("cyber/wired-reflexes", 2));
    c.add_gear(&rules, implant("bio/synaptic-booster", 1));
    let used = |c: &Character| c.gear.iter().map(|p| !p.stowed).collect::<Vec<_>>();
    // Never chosen for the player (ruling, user).
    assert_eq!(used(&c), [true, false]);
    assert_eq!(more(&c, &rules, Attribute::Reaction), 2);
    c.switch_gear(&rules, 1, true);
    assert_eq!(used(&c), [false, true]);
    assert_eq!(more(&c, &rules, Attribute::Reaction), 1);
    assert_eq!(about_gear(&c, &rules), Vec::<String>::new());
    c.gear[0].stowed = false;
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(
        about_gear(&c, &rules),
        ["gear `bio/synaptic-booster`: does not work with `cyber/wired-reflexes`"]
    );
    // Used for a while only, so it goes in switched off.
    let mut c = with(&[]);
    c.add_gear(&rules, implant("bio/pain-editor", 0));
    assert_eq!(used(&c), [false]);
    assert!(!c.derived(&rules).no_wound_modifiers);
    c.switch_gear(&rules, 0, true);
    assert!(c.derived(&rules).no_wound_modifiers);
    assert_eq!(more(&c, &rules, Attribute::Willpower), 1);
    assert_eq!(more(&c, &rules, Attribute::Intuition), -1);
}

#[test]
fn only_wired_reflexes_and_reaction_enhancers_go_beyond_four() {
    let rules = rules();
    let reaction = |implants: &[(&str, u8)]| {
        let c = with(implants);
        assert_eq!(about_gear(&c, &rules), Vec::<String>::new());
        more(&c, &rules, Attribute::Reaction)
    };
    assert_eq!(
        reaction(&[("cyber/wired-reflexes", 3), ("cyber/reaction-enhancers", 2)]),
        5
    );
    let mut c = with(&[("cyber/wired-reflexes", 3), ("cyber/reaction-enhancers", 3)]);
    // Without WiFi only one of them works.
    c.gear[0].offline = true;
    assert_eq!(
        about_gear(&c, &rules),
        ["gear `cyber/reaction-enhancers`: does not work with `cyber/wired-reflexes`"]
    );
    c.gear[0].offline = false;
    c.switch_wifi(&rules, 1, false);
    assert!(c.gear[0].stowed && !c.gear[1].stowed);
    c.switch_gear(&rules, 0, true);
    assert!(!c.gear[0].stowed && c.gear[1].stowed);
    c.switch_wifi(&rules, 1, true);
    c.switch_gear(&rules, 1, true);
    assert_eq!(about_gear(&c, &rules), Vec::<String>::new());
    assert_eq!(more(&c, &rules, Attribute::Reaction), 6);
    c.shifted = true;
    assert_eq!(c.uncapped(&rules, Attribute::Reaction), 0);
    let strong = with(&[
        ("bio/muscle-augmentation", 4),
        ("bio/suprathyroid-gland", 0),
    ]);
    assert_eq!(more(&strong, &rules, Attribute::Strength), 4);
}

#[test]
fn an_implant_in_use_outdoes_reaction_powers() {
    let rules = rules();
    let powers = "type = \"magic-type/adept\"\npower = [{ id = \"adept-power/improved-reflexes\", level = 2 },\n\
        { id = \"adept-power/improved-physical-attribute\", attribute = \"reaction\", level = 1 },\n\
        { id = \"adept-power/improved-physical-attribute\", attribute = \"agility\", level = 1 }]";
    let mut c = Character::from_toml(&magical(BRICK, powers, "magic = 6\n")).unwrap();
    c.gear.clear();
    let reaction = |c: &Character| more(c, &rules, Attribute::Reaction);
    assert_eq!(reaction(&c), 3);
    // Improved Reflexes with no technological boost, the attribute power with some.
    c.gear = vec![implant("cyber/reaction-enhancers", 1)];
    assert_eq!(reaction(&c), 1 + 1);
    c.gear = vec![implant("cyber/wired-reflexes", 1)];
    assert_eq!((reaction(&c), c.derived(&rules).initiative.dice), (1, 2));
    assert_eq!(more(&c, &rules, Attribute::Agility), 1);
    c.gear[0].stowed = true;
    assert_eq!((reaction(&c), c.derived(&rules).initiative.dice), (3, 3));
}

#[test]
fn cats_eyes_give_low_light_vision() {
    let rules = rules();
    let c = with(&[("bio/cats-eyes", 0)]);
    let granted = c.granted_qualities(&rules);
    let vision = granted
        .iter()
        .find(|q| &**q.id == "quality/low-light-vision")
        .unwrap();
    assert!(matches!(vision.by, Source::Gear { .. }));
}

#[test]
fn bioware_adds_to_a_device() {
    let rules = rules();
    let mask = "\n[[gear]]\nid = \"armor/respirator\"\nrating = 2\n\
        [[gear]]\nid = \"bio/tracheal-filter\"\nrating = 1\n\
        [[gear]]\nid = \"bio/toxin-extractor\"\nrating = 3\n";
    let base = with(&[]);
    let c = Character::from_toml(&format!("{BRICK}{mask}")).unwrap();
    let pool = c.test_pool(&rules, Test::ToxinResistance);
    let bare = base.test_pool(&rules, Test::ToxinResistance);
    assert_eq!(pool.total(), bare.total() + 3);
    let inhaled = conditional(&pool).into_iter();
    let inhaled = inhaled.filter(|(when, _)| when == "condition/resisting-inhalation-toxins");
    let inhaled = inhaled.map(|(_, by)| by);
    assert_eq!(inhaled.sum::<i32>(), 3);
}

#[test]
fn a_reflex_recorder_is_for_one_physical_skill() {
    let rules = rules();
    let recorder = |skill: &str, detail: Option<&str>| GearPick {
        skill: Some(skill.into()),
        detail: detail.map(Picked::listed),
        ..implant("bio/reflex-recorder", 0)
    };
    let mut c = with(&[]);
    c.gear = vec![
        recorder("skill/running", None),
        recorder("skill/swimming", None),
    ];
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    let running = skill_dice(&c, &rules, "skill/running");
    assert!(of(&running, BonusKind::Dice).contains(&(None, 1)));
    c.gear.push(recorder("skill/running", None));
    c.gear.push(recorder("skill/computer", None));
    c.gear.push(recorder("skill/exotic-melee-weapon", None));
    assert_eq!(
        c.check(&rules).texts(),
        [
            "gear `bio/reflex-recorder`: not for the skill `skill/computer`",
            "gear `bio/reflex-recorder`: needs a detail",
            "gear `bio/reflex-recorder`: only one goes in"
        ]
    );
    c.gear = vec![recorder(
        "skill/exotic-melee-weapon",
        Some("weapon/monofilament-whip"),
    )];
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
}

#[test]
fn some_implants_leave_no_place_for_others() {
    let rules = rules();
    let problems = |implants: &[(&str, u8)]| with(implants).check(&rules).texts();
    assert_eq!(
        problems(&[("cyber/smartlink", 0), ("bio/cats-eyes", 0)]),
        ["gear `bio/cats-eyes`: no place beside `cyber/smartlink`"]
    );
    assert_eq!(
        problems(&[
            ("cyber/bone-lacing-plastic", 0),
            ("cyber/bone-lacing-aluminum", 0)
        ]),
        ["gear `cyber/bone-lacing-aluminum`: no place beside `cyber/bone-lacing-plastic`"]
    );
    assert_eq!(
        problems(&[("bio/muscle-toner", 1), ("bio/muscle-toner", 2)]),
        ["gear `bio/muscle-toner`: only one goes in"]
    );
    assert!(problems(&[("bio/skin-pocket", 0), ("bio/skin-pocket", 0)]).is_empty());
    let c = with(&[("bio/cats-eyes", 0)]);
    let kept_out = |id| c.kept_out_by(&rules, &implant(id, 0)).is_some();
    assert!(kept_out("bio/cats-eyes") && kept_out("cyber/smartlink"));
    assert!(!kept_out("cyber/datajack"));
}

#[test]
fn bioware_and_qualities() {
    let rules = rules();
    let quality = |id: &str| QualityPick {
        id: id.into(),
        rating: (id == "quality/high-pain-tolerance").then_some(1),
        ..Default::default()
    };
    // Its Essence factor is for cyberware only.
    let mut c = with(&[("bio/orthoskin", 2)]);
    c.qualities.push(quality("quality/sensitive-system"));
    assert_eq!(c.essence(&rules).to_string(), "5.5");
    assert_eq!(
        about_gear(&c, &rules),
        ["gear `bio/orthoskin`: rejected, `quality/sensitive-system`"]
    );
    let mut c = with(&[("bio/damage-compensators", 1)]);
    c.qualities.push(quality("quality/high-pain-tolerance"));
    let errors = c.creation_report(&rules).errors.texts();
    assert!(
        errors
            .iter()
            .any(|e| e.contains("quality/high-pain-tolerance"))
    );
}
