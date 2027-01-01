use super::*;

#[test]
fn power_effects() {
    let mut rules = rules();
    // Bought once: counts as level 1.
    let astral = rules
        .adept_powers
        .iter_mut()
        .find(|p| p.id == "adept-power/astral-perception");
    astral.unwrap().effects.push(Effect::Dice {
        pool: Some(PoolTarget::Test(Test::Defense)),
        by: Amount::PerLevel { per_level: 1 },
        when: None,
    });
    let powers = r#"{ id = "adept-power/improved-ability", skill = "skill/pistols", level = 2 }, { id = "adept-power/combat-sense", level = 3 }, { id = "adept-power/astral-perception" }, { id = "adept-power/improved-potential", limit = "mental", level = 2 }"#;
    let magic = format!("type = \"magic-type/adept\"\npower = [{powers}]");
    let brick = Character::from_toml(&magical(BRICK, &magic, "magic = 6\n")).unwrap();
    let plain = Character::from_toml(BRICK).unwrap();
    assert_eq!(brick.check(&rules).texts(), Vec::<String>::new());
    let pistols = |c: &Character| {
        c.dice_pool(&rules, &SkillId::new("skill/pistols"), None)
            .unwrap()
            .modifier()
    };
    assert_eq!(pistols(&brick) - pistols(&plain), 2);
    let defense = brick.test_pool(&rules, Test::Defense);
    let (rea, int) = (Attribute::Reaction, Attribute::Intuition);
    let sum = i32::from(brick.attribute(&rules, rea) + brick.attribute(&rules, int));
    assert_eq!((defense.base(), defense.modifier()), (sum, 4));
    let (after, before) = (brick.derived(&rules), plain.derived(&rules));
    assert_eq!(after.mental_limit, before.mental_limit + 2);
    assert_eq!(after.physical_limit, before.physical_limit);
    let tolerant = format!(
        "{}\n[[quality]]\nid = \"quality/high-pain-tolerance\"\nrating = 1\n",
        magical(
            BRICK,
            "type = \"magic-type/adept\"\npower = [{ id = \"adept-power/pain-resistance\", level = 1 }]",
            "magic = 6\n"
        )
    );
    let errors = Character::from_toml(&tolerant)
        .unwrap()
        .creation_report(&rules)
        .errors
        .texts();
    assert!(
        errors.contains(&"quality `quality/high-pain-tolerance`: requirements not met".to_owned())
    );
}

#[test]
fn power_bonuses_sum_the_powers_alone() {
    let rules = rules();
    let adept = |powers: &str| {
        let magic = format!("type = \"magic-type/adept\"\npower = [{powers}]");
        Character::from_toml(&magical(BRICK, &magic, "magic = 6\n")).unwrap()
    };
    // Reaction +3 and +2 stop at +4; perception adds up over two powers.
    let c = adept(
        r#"{ id = "adept-power/improved-reflexes", level = 3 },
        { id = "adept-power/improved-physical-attribute", attribute = "reaction", level = 2 },
        { id = "adept-power/enhanced-perception", level = 1 },
        { id = "adept-power/improved-ability", skill = "skill/perception", level = 2 },
        { id = "adept-power/improved-potential", limit = "mental", level = 1 },
        { id = "adept-power/flexibility", level = 2 }"#,
    );
    let bonuses = c.power_bonuses(&rules);
    let find = |to: BonusTo| {
        let mut found = bonuses.iter().filter(|b| b.to == to);
        let bonus = found.next().unwrap();
        assert_eq!(found.next(), None);
        (bonus.by, bonus.kind == BonusKind::Threshold, bonus.when)
    };
    let [perception, assensing, escaping] =
        ["skill/perception", "skill/assensing", "skill/escape-artist"].map(SkillId::new);
    let skill = |id| BonusTo::Skill(SkillKey::Active(id, None));
    let plain = |by| (by, false, None);
    assert_eq!(find(BonusTo::Attribute(Attribute::Reaction)), plain(4));
    assert_eq!(find(BonusTo::Stat(&Stat::InitiativeDice)), plain(3));
    assert_eq!(find(BonusTo::Limit(Limit::Mental)), plain(1));
    assert_eq!(find(skill(&perception)), plain(3));
    assert_eq!(find(skill(&assensing)), plain(1));
    assert_eq!(find(skill(&escaping)), (-2, true, None));
    assert_eq!(
        find(BonusTo::Situation),
        (2, false, Some("condition/resisting-subdual"))
    );
    assert_eq!(bonuses.len(), 7);

    // No effect of any power is left out; one with details has an effect for some of them.
    for power in &rules.adept_powers {
        let id = &power.id;
        let count = |pick: String| adept(&pick).power_bonuses(&rules).len();
        let count = if power.details.is_empty() {
            count(format!(r#"{{ id = "{id}" }}"#))
        } else {
            let details = power.details.iter();
            let picks = details.map(|d| format!(r#"{{ id = "{id}", detail = "{d}" }}"#));
            picks.map(count).sum()
        };
        assert_eq!(count, power.effects.len(), "{id}");
    }
}

#[test]
fn power_threshold_per_level() {
    let rules = rules();
    let magic =
        "type = \"magic-type/adept\"\npower = [{ id = \"adept-power/flexibility\", level = 2 }]";
    let brick = Character::from_toml(&magical(BRICK, magic, "magic = 6\n")).unwrap();
    let pool = brick
        .dice_pool(&rules, &SkillId::new("skill/escape-artist"), None)
        .unwrap();
    assert_eq!(of(&pool, BonusKind::Threshold), [(None, -2)]);
}

/// Core p.69.
#[test]
fn only_full_magicians_have_an_astral_initiative() {
    let rules = rules();
    let astral = |kind: &str, attributes: &str| {
        let magic = format!("type = \"magic-type/{kind}\"");
        let c = Character::from_toml(&magical(BRICK, &magic, attributes)).unwrap();
        (c.derived(&rules).astral_initiative, c)
    };
    let (initiative, c) = astral("magician", "magic = 6\n");
    let base = c.attribute(&rules, Attribute::Intuition) * 2;
    assert_eq!(initiative, Some(Initiative { base, dice: 2 }));
    for kind in ["mystic-adept", "adept", "aspected-magician"] {
        assert_eq!(astral(kind, "magic = 6\n").0, None, "{kind}");
    }
    assert_eq!(astral("technomancer", "resonance = 6\n").0, None);
}

#[test]
fn augmented_attributes() {
    let rules = rules();
    let adept = |body_level: u8| {
        let powers = format!(
            "{{ id = \"adept-power/improved-physical-attribute\", attribute = \"body\", level = {body_level} }}, \
             {{ id = \"adept-power/improved-reflexes\", level = 2 }}"
        );
        let magic = format!("type = \"magic-type/adept\"\npower = [{powers}]");
        Character::from_toml(&magical(BRICK, &magic, "magic = 6\n")).unwrap()
    };
    let (brick, capped) = (adept(3), adept(6));
    let plain = Character::from_toml(BRICK).unwrap();
    let natural = |a| plain.attributes[&a];
    let (bod, rea) = (
        natural(Attribute::Body) + 3,
        natural(Attribute::Reaction) + 2,
    );
    let str = natural(Attribute::Strength);
    let d = brick.derived(&rules);
    let before = plain.derived(&rules);
    assert_eq!(d.initiative.base, before.initiative.base + 2);
    assert_eq!(d.initiative.dice, 3);
    assert_eq!(d.physical_limit, (str * 2 + bod + rea).div_ceil(3));
    assert_eq!(d.physical_monitor, bod.div_ceil(2) + 8);
    let body = |c: &Character| c.test_pool(&rules, Test::DamageResistance).base();
    assert_eq!(body(&brick) - body(&plain), 3);
    // +4 from all sources at most (GRW p.78).
    assert_eq!(body(&capped) - body(&plain), 4);
    // Karma stays on the natural ratings.
    assert_eq!(
        brick.karma(&rules).attributes,
        capped.karma(&rules).attributes
    );
}

fn effects<'a>(rules: &'a mut Rules, quality: &str) -> &'a mut Vec<Effect> {
    &mut rules
        .qualities
        .iter_mut()
        .find(|q| *q.id == *quality)
        .unwrap()
        .effects
}

#[test]
fn dice_pool_applies_effects() {
    let mut rules = rules();
    let dice = |pool, by, when: Option<&str>| Effect::Dice {
        pool: Some(pool),
        by: Amount::Flat(by),
        when: when.map(str::to_owned),
    };
    effects(&mut rules, "quality/allergy").clear();
    let pistols = || PoolTarget::Skill(SkillRef::Id("skill/pistols".into()));
    effects(&mut rules, "quality/exceptional-attribute").extend([
        dice(pistols(), 2, None),
        dice(PoolTarget::Attribute(Attribute::Agility), 1, None),
        dice(pistols(), 3, Some("in-darkness")),
    ]);
    // Granted by the elf metatype.
    let perception = PoolTarget::Skill(SkillRef::Id("skill/perception".into()));
    effects(&mut rules, "quality/low-light-vision").push(dice(perception, 1, None));
    let kyra = Character::from_toml(PRIORITY).unwrap();
    let pool = |skill: &str, detail: Option<&str>| {
        let detail = detail.map(Picked::listed);
        kyra.dice_pool(&rules, &skill.into(), detail.as_ref())
            .map(|p| (p.base(), p.modifier(), conditional(&p)))
    };
    let darkness = vec![("in-darkness".to_owned(), 3)];
    assert_eq!(pool("skill/pistols", None), Some((12, 3, darkness)));
    assert_eq!(pool("skill/perception", None), Some((11, 1, vec![])));
    // Athletics 2 + Agility 6.
    assert_eq!(pool("skill/gymnastics", None), Some((8, 1, vec![])));
    assert_eq!(pool("skill/archery", None), Some((5, 1, vec![])));
    assert_eq!(
        pool("skill/exotic-ranged-weapon", Some("weapon/grapple-gun")),
        Some((7, 1, vec![]))
    );
    assert_eq!(pool("skill/exotic-ranged-weapon", Some("Bow")), None);
    assert_eq!(pool("skill/arcana", None), None);
    assert_eq!(pool("no-such-skill", None), None);
}

#[test]
fn test_pool_uses_the_formula() {
    let mut rules = rules();
    let dice = |pool| Effect::Dice {
        pool: Some(pool),
        by: Amount::Flat(1),
        when: None,
    };
    effects(&mut rules, "quality/exceptional-attribute").extend([
        dice(PoolTarget::Test(Test::Memory)),
        dice(PoolTarget::Attribute(Attribute::Charisma)),
    ]);
    let kyra = Character::from_toml(PRIORITY).unwrap();
    let pool = |t| {
        let p = kyra.test_pool(&rules, t);
        (p.base(), p.modifier())
    };
    let sum = |t: Test| {
        t.attributes(None, None)
            .iter()
            .map(|a| i32::from(kyra.attribute(&rules, *a)))
            .sum()
    };
    assert_eq!(pool(Test::Composure), (sum(Test::Composure), 1));
    assert_eq!(pool(Test::JudgeIntentions), (sum(Test::JudgeIntentions), 1));
    assert_eq!(pool(Test::Memory), (sum(Test::Memory), 1));
}

#[test]
fn only_the_tests_the_character_makes_are_listed() {
    let rules = rules();
    let mut c = Character::from_toml(PRIORITY).unwrap();
    c.magic = None;
    c.qualities.clear();
    let always = [Test::Composure, Test::JudgeIntentions, Test::Memory];
    assert_eq!(c.attribute_tests(&rules), always);
    assert_eq!(c.drain_tests(&rules), []);
    let pick = "id = \"quality/unsteady-hands\"";
    c.qualities.push(toml::from_str(pick).unwrap());
    assert_eq!(c.attribute_tests(&rules)[3..], [Test::UnsteadyHands]);
    let threshold = |test| c.test_threshold(&rules, test);
    assert_eq!(threshold(Test::UnsteadyHands), Some(4));
    assert_eq!(threshold(Test::Memory), None);
}

#[test]
fn quality_dice() {
    let mut rules = rules();
    effects(&mut rules, "quality/allergy").clear();
    let picks = concat!(
        "\n[[quality]]\nid = \"quality/catlike\"\n",
        "\n[[quality]]\nid = \"quality/natural-athlete\"\n",
        "\n[[quality]]\nid = \"quality/photographic-memory\"\n",
        "\n[[quality]]\nid = \"quality/toughness\"\n",
        "\n[[quality]]\nid = \"quality/guts\"\n",
        "\n[[quality]]\nid = \"quality/magic-resistance\"\nrating = 3\n",
    );
    let brick = Character::from_toml(&format!("{BRICK}{picks}")).unwrap();
    let modifier = |skill: &str| {
        let pool = brick.dice_pool(&rules, &skill.into(), None);
        pool.unwrap().modifier()
    };
    assert_eq!(modifier("skill/sneaking"), 2);
    assert_eq!(modifier("skill/running"), 2);
    assert_eq!(modifier("skill/gymnastics"), 2);
    assert_eq!(modifier("skill/escape-artist"), 0);
    assert_eq!(brick.test_pool(&rules, Test::Memory).modifier(), 2);
    // Body 7 + troll dermal armor 1, Toughness +1.
    let damage = brick.test_pool(&rules, Test::DamageResistance);
    assert_eq!((damage.base(), damage.modifier()), (8, 1));
    let mut situational = situational_of(&brick, &rules);
    situational.sort();
    let expected = [
        ("condition/resisting-fear", 2),
        ("condition/resisting-spells", 3),
    ];
    assert_eq!(situational, expected.map(|(c, n)| (c.to_owned(), n)));

    let dwarf =
        Character::from_toml(&BRICK.replacen("metatype/troll", "metatype/dwarf", 1)).unwrap();
    // Body 7 + Willpower 1, dwarf trait +2.
    let toxin = dwarf.test_pool(&rules, Test::ToxinResistance);
    assert_eq!((toxin.base(), toxin.modifier()), (8, 2));
    let pathogens = [("condition/resisting-pathogens".to_owned(), 2)];
    assert_eq!(situational_of(&dwarf, &rules), pathogens);
}

#[test]
fn conditional_quality_effects() {
    let rules = rules();
    // BRICK has a common, mild allergy.
    let picks = |severity: &str| {
        let picks = "\n[[quality]]\nid = \"quality/juryrigger\"\n\n[[quality]]\nid = \"quality/social-stress\"\n";
        let brick = BRICK.replacen("\"mild\"", &format!("\"{severity}\""), 1);
        Character::from_toml(&format!("{brick}{picks}")).unwrap()
    };
    let exposure = |n| vec![("condition/allergen-exposure".to_owned(), n)];
    let attack = |n| ("condition/allergen-attack".to_owned(), n);

    let mild = picks("mild");
    assert_eq!(
        conditional(&skill_dice(&mild, &rules, "skill/running")),
        exposure(-2)
    );
    assert_eq!(
        conditional(&skill_dice(&mild, &rules, "skill/perception")),
        vec![]
    );
    let surprise = mild.test_pool(&rules, Test::Surprise);
    assert_eq!(conditional(&surprise), exposure(-2));
    // Agility 1 + Body 7.
    assert_eq!(mild.test_pool(&rules, Test::UnsteadyHands).base(), 8);
    assert_eq!(situational_of(&mild, &rules), vec![]);
    for test in [Test::DamageResistance, Test::ToxinResistance] {
        let mut dice = conditional(&mild.test_pool(&rules, test));
        dice.sort();
        assert_eq!(dice, [attack(-1), exposure(-2).remove(0)], "{test:?}");
    }
    let armorer = skill_dice(&mild, &rules, "skill/armorer");
    let juryrigging = Some("condition/juryrigging".to_owned());
    assert_eq!(
        conditional(&armorer),
        vec![("condition/juryrigging".to_owned(), 2)]
    );
    assert_eq!(of(&armorer, BonusKind::Threshold), vec![(juryrigging, -1)]);
    assert_eq!(
        of(
            &skill_dice(&mild, &rules, "skill/leadership"),
            BonusKind::Glitch
        ),
        vec![(None, -1)]
    );
    assert_eq!(
        of(
            &skill_dice(&mild, &rules, "skill/negotiation"),
            BonusKind::Glitch
        ),
        vec![]
    );

    let severe = picks("severe");
    assert_eq!(
        conditional(&skill_dice(&severe, &rules, "skill/running")),
        vec![]
    );
    assert_eq!(situational_of(&severe, &rules), exposure(-4));
    let toxin = severe.test_pool(&rules, Test::ToxinResistance);
    assert_eq!(conditional(&toxin), vec![attack(-3)]);
}

#[test]
fn karma_part_dice() {
    let mut rules = rules();
    effects(&mut rules, "quality/allergy").clear();
    let brick = |resists: &str, category: &str| {
        let picks = format!(
            "\n[[quality]]\nid = \"quality/resistance-to-pathogens-toxins\"\n\
             parts = {{ resists = \"{resists}\" }}\n\
             \n[[quality]]\nid = \"quality/home-ground\"\nparts = {{ category = \"{category}\" }}\ndetail = {{ custom = \"Redmond\" }}\n"
        );
        Character::from_toml(&format!("{BRICK}{picks}")).unwrap()
    };
    let toxin = |c: &Character| c.test_pool(&rules, Test::ToxinResistance).modifier();
    let situational = |c: &Character| {
        let mut dice = situational_of(c, &rules);
        dice.sort();
        dice
    };
    let dice = |pairs: &[(&str, i32)]| -> Vec<(String, i32)> {
        pairs.iter().map(|&(c, n)| (c.to_owned(), n)).collect()
    };

    let both = brick("both", "the-transporter");
    assert_eq!(toxin(&both), 1);
    let expected = dice(&[
        ("condition/chasing-on-home-ground", 2),
        ("condition/resisting-pathogens", 1),
    ]);
    assert_eq!(situational(&both), expected);
    let sneaking = both
        .dice_pool(&rules, &SkillId::new("skill/sneaking"), None)
        .unwrap();
    assert_eq!(
        conditional(&sneaking),
        dice(&[("condition/evading-on-home-ground", 2)])
    );

    let known = brick("both", "you-know-a-guy");
    let talks = known
        .dice_pool(&rules, &SkillId::new("skill/negotiation"), None)
        .unwrap();
    let limit = talks.bonuses.iter().find(|b| b.kind == BonusKind::Limit);
    assert_eq!(
        limit.map(|b| (b.when, b.by)),
        Some((Some("condition/negotiating-on-home-ground"), 2))
    );

    let toxins = brick("toxins", "astral-acclimation");
    assert_eq!(toxin(&toxins), 1);
    assert_eq!(situational(&toxins), vec![]);
    assert_eq!(toxin(&brick("pathogens", "digital-turf")), 0);
}

#[test]
fn first_impression_and_combat_paralysis() {
    let mut rules = rules();
    effects(&mut rules, "quality/allergy").clear();
    let brick =
        |id: &str| Character::from_toml(&format!("{BRICK}\n[[quality]]\nid = \"{id}\"\n")).unwrap();

    let first = brick("quality/first-impression");
    let etiquette = first
        .dice_pool(&rules, &SkillId::new("skill/etiquette"), None)
        .unwrap();
    assert_eq!(etiquette.modifier(), 0);
    assert_eq!(
        conditional(&etiquette),
        vec![("condition/first-meeting".to_owned(), 2)]
    );

    let frozen = brick("quality/combat-paralysis");
    let plain = Character::from_toml(BRICK).unwrap();
    let surprise = plain.test_pool(&rules, Test::Surprise);
    assert_eq!(
        frozen.test_pool(&rules, Test::Surprise).modifier(),
        surprise.modifier() - 3
    );
    let composure = frozen.test_pool(&rules, Test::Composure);
    assert_eq!(composure.modifier(), 0);
    assert_eq!(
        of(&composure, BonusKind::Threshold),
        vec![(Some("condition/in-combat".to_owned()), 1)]
    );
}

#[test]
fn derived_applies_quality_stats() {
    let rules = rules();
    let brick = Character::from_toml(BRICK).unwrap();
    let plain = brick.derived(&rules);
    // Troll traits; High Pain Tolerance 2.
    assert_eq!((plain.reach, plain.armor), (1, 1));
    assert_eq!((plain.wound_interval, plain.wound_boxes_ignored), (3, 2));
    let picks = concat!(
        "\n[[quality]]\nid = \"quality/will-to-live\"\nrating = 2\n",
        "\n[[quality]]\nid = \"quality/low-pain-tolerance\"\n",
        "\n[[quality]]\nid = \"quality/natural-hardening\"\n",
    );
    let d = Character::from_toml(&format!("{BRICK}{picks}"))
        .unwrap()
        .derived(&rules);
    assert_eq!(d.overflow, plain.overflow + 2);
    assert_eq!((d.wound_interval, d.wound_boxes_ignored), (2, 2));
    assert_eq!(d.biofeedback_filtering, 1);
}

#[test]
fn supernatural_toughness_adds_boxes() {
    let rules = rules();
    let adept = |powers: &str| {
        let magic = format!("type = \"magic-type/adept\"\npower = [{powers}]");
        let text = magical(BRICK, &magic, "magic = 3\n");
        Character::from_toml(&text).unwrap().derived(&rules)
    };
    let (plain, tough) = (
        adept(""),
        adept(r#"{ id = "adept-power/supernatural-toughness", level = 2 }"#),
    );
    assert_eq!(tough.physical_monitor, plain.physical_monitor + 2);
    assert_eq!(tough.stun_monitor, plain.stun_monitor + 2);
}

#[test]
fn focused_concentration_sustains_up_to_its_rating() {
    let rules = rules();
    let text = "\n[[quality]]\nid = \"quality/focused-concentration\"\nrating = 3\n";
    let mage = magical(BRICK, "type = \"magic-type/magician\"", "magic = 1\n") + text;
    let d = Character::from_toml(&mage).unwrap().derived(&rules);
    assert_eq!(d.sustain_free, 3);
}

#[test]
fn notoriety_and_chosen_limits() {
    let rules = rules();
    let with = |picks: &str| Character::from_toml(&format!("{BRICK}{picks}")).unwrap();
    let plain = with("").derived(&rules);
    assert_eq!(plain.notoriety, 0);
    let picks = concat!(
        "\n[[quality]]\nid = \"quality/bad-rep\"\n",
        "\n[[quality]]\nid = \"quality/lucky\"\n",
        "\n[[quality]]\nid = \"quality/sinner-layered\"\nparts = { sin = \"criminal\" }\ndetail = { custom = \"UCAS\" }\n",
        "\n[[quality]]\nid = \"quality/indomitable\"\nrating = 3\nlimits = { physical = 2, social = 1 }\n",
    );
    let character = with(picks);
    assert_eq!(character.check(&rules).texts(), Vec::<String>::new());
    let d = character.derived(&rules);
    assert_eq!(d.notoriety, 3);
    assert_eq!(
        (d.physical_limit, d.mental_limit, d.social_limit),
        (
            plain.physical_limit + 2,
            plain.mental_limit,
            plain.social_limit + 1
        )
    );
    let national = with(&picks.replace("criminal", "national")).derived(&rules);
    assert_eq!(national.notoriety, 2);
    // Positive qualities never take it below 0.
    let bland = with("\n[[quality]]\nid = \"quality/blandness\"\n").derived(&rules);
    assert_eq!(bland.notoriety, 0);

    let errors = with(&picks.replace("social = 1", "social = 0"))
        .check(&rules)
        .texts();
    assert!(
        errors
            .iter()
            .any(|e| e.contains("`limits` must add up to the rating"))
    );
    let errors = with("\n[[quality]]\nid = \"quality/lucky\"\nlimits = { mental = 1 }\n")
        .check(&rules)
        .texts();
    assert!(errors.iter().any(|e| e.contains("takes no limits")));
}

#[test]
fn chosen_skill_qualities() {
    let rules = rules();
    let with = |edits: &[(&str, &str)], picks: &str| {
        let mut text = PRIORITY.to_owned();
        for (from, to) in edits {
            assert!(text.contains(from), "no `{from}` in the fixture");
            text = text.replacen(from, to, 1);
        }
        Character::from_toml(&format!("{text}{picks}")).unwrap()
    };
    let quality = |id: &str, pick: &str| format!("\n[[quality]]\nid = \"{id}\"\n{pick}\n");
    let above = |c: &Character| -> Vec<String> {
        let report = c.creation_report(&rules);
        report
            .errors
            .texts()
            .into_iter()
            .filter(|e| e.contains("above"))
            .collect()
    };

    // Aptitude: 7 for the named skill only, active or knowledge.
    let pistols_7 = [("rating = 6", "rating = 7")];
    let japanese_7 = [(
        "kind = \"language\"\nrating = 6",
        "kind = \"language\"\nrating = 7",
    )];
    let c = with(
        &pistols_7,
        &quality("quality/aptitude", "skill = \"skill/pistols\""),
    );
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(above(&c), Vec::<String>::new());
    let c = with(
        &japanese_7,
        &quality(
            "quality/aptitude",
            "knowledge = \"knowledge-skill/japanese\"",
        ),
    );
    assert_eq!(above(&c), Vec::<String>::new());
    let c = with(
        &japanese_7,
        &quality("quality/aptitude", "skill = \"skill/pistols\""),
    );
    assert_eq!(above(&c), ["knowledge `Japanese`: above 6"]);
    let grapple = quality(
        "quality/aptitude",
        "skill = \"skill/exotic-ranged-weapon\"\ndetail = \"weapon/grapple-gun\"",
    );
    let c = with(&[], &grapple);
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    let max = |detail: Picked| {
        let key = SkillKey::Active(&SkillId::new("skill/exotic-ranged-weapon"), Some(&detail));
        c.skill_max(&rules, key)
    };
    assert_eq!(max(Picked::listed("weapon/grapple-gun")), 7);
    assert_eq!(max(Picked::custom("Grapple gun")), 6);

    // Loss of Confidence: -2 dice on the named skill, rated 4 or more.
    let plain = with(&[], "");
    let plain = skill_dice(&plain, &rules, "skill/perception");
    let c = with(
        &[],
        &quality("quality/loss-of-confidence", "skill = \"skill/perception\""),
    );
    let pool = c
        .dice_pool(&rules, &SkillId::new("skill/perception"), None)
        .unwrap();
    assert_eq!(pool.modifier(), plain.modifier() - 2);
    // Its specializations don't count either, those of other skills do.
    let special = |c: &Character, skill: &str| {
        let mut c = c.clone();
        for pick in &mut c.skills {
            pick.custom_specializations = vec!["Own".into()];
        }
        let pool = c.dice_pool(&rules, &skill.into(), None).unwrap();
        let mut scopes = pool.bonuses.iter().map(|b| b.scope);
        scopes.any(|scope| matches!(scope, Scope::Specialization { .. }))
    };
    assert!(special(&with(&[], ""), "skill/perception"));
    assert!(!special(&c, "skill/perception"));
    assert!(special(&c, "skill/pistols"));
    let pistols = |c: &Character| {
        c.dice_pool(&rules, &SkillId::new("skill/pistols"), None)
            .unwrap()
            .modifier()
    };
    assert_eq!(pistols(&c), pistols(&with(&[], "")));
    let low = |c: &Character| {
        let report = c.creation_report(&rules);
        report
            .errors
            .texts()
            .into_iter()
            .any(|e| e.contains("skill rated below 4"))
    };
    assert!(!low(&c));
    assert!(!low(&with(
        &[],
        &quality(
            "quality/loss-of-confidence",
            "knowledge = { custom = \"Seattle gangs\" }"
        )
    )));
    let c = with(
        &[],
        &quality(
            "quality/loss-of-confidence",
            "knowledge = \"knowledge-skill/english\"",
        ),
    );
    assert!(low(&c));
    let grapple = grapple.replace("quality/aptitude", "quality/loss-of-confidence");
    assert!(low(&with(&[], &grapple)));

    let errors = |pick: &str| with(&[], pick).check(&rules).texts();
    let cases = [
        (quality("quality/aptitude", ""), "needs a skill"),
        (
            quality("quality/lucky", "skill = \"skill/pistols\""),
            "takes no skill",
        ),
        (
            quality("quality/aptitude", "skill = \"juggling\""),
            "unknown skill `juggling`",
        ),
        (
            quality("quality/aptitude", "skill = \"skill/exotic-ranged-weapon\""),
            "needs a detail",
        ),
        (
            quality(
                "quality/aptitude",
                "skill = \"skill/pistols\"\ndetail = { custom = \"Hold-outs\" }",
            ),
            "takes no detail",
        ),
        (
            quality("quality/aptitude", "knowledge = { custom = \"Klingon\" }"),
            "no knowledge skill `Klingon`",
        ),
        (
            quality(
                "quality/aptitude",
                "skill = \"skill/pistols\"\nknowledge = \"knowledge-skill/japanese\"",
            ),
            "names both a skill and a knowledge skill",
        ),
    ];
    for (pick, message) in cases {
        let errors = errors(&pick);
        assert!(
            errors.iter().any(|e| e.contains(message)),
            "no `{message}` in {errors:#?}"
        );
    }
}

#[test]
fn matrix_action_qualities() {
    let rules = rules();
    let brick = |picks: &str| Character::from_toml(&format!("{BRICK}{picks}")).unwrap();
    let quality = |id: &str, pick: &str| format!("\n[[quality]]\nid = \"{id}\"\n{pick}\n");
    let slinger = |id: &str| quality(id, "matrix-action = \"matrix-action/brute-force\"");
    let pool = |c: &Character, action| {
        let pool = c.matrix_pool(&rules, action).unwrap();
        (pool.base(), pool.modifier())
    };

    // The test's attribute replaces the skill's linked one (Control Device: Intuition).
    let plain = brick("");
    let attribute = |a| i32::from(plain.attributes[&a]);
    let decker = brick("\n[[skill]]\nid = \"skill/electronic-warfare\"\nrating = 1\n");
    let ew = decker
        .dice_pool(&rules, &SkillId::new("skill/electronic-warfare"), None)
        .unwrap();
    assert_eq!(
        pool(&decker, "matrix-action/control-device").0 - ew.base(),
        attribute(Attribute::Intuition) - attribute(Attribute::Logic)
    );

    // Codeslinger and Codeblock: +2 / -2 on the named action only.
    for (id, by) in [("quality/codeslinger", 2), ("quality/codeblock", -2)] {
        let c = brick(&slinger(id));
        assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
        assert_eq!(pool(&c, "matrix-action/brute-force").1, by);
        assert_eq!(pool(&c, "matrix-action/crash-program").1, 0);
        assert_eq!(
            skill_dice(&c, &rules, "skill/cybercombat").total(),
            skill_dice(&plain, &rules, "skill/cybercombat").total()
        );
    }

    let errors = |pick: &str| brick(pick).check(&rules).texts();
    let cases = [
        (quality("quality/codeslinger", ""), "needs a Matrix action"),
        (slinger("quality/lucky"), "takes no Matrix action"),
        (
            quality("quality/codeslinger", "matrix-action = \"juggling\""),
            "unknown Matrix action `juggling`",
        ),
        (
            quality(
                "quality/codeblock",
                "matrix-action = \"matrix-action/change-icon\"",
            ),
            "Matrix action `matrix-action/change-icon` has no test",
        ),
    ];
    for (pick, error) in cases {
        let errors = errors(&pick);
        assert!(errors.iter().any(|e| e.ends_with(error)), "{errors:?}");
    }

    // Ruling (user): only a character with Resonance erases Matrix signatures.
    let erase = quality(
        "quality/codeslinger",
        "matrix-action = \"matrix-action/erase-matrix-signature\"",
    );
    let c = brick(&erase);
    assert_eq!(
        c.matrix_pool(&rules, "matrix-action/erase-matrix-signature"),
        None
    );
    assert!(
        c.creation_report(&rules).errors.texts().contains(
            &"matrix action `matrix-action/erase-matrix-signature`: not available to mundanes"
                .to_owned()
        )
    );
    let techno = magical(
        BRICK,
        "type = \"magic-type/technomancer\"",
        "resonance = 3\n",
    );
    let c = Character::from_toml(&format!("{techno}{erase}")).unwrap();
    assert_eq!(pool(&c, "matrix-action/erase-matrix-signature").1, 2);
    assert!(
        !c.creation_report(&rules)
            .errors
            .texts()
            .iter()
            .any(|e| e.starts_with("matrix action"))
    );
}

/// Mega Pulse, Core p.108; Resonance left out.
#[test]
fn derived_matches_core_sample() {
    let character = Character::from_toml(
        r#"name = "Mega Pulse"
metatype = "metatype/human"

[creation]
method = "point-buy"

[attributes]
body = 3
agility = 2
reaction = 2
strength = 3
willpower = 3
logic = 4
intuition = 4
charisma = 3
edge = 3
"#,
    )
    .unwrap();
    assert_eq!(
        character.derived(&rules()),
        Derived {
            initiative: Initiative { base: 6, dice: 1 },
            astral_initiative: None,
            physical_limit: 4,
            mental_limit: 5,
            social_limit: 5,
            unlisted_limits: 0,
            physical_monitor: 10,
            stun_monitor: 10,
            overflow: 3,
            lift: 45,
            carry: 30,
            walk: 4,
            run: 8,
            sprint_per_hit: 2,
            swim: 3,
            swim_per_hit: 1,
            armor: 0,
            hardened_armor: 0,
            hardened_mystic_armor: 0,
            reach: 0,
            biofeedback_filtering: 0,
            wound_interval: 3,
            wound_boxes_ignored: 0,
            wound_boxes_shared: 0,
            no_wound_modifiers: false,
            street_cred: 0,
            notoriety: 0,
            public_awareness: 0,
            sustain_free: 0,
        }
    );
    let test = |t| character.test_pool(&rules(), t).base();
    assert_eq!(
        [Test::Composure, Test::JudgeIntentions, Test::Memory].map(test),
        [6, 7, 7]
    );
}

#[test]
fn drain_uses_the_tradition() {
    let rules = rules();
    let drain = |tradition: &str| {
        let magic = format!("type = \"magic-type/magician\"\n{tradition}");
        let kyra = Character::from_toml(&magical(PRIORITY, &magic, "magic = 1\n")).unwrap();
        let a = |a| i32::from(kyra.attribute(&rules, a));
        let pool = kyra.test_pool(&rules, Test::Drain).base();
        (
            pool,
            a(Attribute::Willpower),
            a(Attribute::Logic),
            a(Attribute::Charisma),
        )
    };
    let (pool, willpower, logic, _) = drain("tradition = \"tradition/hermetic\"");
    assert_eq!(pool, willpower + logic);
    let (pool, willpower, _, charisma) = drain("tradition = \"tradition/shamanic\"");
    assert_eq!(pool, willpower + charisma);
    assert_eq!(drain("").0, 0);
}

#[test]
fn adept_drain_is_body_and_willpower() {
    let rules = rules();
    let kyra = Character::from_toml(PRIORITY).unwrap();
    let a = |a| i32::from(kyra.attribute(&rules, a));
    assert_eq!(
        kyra.test_pool(&rules, Test::AdeptDrain).base(),
        a(Attribute::Body) + a(Attribute::Willpower)
    );
}

#[test]
fn powers_with_tests_of_their_own() {
    let rules = rules();
    let adept = |powers: &str| {
        let magic = format!("type = \"magic-type/adept\"\npower = [{powers}]");
        Character::from_toml(&magical(BRICK, &magic, "magic = 4\n")).unwrap()
    };
    let boosts = [
        (Attribute::Agility, "agility", 2),
        (Attribute::Strength, "strength", 1),
    ];
    let powers = boosts.map(|(_, id, level)| {
        format!("{{ id = \"adept-power/attribute-boost\", attribute = \"{id}\", level = {level} }}")
    });
    let c = adept(&format!(
        "{}, {{ id = \"adept-power/wall-running\" }}, {{ id = \"adept-power/adrenaline-boost\", level = 3 }}",
        powers.join(", ")
    ));
    let own = [Test::WallRunning].into_iter();
    let own: Vec<_> = own
        .chain(boosts.map(|(a, ..)| Test::AttributeBoost(a)))
        .collect();
    assert!(c.attribute_tests(&rules).ends_with(&own));
    let magic = c.attribute(&rules, Attribute::Magic);
    for (attribute, _, level) in boosts {
        let pool = c.test_pool(&rules, Test::AttributeBoost(attribute));
        assert_eq!(pool.base(), i32::from(magic) + level);
    }
    let running = c
        .dice_pool(&rules, &SkillId::new("skill/running"), None)
        .unwrap();
    assert_eq!(c.test_pool(&rules, Test::WallRunning), running);
    assert_eq!(c.test_limit(&rules, Test::WallRunning), Some(magic));
    assert_eq!(c.test_limit(&rules, Test::Memory), None);
    // For one Combat Turn, so not in Initiative.
    assert_eq!(c.stat_value(&rules, Stat::InitiativeBoost).total(), 6);
    let plain = adept("");
    assert_eq!(
        c.initiative(&rules).total(),
        plain.initiative(&rules).total()
    );
    assert!(!plain.attribute_tests(&rules).contains(&Test::WallRunning));
}

#[test]
fn scorched_and_friends_from_the_home_ground() {
    let rules = rules();
    let with = |pick: &str| {
        let mut c = Character::from_toml(PRIORITY).unwrap();
        c.qualities = vec![toml::from_str(pick).unwrap()];
        c
    };
    let scorched =
        |effect: &str| with(&format!("id = \"quality/scorched\"\ndetail = \"{effect}\""));
    let threshold = |c: &Character| {
        let pool = c.test_pool(&rules, Test::Memory);
        let harder = pool.bonuses.iter();
        let harder = harder.filter(|b| b.kind == BonusKind::Threshold);
        harder
            .map(|b| (b.when.map(str::to_owned), b.by))
            .collect::<Vec<_>>()
    };
    let situational = |c: &Character| {
        let dice = c.situational_dice(&rules);
        dice.iter()
            .map(|b| (b.when.map(str::to_owned), b.by))
            .collect::<Vec<_>>()
    };
    let forgetful = scorched("long-term-memory");
    let after = Some("condition/after-meeting-scorching-ic".to_owned());
    assert_eq!(threshold(&forgetful), [(after, 1)]);
    assert_eq!(situational(&forgetful), []);
    let migraines = scorched("migraines");
    assert_eq!(threshold(&migraines), []);
    let lasts = Some("condition/scorched-migraines".to_owned());
    assert_eq!(situational(&migraines), [(lasts, -2)]);
    assert!(migraines.attribute_tests(&rules).contains(&Test::Scorched));
    assert_eq!(migraines.test_threshold(&rules, Test::Scorched), Some(4));

    let friends = |category: &str| {
        let c = with(&format!(
            "id = \"quality/home-ground\"\nparts.category = \"{category}\"\ndetail = {{ custom = \"Redmond\" }}"
        ));
        let pool = c
            .dice_pool(&rules, &SkillId::new("skill/etiquette"), None)
            .unwrap();
        let friendly = Some("condition/dealing-with-home-ground-people");
        let mut dice = pool.bonuses.iter().filter(|b| b.when == friendly);
        dice.next().map(|b| b.by)
    };
    assert_eq!(friends("you-know-a-guy"), Some(2));
    assert_eq!(friends("on-the-lam"), None);
}

#[test]
fn spirit_qualities() {
    let rules = rules();
    let skills: String = ["skill/summoning", "skill/binding", "skill/banishing"]
        .map(|id| format!("\n[[skill]]\nid = \"{id}\"\nrating = 1\n"))
        .concat();
    let magician = magical(
        BRICK,
        "type = \"magic-type/magician\"\ntradition = \"tradition/hermetic\"",
        "magic = 1\n",
    );
    let quality = |id: &str, pick: &str| format!("\n[[quality]]\nid = \"{id}\"\n{pick}\n");
    let fire = |id: &str| quality(id, "spirit = \"spirit/fire\"");
    let mage = |picks: &str| Character::from_toml(&format!("{magician}{skills}{picks}")).unwrap();
    let plain = mage("");
    fn against<'a>(c: &'a Character, rules: &'a Rules, skill: &str, spirit: &str) -> DicePool<'a> {
        c.spirit_pool(rules, &skill.into(), spirit).unwrap()
    }

    // Affinity: +1 Binding and +1 service against the type only.
    let affinity = mage(&fire("quality/spirit-affinity"));
    assert_eq!(affinity.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(
        against(&affinity, &rules, "skill/binding", "spirit/fire").modifier(),
        1
    );
    assert_eq!(
        against(&affinity, &rules, "skill/binding", "spirit/air"),
        against(&plain, &rules, "skill/binding", "spirit/air")
    );
    assert_eq!(
        against(&affinity, &rules, "skill/summoning", "spirit/fire").modifier(),
        0
    );
    // The skill alone names it without counting it.
    let binding = skill_dice(&affinity, &rules, "skill/binding");
    assert_eq!(
        binding.total(),
        skill_dice(&plain, &rules, "skill/binding").total()
    );
    assert_eq!(binding.bonuses.len(), 1);
    assert_eq!(binding.bonuses[0].scope, Scope::Spirit("spirit/fire"));
    assert_eq!(skill_dice(&affinity, &rules, "skill/summoning").bonuses, []);
    assert_eq!(affinity.spirit_services(&rules, "spirit/fire"), 1);
    assert_eq!(affinity.spirit_services(&rules, "spirit/air"), 0);

    // Bane: -2 to summon and bind, the spirit +2 to resist banishing.
    let bane = mage(&fire("quality/spirit-bane"));
    assert_eq!(bane.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(
        against(&bane, &rules, "skill/summoning", "spirit/fire").modifier(),
        -2
    );
    assert_eq!(
        against(&bane, &rules, "skill/binding", "spirit/fire").modifier(),
        -2
    );
    let banishing = against(&bane, &rules, "skill/banishing", "spirit/fire");
    assert_eq!(
        (banishing.modifier(), of(&banishing, BonusKind::Opposed)),
        (0, vec![(None, 2)])
    );
    assert_eq!(
        of(
            &against(&bane, &rules, "skill/banishing", "spirit/air"),
            BonusKind::Opposed
        ),
        []
    );
    assert_eq!(bane.spirit_services(&rules, "spirit/fire"), 0);

    let errors = |pick: &str| mage(pick).check(&rules).texts();
    let cases = [
        (
            quality("quality/spirit-affinity", ""),
            "needs a spirit type",
        ),
        (
            quality("quality/lucky", "spirit = \"spirit/fire\""),
            "takes no spirit type",
        ),
        (
            quality("quality/spirit-bane", "spirit = \"watcher\""),
            "unknown spirit type `watcher`",
        ),
    ];
    for (pick, error) in cases {
        let errors = errors(&pick);
        assert!(errors.iter().any(|e| e.ends_with(error)), "{errors:?}");
    }

    // Ruling (user, Q5): both qualities only on different types.
    let same = "spirit affinity and spirit bane: both on spirit type `spirit/fire`".to_owned();
    let both = |bane: &str| {
        let picks = format!(
            "{}{}",
            fire("quality/spirit-affinity"),
            quality("quality/spirit-bane", bane)
        );
        mage(&picks)
            .creation_report(&rules)
            .errors
            .texts()
            .contains(&same)
    };
    assert!(both("spirit = \"spirit/fire\""));
    assert!(!both("spirit = \"spirit/water\""));
}

#[test]
fn mentor_adept_powers() {
    let rules = rules();
    let adept = |kind: &str, mentor: &str, powers: &str| {
        let magic = format!("type = \"{kind}\"\npower = [{powers}]");
        let text = magical(BRICK, &magic, "magic = 3\n");
        let pick =
            format!("\n[[quality]]\nid = \"quality/mentor-spirit\"\nmentor = \"{mentor}\"\n");
        Character::from_toml(&format!("{text}{pick}")).unwrap()
    };
    let free = r#"{ id = "adept-power/rapid-healing", level = 1, mentor = true }"#;
    let fine = |c: &Character| assert_eq!(c.check(&rules).texts(), Vec::<String>::new());

    // Free levels cost no Power Points and stack with bought ones (ruling Q8).
    let bear = adept("magic-type/adept", "mentor/bear", free);
    fine(&bear);
    assert_eq!(bear.power_points(&rules), (0.0, 3.0));
    let report = bear.creation_report(&rules);
    assert!(
        !report
            .warnings
            .texts()
            .iter()
            .any(|w| w.starts_with("free power"))
    );
    let stacked = adept(
        "magic-type/adept",
        "mentor/bear",
        &format!(r#"{free}, {{ id = "adept-power/rapid-healing", level = 2 }}"#),
    );
    fine(&stacked);
    assert_eq!(stacked.power_points(&rules), (1.0, 3.0));
    let bought = &stacked.magic.as_ref().unwrap().powers[1];
    assert_eq!(stacked.stacked_level(bought), 3);
    assert_eq!(stacked.power_level_max(&rules, bought), 2);
    let over = adept(
        "magic-type/adept",
        "mentor/bear",
        &format!(r#"{free}, {{ id = "adept-power/rapid-healing", level = 3 }}"#),
    );
    let errors = over.creation_report(&rules).errors.texts();
    let capped = "power `adept-power/rapid-healing`: level 4, at most Magic 3".to_owned();
    assert_eq!(
        errors.iter().filter(|e| **e == capped).count(),
        1,
        "{errors:?}"
    );
    // Mystic adepts on the adept side get them too, without bought Power Points.
    let mystic = adept(
        "magic-type/mystic-adept\"\ntradition = \"tradition/hermetic",
        "mentor/bear\"\nside = \"adept",
        free,
    );
    fine(&mystic);
    assert_eq!(mystic.power_points(&rules).0, 0.0);
    // Unpicked free power: a warning.
    let report = adept("magic-type/adept", "mentor/bear", "").creation_report(&rules);
    assert!(
        report
            .warnings
            .texts()
            .contains(&"free power `adept-power/rapid-healing` not picked".to_owned()),
        "{:?}",
        report.warnings.texts()
    );
    let report = adept("magic-type/adept", "mentor/raven", "").creation_report(&rules);
    let either =
        "free power `adept-power/traceless-walk` or `adept-power/voice-control` not picked";
    assert!(report.warnings.texts().contains(&either.to_owned()));

    for (mentor, powers) in [
        (
            "mentor/dog",
            r#"{ id = "adept-power/improved-sense", detail = { custom = "smell" }, mentor = true }, { id = "adept-power/improved-sense", detail = { custom = "hearing" }, mentor = true }"#,
        ),
        (
            "mentor/raven",
            r#"{ id = "adept-power/traceless-walk", mentor = true }"#,
        ),
        (
            "mentor/raven",
            r#"{ id = "adept-power/voice-control", level = 1, mentor = true }"#,
        ),
        (
            "mentor/fire-bringer\"\nskill = \"skill/artisan",
            r#"{ id = "adept-power/improved-ability", skill = "skill/sneaking", level = 1, mentor = true }"#,
        ),
        (
            "mentor/sea",
            r#"{ id = "adept-power/improved-ability", skill = "skill/swimming", level = 1, mentor = true }"#,
        ),
        (
            "mentor/seducer",
            r#"{ id = "adept-power/improved-ability", skill = "skill/con", level = 1, mentor = true }"#,
        ),
        (
            "mentor/wise-warrior\"\nskill = \"skill/leadership",
            r#"{ id = "adept-power/improved-ability", skill = "skill/pistols", level = 1, mentor = true }"#,
        ),
        (
            "mentor/wolf",
            r#"{ id = "adept-power/attribute-boost", attribute = "agility", level = 2, mentor = true }"#,
        ),
    ] {
        let c = adept("magic-type/adept", mentor, powers);
        assert_eq!(
            c.check(&rules).texts(),
            Vec::<String>::new(),
            "{mentor}: {powers}"
        );
        assert!(
            !c.creation_report(&rules)
                .warnings
                .texts()
                .iter()
                .any(|w| w.starts_with("free power"))
        );
    }

    let not_free = "not a free power of the mentor or tradition";
    for (kind, mentor, powers, error) in [
        (
            "magic-type/adept",
            "mentor/bear",
            r#"{ id = "adept-power/rapid-healing", level = 2, mentor = true }"#,
            not_free,
        ),
        (
            "magic-type/adept",
            "mentor/bear",
            r#"{ id = "adept-power/combat-sense", level = 1, mentor = true }"#,
            not_free,
        ),
        (
            "magic-type/magician\"\ntradition = \"tradition/hermetic",
            "mentor/bear",
            free,
            not_free,
        ),
        (
            "magic-type/adept",
            "mentor/bear",
            &format!("{free}, {free}"),
            not_free,
        ),
        (
            "magic-type/adept",
            "mentor/fire-bringer\"\nskill = \"skill/artisan",
            r#"{ id = "adept-power/improved-ability", skill = "skill/pistols", level = 1, mentor = true }"#,
            not_free,
        ),
        (
            "magic-type/adept",
            "mentor/sea",
            r#"{ id = "adept-power/improved-ability", skill = "skill/sneaking", level = 1, mentor = true }"#,
            not_free,
        ),
        (
            "magic-type/adept",
            "mentor/wolf",
            r#"{ id = "adept-power/attribute-boost", attribute = "strength", level = 2, mentor = true }"#,
            not_free,
        ),
        // Ruling Q4: two different senses.
        (
            "magic-type/adept",
            "mentor/dog",
            r#"{ id = "adept-power/improved-sense", detail = { custom = "smell" }, mentor = true }, { id = "adept-power/improved-sense", detail = { custom = "smell" }, mentor = true }"#,
            "listed twice",
        ),
        // Bought once: nothing to stack.
        (
            "magic-type/adept",
            "mentor/shark",
            r#"{ id = "adept-power/killing-hands", mentor = true }, { id = "adept-power/killing-hands" }"#,
            "listed twice",
        ),
    ] {
        let errors = adept(kind, mentor, powers).check(&rules).texts();
        assert!(
            errors.iter().any(|e| e.ends_with(error)),
            "{mentor} {powers}: {errors:?}"
        );
    }
}

#[test]
fn tradition_effects() {
    let rules = rules();
    let skills: String = ["skill/spellcasting", "skill/summoning"]
        .map(|id| format!("\n[[skill]]\nid = \"{id}\"\nrating = 1\n"))
        .concat();
    let magician = |tradition: &str| {
        let magic = format!("type = \"magic-type/magician\"\ntradition = \"{tradition}\"");
        let text = magical(BRICK, &magic, "magic = 1\n");
        Character::from_toml(&format!("{text}{skills}")).unwrap()
    };
    let summon = |c: &Character, t| {
        c.spirit_pool(&rules, &SkillId::new("skill/summoning"), t)
            .unwrap()
            .modifier()
    };
    let spell = |c: &Character, category| {
        c.spell_pool(&rules, &SkillId::new("skill/spellcasting"), category)
            .unwrap()
            .modifier()
    };

    let ancestor = magician("tradition/shamanic-ancestor");
    assert_eq!(
        (
            summon(&ancestor, "spirit/man"),
            summon(&ancestor, "spirit/beasts")
        ),
        (2, -2)
    );
    // Also a type outside the tradition's list.
    assert_eq!(summon(&ancestor, "spirit/guardian"), -2);
    let summoning = ancestor
        .dice_pool(&rules, &SkillId::new("skill/summoning"), None)
        .unwrap();
    assert_eq!(summoning.modifier(), 0);
    let missionist = magician("tradition/missionist");
    assert_eq!(spell(&missionist, SpellCategory::Health), 2);
    assert_eq!(spell(&missionist, SpellCategory::Combat), -2);
    let elder = magician("tradition/elder-god");
    assert_eq!(elder.test_pool(&rules, Test::Drain).modifier(), -2);
    let hermetic = magician("tradition/hermetic");
    assert_eq!(summon(&hermetic, "spirit/man"), 0);
    assert_eq!(hermetic.test_pool(&rules, Test::Drain).modifier(), 0);
}

#[test]
fn tradition_free_qualities() {
    let rules = rules();
    let character = |kind: &str, tradition: &str, rest: &str| {
        let magic = format!("type = \"{kind}\"\ntradition = \"{tradition}\"");
        let text = magical(BRICK, &magic, "magic = 5\n");
        Character::from_toml(&format!("{text}\n{rest}")).unwrap()
    };
    let quality = |id: &str| format!("[[quality]]\nid = \"{id}\"\n");
    let skill = |id: &str| format!("[[skill]]\nid = \"{id}\"\nrating = 6\n");
    let costs = |c: &Character| {
        let karma = c.karma(&rules);
        // Less Brick's own.
        (karma.positive_qualities - 14, karma.negative_qualities - 10)
    };
    let warnings = |c: &Character| -> Vec<String> {
        let warnings = c.creation_report(&rules).warnings.texts().into_iter();
        warnings.filter(|w| w.starts_with("tradition:")).collect()
    };
    let unpicked = |id: &str| [format!("tradition: free quality `{id}` not picked")];

    // Free once the requirements are met, and only for the tradition's followers.
    let vexcraft = quality("quality/vexcraft");
    let trained = skill("skill/disenchanting") + &vexcraft;
    let westphalian = "tradition/christian-theurgy-westphalian";
    assert_eq!(
        costs(&character("magic-type/magician", westphalian, &trained)),
        (0, 0)
    );
    assert_eq!(
        costs(&character(
            "magic-type/magician",
            "tradition/hermetic",
            &trained
        )),
        (7, 0)
    );
    let unmet = "quality `quality/vexcraft`: requirements not met".to_owned();
    let untrained = character("magic-type/magician", westphalian, &vexcraft);
    assert!(
        untrained
            .creation_report(&rules)
            .errors
            .texts()
            .contains(&unmet)
    );
    assert!(warnings(&character("magic-type/magician", westphalian, "")).is_empty());
    let trained = character(
        "magic-type/magician",
        westphalian,
        &skill("skill/disenchanting"),
    );
    assert_eq!(warnings(&trained), unpicked("quality/vexcraft"));

    // A negative one gives no Karma.
    let shaman = character(
        "magic-type/magician",
        "tradition/shamanic-traditionalist",
        &(quality("quality/code-of-honor") + "parts = { code = \"warriors-code\" }\n"),
    );
    assert_eq!((costs(&shaman), warnings(&shaman)), ((0, 0), vec![]));

    // The mentor of a Way takes the free Mentor Spirit quality's place.
    let druid =
        |rest: &str| character("magic-type/adept", "tradition/druidic-traditionalist", rest);
    assert_eq!(warnings(&druid("")), unpicked("quality/mentor-spirit"));
    for id in ["quality/mentor-spirit", "quality/beasts-way"] {
        let picked = druid(&(quality(id) + "mentor = \"mentor/bear\"\n"));
        assert!(warnings(&picked).is_empty(), "{id}");
        assert_eq!(costs(&picked).0 == 0, id == "quality/mentor-spirit");
    }

    // One mastery quality of up to 5 Karma.
    let romani = |rest: &str| character("magic-type/magician", "tradition/romani", rest);
    let none = ["tradition: free mastery quality of up to 5 Karma not picked"];
    assert_eq!(warnings(&romani("")), none);
    assert_eq!(warnings(&romani(&vexcraft)), none);
    assert_eq!(costs(&romani(&vexcraft)), (7, 0));
    let two = romani(&(quality("quality/spiritual-lodge") + &quality("quality/spiritual-pilgrim")));
    assert_eq!((costs(&two), warnings(&two)), ((5, 0), vec![]));
}

#[test]
fn tradition_free_power() {
    let rules = rules();
    let berserker = |kind: &str, mentor: &str, powers: &str| {
        let magic = format!(
            "type = \"{kind}\"\ntradition = \"tradition/norse-berserker\"\npower = [{powers}]"
        );
        let text = magical(BRICK, &magic, "magic = 5\n");
        Character::from_toml(&format!("{text}\n{mentor}")).unwrap()
    };
    let berserk = r#"{ id = "adept-power/berserk", mentor = true }"#;
    let hunt = "[[quality]]\nid = \"quality/mentor-spirit\"\nmentor = \"mentor/wild-hunt\"\nskill = \"skill/intimidation\"";
    // The Wild Hunt grants it too: still one pick.
    for mentor in ["", hunt] {
        assert_eq!(
            berserker("magic-type/adept", mentor, "")
                .mentor_powers(&rules)
                .1
                .len(),
            1
        );
        let picked = berserker("magic-type/adept", mentor, berserk);
        let (extra, left) = picked.mentor_powers(&rules);
        assert!(extra.is_empty() && left.is_empty(), "{mentor}");
        assert_eq!(picked.power_points(&rules).0, 0.0);
    }
    // For adepts only.
    let mystic = berserker("magic-type/mystic-adept", "", berserk);
    assert_eq!(mystic.mentor_powers(&rules).0.len(), 1);
}

/// An adept or mystic adept with Magic 5, qualities as TOML tables.
fn on_way(kind: &str, qualities: &str, powers: &str) -> Character {
    let magic = format!("type = \"{kind}\"\npower = [{powers}]");
    let text = magical(BRICK, &magic, "magic = 5\n");
    Character::from_toml(&format!(
        "{text}\n{qualities}\n[rules]\nbooks = [\"book/sg\", \"book/sota-adl\"]\n"
    ))
    .unwrap()
}

#[test]
fn way_discounts() {
    let rules = rules();
    let way = |id: &str| format!("[[quality]]\nid = \"{id}\"\n");
    let errors = |c: &Character| c.check(&rules).texts().join("; ");
    let warrior = |powers: &str| on_way("magic-type/adept", &way("quality/warriors-way"), powers);

    // Half of one level: 3 x 0.5 - 0.25, and 1 - 0.5.
    let powers = r#"{ id = "adept-power/combat-sense", level = 3, way = true }, { id = "adept-power/counterstrike", level = 1, way = true }"#;
    let fine = warrior(powers);
    assert_eq!(errors(&fine), "");
    assert_eq!(fine.power_points(&rules), (1.75, 5.0));
    // Magic 5 allows two discounts.
    let too_many = |c: &Character| {
        let errors = c.creation_report(&rules).errors.texts();
        errors.contains(&"Way discounts: 3, at most 2".to_owned())
    };
    assert!(!too_many(&fine));
    let third = r#"{ id = "adept-power/missile-mastery", way = true }"#;
    assert!(too_many(&warrior(&format!("{powers}, {third}"))));

    let ability = |skill: &str| {
        warrior(&format!(
            r#"{{ id = "adept-power/improved-ability", level = 1, skill = "{skill}", way = true }}"#
        ))
    };
    assert_eq!(errors(&ability("skill/blades")), "");
    let unlisted = "Way discount: not on the Way's list";
    assert!(errors(&ability("skill/sneaking")).contains(unlisted));
    let potential = |limit: &str| {
        warrior(&format!(
            r#"{{ id = "adept-power/improved-potential", level = 1, limit = "{limit}", way = true }}"#
        ))
    };
    assert_eq!(errors(&potential("physical")), "");
    assert!(errors(&potential("social")).contains(unlisted));
    // 0.25 Power Points are never halved, nor are the mentor's free powers.
    let cheap = on_way(
        "magic-type/adept",
        &way("quality/magicians-way"),
        r#"{ id = "adept-power/linguistics", way = true }"#,
    );
    assert!(errors(&cheap).contains("cost cannot be halved"));
    let magicians = |power: &str| {
        errors(&on_way(
            "magic-type/adept",
            &way("quality/magicians-way"),
            power,
        ))
    };
    assert_eq!(magicians(r#"{ id = "adept-power/skate", way = true }"#), "");
    assert!(
        magicians(r#"{ id = "adept-power/improved-reflexes", level = 1, way = true }"#)
            .contains("halved")
    );
    let none = on_way(
        "magic-type/adept",
        "",
        r#"{ id = "adept-power/skate", way = true }"#,
    );
    assert!(errors(&none).contains("no Way to discount it"));

    // The Spiritual Way: one power from another Way's list.
    let spiritual = |powers: &str| {
        let quality = way("quality/spiritual-way") + "mentor = \"mentor/mountain\"\n";
        errors(&on_way("magic-type/adept", &quality, powers))
    };
    let skate = r#"{ id = "adept-power/skate", way = true }"#;
    let magic_sense = r#"{ id = "adept-power/magic-sense", way = true }"#;
    assert_eq!(spiritual(&format!("{skate}, {magic_sense}")), "");
    assert!(spiritual(&format!("{skate}, {third}")).contains("only one power from another"));
    let nowhere = r#"{ id = "adept-power/smashing-blow", way = true }"#;
    assert!(spiritual(nowhere).contains(unlisted));

    let two = way("quality/warriors-way") + &way("quality/athletes-way");
    let report = on_way("magic-type/adept", &two, "").creation_report(&rules);
    assert!(
        report
            .errors
            .texts()
            .contains(&"only one Way at a time".to_owned())
    );
}

#[test]
fn ways_bring_a_mentor() {
    let rules = rules();
    let way =
        |id: &str, mentor: &str| format!("[[quality]]\nid = \"{id}\"\nmentor = \"{mentor}\"\n");
    let free = r#"{ id = "adept-power/traceless-walk", mentor = true }, { id = "adept-power/voice-control", level = 1, mentor = true }"#;
    // Pure adepts get both alternatives, mystic adepts both advantages (SG-DE p.208 errata).
    let adept = on_way(
        "magic-type/adept",
        &way("quality/beasts-way", "mentor/raven"),
        free,
    );
    assert_eq!(adept.check(&rules).texts(), Vec::<String>::new());
    let mystic = "magic-type/mystic-adept\"\ntradition = \"tradition/hermetic";
    let bear = r#"{ id = "adept-power/rapid-healing", level = 1, mentor = true }"#;
    let both = on_way(mystic, &way("quality/beasts-way", "mentor/bear"), bear);
    assert_eq!(both.check(&rules).texts(), Vec::<String>::new());
    let healing = |c: &Character| {
        let pool = c.spell_pool(
            &rules,
            &SkillId::new("skill/spellcasting"),
            SpellCategory::Health,
        );
        pool.map(|p| p.modifier())
    };
    let plain = on_way(mystic, "", "");
    assert_eq!(healing(&both), healing(&plain).map(|dice| dice + 2));
    assert_eq!(both.mentor_powers(&rules).1.len(), 0);

    let mountain = on_way(
        "magic-type/adept",
        &way("quality/beasts-way", "mentor/mountain"),
        "",
    );
    let problem = "quality `quality/beasts-way`: mentor `mentor/mountain` is no animal".to_owned();
    assert!(mountain.check(&rules).texts().contains(&problem));
    let twice =
        way("quality/spiritual-way", "mentor/bear") + &way("quality/mentor-spirit", "mentor/cat");
    let report = on_way("magic-type/adept", &twice, "").creation_report(&rules);
    let problem = "only one mentor spirit at a time".to_owned();
    assert!(report.errors.texts().contains(&problem));
}

#[test]
fn mentor_points_split() {
    let rules = rules();
    let follower = |kind: &str, quality: &str, mentor: &str, powers: &str| {
        let pick = format!("[[quality]]\nid = \"{quality}\"\nmentor = \"{mentor}\"\n");
        on_way(kind, &pick, powers)
    };
    let power = |rest: &str| format!("{{ id = {rest}, mentor = true }}");
    let armor = |n: u8| power(&format!("\"adept-power/mystic-armor\", level = {n}"));
    let pain = |n: u8| power(&format!("\"adept-power/pain-resistance\", level = {n}"));
    let limit = |l: &str, n: u8| {
        power(&format!(
            "\"adept-power/improved-potential\", limit = \"{l}\", level = {n}"
        ))
    };
    let accuracy = |s: &str| {
        power(&format!(
            "\"adept-power/enhanced-accuracy\", skill = \"{s}\""
        ))
    };
    let resistance = power("\"adept-power/spell-resistance\", level = 1");

    // Mentor, powers, entries it doesn't give, entries left.
    let cases = [
        ("mentor/berserker", vec![armor(2)], 0, 0),
        ("mentor/berserker", vec![armor(1), pain(1)], 0, 0),
        ("mentor/berserker", vec![armor(1)], 0, 1),
        ("mentor/berserker", vec![armor(2), pain(1)], 1, 0),
        ("mentor/berserker", vec![armor(3)], 1, 1),
        ("mentor/chaos", vec![limit("mental", 2)], 0, 0),
        (
            "mentor/chaos",
            vec![limit("mental", 1), limit("social", 1)],
            0,
            0,
        ),
        (
            "mentor/moon-goddess",
            vec![accuracy("skill/pistols"), accuracy("skill/blades")],
            0,
            0,
        ),
        ("mentor/moon-goddess", vec![resistance.clone()], 0, 0),
        (
            "mentor/moon-goddess",
            vec![accuracy("skill/pistols"), resistance.clone()],
            1,
            1,
        ),
    ];
    let boost = |attribute: &str| {
        power(&format!(
            "\"adept-power/attribute-boost\", attribute = \"{attribute}\", level = 2"
        ))
    };
    let motion = power("\"adept-power/motion-sense\"");
    let more = [
        ("mentor/marmot", vec![boost("reaction")], 0, 0),
        ("mentor/marmot", vec![motion.clone()], 0, 0),
        ("mentor/marmot", vec![boost("strength")], 1, 1),
        ("mentor/marmot", vec![boost("reaction"), motion], 1, 0),
    ];
    for (mentor, powers, extra, left) in cases.into_iter().chain(more) {
        let c = follower(
            "magic-type/adept",
            "quality/mentor-spirit",
            mentor,
            &powers.join(", "),
        );
        let (not_given, free) = c.mentor_powers(&rules);
        assert_eq!(
            (not_given.len(), free.len()),
            (extra, left),
            "{mentor}: {powers:?}"
        );
        assert_eq!(
            c.check(&rules).texts().len(),
            extra,
            "{:?}",
            c.check(&rules).texts()
        );
    }

    // The levels still on offer.
    let half = follower(
        "magic-type/adept",
        "quality/mentor-spirit",
        "mentor/berserker",
        &armor(1),
    );
    let pain_resistance = rules
        .adept_powers
        .iter()
        .find(|p| p.id == "adept-power/pain-resistance")
        .unwrap();
    let left = half.mentor_powers(&rules).1;
    assert_eq!(left[0].levels(pain_resistance), [Some(1)]);
    // Pure adepts on a Way get every alternative.
    let both = [
        accuracy("skill/pistols"),
        resistance,
        accuracy("skill/blades"),
    ]
    .join(", ");
    let way = follower(
        "magic-type/adept",
        "quality/spiritual-way",
        "mentor/moon-goddess",
        &both,
    );
    let (extra, left) = way.mentor_powers(&rules);
    assert_eq!((extra.len(), left.len()), (0, 0));
    // But none twice instead of another.
    let skills = [
        "skill/pistols",
        "skill/blades",
        "skill/clubs",
        "skill/longarms",
    ];
    let four = skills.map(accuracy).join(", ");
    let way = follower(
        "magic-type/adept",
        "quality/spiritual-way",
        "mentor/moon-goddess",
        &four,
    );
    let (extra, left) = way.mentor_powers(&rules);
    assert_eq!(extra.len(), 2);
    assert_eq!(left[0].powers, ["adept-power/spell-resistance"]);
}

#[test]
fn mentor_powers_from_other_books() {
    let rules = rules();
    for (mentor, power) in [
        (
            "mentor/green-man",
            r#"id = "adept-power/rooting", level = 2"#,
        ),
        ("mentor/boar", r#"id = "adept-power/rooting", level = 2"#),
        (
            "mentor/giraffe\"\nadvantage = \"assensing",
            r#"id = "adept-power/piercing-senses", level = 2"#,
        ),
        (
            "mentor/whale\"\nskill = \"skill/swimming",
            r#"id = "adept-power/iron-lungs", level = 2"#,
        ),
        (
            "mentor/adversary",
            r#"id = "adept-power/iron-will", level = 1"#,
        ),
        (
            "mentor/tohu-wa-bohu\"\nskill = \"skill/intimidation",
            r#"id = "adept-power/adept-accident""#,
        ),
    ] {
        let magic = format!("type = \"magic-type/adept\"\npower = [{{ {power}, mentor = true }}]");
        let text = magical(BRICK, &magic, "magic = 3\n");
        let c = Character::from_toml(&format!(
            "{text}\n[[quality]]\nid = \"quality/mentor-spirit\"\nmentor = \"{mentor}\"\n\n[rules]\nbooks = [\"book/fa\", \"book/hs\", \"book/ht\", \"book/ssp\"]\n"
        ))
        .unwrap();
        assert_eq!(c.check(&rules).texts(), Vec::<String>::new(), "{mentor}");
        let warnings = c.creation_report(&rules).warnings.texts();
        assert!(!warnings.iter().any(|w| w.starts_with("free power")));
    }
}

#[test]
fn mentor_choices_and_requirements() {
    let rules = rules();
    let follower = |magic: &str, pick: &str| {
        let text = magical(BRICK, magic, "magic = 1\n");
        Character::from_toml(&format!(
            "{text}\n[[skill]]\nid = \"skill/summoning\"\nrating = 1\n\n[[quality]]\nid = \"quality/mentor-spirit\"\n{pick}\n\n[rules]\nbooks = [\"book/sg\", \"book/fa\"]\n"
        ))
        .unwrap()
    };
    let magician = |tradition: &str, pick: &str| {
        follower(
            &format!("type = \"magic-type/magician\"\ntradition = \"{tradition}\""),
            pick,
        )
    };

    // One alternative of the magician advantage.
    let oak = magician(
        "tradition/hermetic",
        "mentor = \"mentor/oak\"\nadvantage = \"air\"",
    );
    assert_eq!(oak.check(&rules).texts(), Vec::<String>::new());
    let summon = |t| {
        oak.spirit_pool(&rules, &SkillId::new("skill/summoning"), t)
            .unwrap()
            .modifier()
    };
    assert_eq!((summon("spirit/air"), summon("spirit/plant")), (2, 0));
    let adept = "type = \"magic-type/adept\"";
    for (c, error) in [
        (
            magician("tradition/hermetic", "mentor = \"mentor/oak\""),
            "needs a choice of advantage",
        ),
        (
            magician(
                "tradition/hermetic",
                "mentor = \"mentor/oak\"\nadvantage = \"fire\"",
            ),
            "unknown advantage `fire`",
        ),
        (
            magician(
                "tradition/hermetic",
                "mentor = \"mentor/moon\"\nadvantage = \"air\"",
            ),
            "takes no choice of advantage",
        ),
        (
            follower(adept, "mentor = \"mentor/oak\"\nadvantage = \"air\""),
            "takes no choice of advantage",
        ),
    ] {
        let errors = c.check(&rules).texts();
        assert!(errors.iter().any(|e| e.ends_with(error)), "{errors:?}");
    }

    // One alternative for every follower, kept when a mystic adept changes the side.
    let giraffe = "mentor = \"mentor/giraffe\"\nadvantage = \"judge-intentions\"";
    let mut c = follower(adept, giraffe);
    c.rules.books.push("book/hs".into());
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    let choose = |c: &mut Character, id: Option<&str>| {
        let mut picks = c.qualities.iter_mut();
        let pick = picks.find(|q| q.id == MENTOR_SPIRIT).unwrap();
        pick.advantage = id.map(str::to_owned);
    };
    let judge = |c: &Character| c.test_pool(&rules, Test::JudgeIntentions).modifier();
    assert_eq!(judge(&c), 2);
    crate::edit::set_mentor_side(&rules, &mut c, &MENTOR_SPIRIT, None);
    assert_eq!(judge(&c), 2);
    choose(&mut c, Some("assensing"));
    assert_eq!(judge(&c), 0);
    choose(&mut c, None);
    let errors = c.check(&rules).texts();
    assert!(
        errors
            .iter()
            .any(|e| e.ends_with("needs a choice of advantage"))
    );

    let unmet = |c: &Character| {
        let errors = c.creation_report(&rules).errors.texts();
        errors
            .iter()
            .any(|e| e.starts_with("mentor `") && e.ends_with("requirements not met"))
    };
    assert!(!unmet(&oak));
    let mut frail = magician(
        "tradition/hermetic",
        "mentor = \"mentor/oak\"\nadvantage = \"air\"",
    );
    frail.attributes.insert(Attribute::Body, 3);
    assert!(unmet(&frail));
    assert!(unmet(&magician(
        "tradition/hermetic",
        "mentor = \"mentor/planar-entity\""
    )));
    let planar = magician("tradition/planar", "mentor = \"mentor/planar-entity\"");
    assert!(!unmet(&planar));
    assert!(unmet(&magician(
        "tradition/tarot",
        "mentor = \"mentor/arcana\""
    )));
    assert!(!unmet(&magician(
        "tradition/hermetic",
        "mentor = \"mentor/arcana\""
    )));

    // A mentor's free power waives its prerequisite (Killing Hands), a bought one doesn't.
    let strike = |free: &str| {
        let power = format!(
            "{{ id = \"adept-power/elemental-strike\", element = \"element/electricity\"{free} }}"
        );
        let magic = format!("type = \"magic-type/adept\"\npower = [{power}]");
        let c = follower(
            &magic,
            "mentor = \"mentor/electro-marten\"\nskill = \"skill/hardware\"",
        );
        let needs = "power `adept-power/elemental-strike`: requirements not met".to_owned();
        (
            c.check(&rules).texts(),
            c.creation_report(&rules).errors.texts().contains(&needs),
        )
    };
    assert_eq!(strike(", mentor = true"), (vec![], false));
    assert_eq!(strike(""), (vec![], true));

    // The mentor names the attributes of its test.
    let base = |c: &Character| c.test_pool(&rules, Test::Mentor).base();
    let sum = |c: &Character, list: [Attribute; 2]| -> i32 {
        list.iter()
            .map(|a| i32::from(c.attribute(&rules, *a)))
            .sum()
    };
    let mut oracle = magician("tradition/hermetic", "mentor = \"mentor/oracle\"");
    oracle.attributes.insert(Attribute::Intuition, 5);
    let expected = sum(&oracle, [Attribute::Intuition, Attribute::Willpower]);
    assert_eq!(base(&oracle), expected);
    let mut moon = magician("tradition/hermetic", "mentor = \"mentor/moon\"");
    moon.attributes.insert(Attribute::Intuition, 5);
    let expected = sum(&moon, [Attribute::Charisma, Attribute::Willpower]);
    assert_eq!(base(&moon), expected);

    // No warning for a mentor without a modelled magician advantage.
    let aspected = "type = \"magic-type/aspected-magician\"\naspect = \"skill-group/sorcery\"\ntradition = \"tradition/planar\"";
    let report = follower(aspected, "mentor = \"mentor/planar-entity\"").creation_report(&rules);
    assert!(
        !report
            .warnings
            .texts()
            .iter()
            .any(|w| w.starts_with("mentor `"))
    );
}

#[test]
fn mentor_spirits() {
    let rules = rules();
    let skills: String = [
        "skill/spellcasting",
        "skill/summoning",
        "skill/sneaking",
        "skill/gymnastics",
        "skill/con",
    ]
    .map(|id| format!("\n[[skill]]\nid = \"{id}\"\nrating = 1\n"))
    .concat();
    let follower = |magic: &str, pick: &str| {
        let text = magical(BRICK, magic, "magic = 1\n");
        let pick = format!("\n[[quality]]\nid = \"quality/mentor-spirit\"\n{pick}\n");
        Character::from_toml(&format!("{text}{skills}{pick}")).unwrap()
    };
    let magician = |pick: &str| {
        follower(
            "type = \"magic-type/magician\"\ntradition = \"tradition/hermetic\"",
            pick,
        )
    };
    let spell = |c: &Character, category| {
        c.spell_pool(&rules, &SkillId::new("skill/spellcasting"), category)
            .unwrap()
            .modifier()
    };

    // All + magician advantage; the category bonus only for its spells.
    let bear = magician("mentor = \"mentor/bear\"");
    assert_eq!(bear.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(bear.test_pool(&rules, Test::DamageResistance).modifier(), 2);
    assert_eq!(spell(&bear, SpellCategory::Health), 2);
    assert_eq!(spell(&bear, SpellCategory::Combat), 0);
    let plain = magician("mentor = \"mentor/wolf\"");
    assert_eq!(
        skill_dice(&bear, &rules, "skill/spellcasting").total(),
        skill_dice(&plain, &rules, "skill/spellcasting").total()
    );
    // Magician advantage on spirits of the type.
    let eagle = magician("mentor = \"mentor/eagle\"");
    let summon = |c: &Character, t| {
        c.spirit_pool(&rules, &SkillId::new("skill/summoning"), t)
            .unwrap()
            .modifier()
    };
    assert_eq!(
        (summon(&eagle, "spirit/air"), summon(&eagle, "spirit/fire")),
        (2, 0)
    );
    // Disadvantage: the granted Allergy with its parts (common, mild), on top of
    // the fixture's own Allergy.
    let exposure = |c: &Character| conditional(&skill_dice(c, &rules, "skill/sneaking"));
    let mut expected = exposure(&plain);
    expected.push(("condition/allergen-exposure".to_owned(), -2));
    assert_eq!(exposure(&eagle), expected);
    // A chosen All skill from the mentor's list.
    let cat = magician("mentor = \"mentor/cat\"\nskill = \"skill/gymnastics\"");
    assert_eq!(cat.check(&rules).texts(), Vec::<String>::new());
    let pool = |c: &Character, s| c.dice_pool(&rules, s, None).unwrap().modifier();
    assert_eq!(
        (
            pool(&cat, &SkillId::new("skill/gymnastics")),
            pool(&cat, &SkillId::new("skill/sneaking"))
        ),
        (2, 0)
    );

    // Adepts get no magician advantage; mystic adepts the side picked.
    let adept = follower("type = \"magic-type/adept\"", "mentor = \"mentor/bear\"");
    assert_eq!(adept.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(spell(&adept, SpellCategory::Health), 0);
    assert_eq!(
        adept.test_pool(&rules, Test::DamageResistance).modifier(),
        2
    );
    let mystic = |side: &str| {
        let magic = "type = \"magic-type/mystic-adept\"\ntradition = \"tradition/hermetic\"";
        follower(magic, &format!("mentor = \"mentor/bear\"\n{side}"))
    };
    assert_eq!(
        spell(&mystic("side = \"magician\""), SpellCategory::Health),
        2
    );
    assert_eq!(spell(&mystic("side = \"adept\""), SpellCategory::Health), 0);

    let errors = |c: Character| c.check(&rules).texts();
    let cases = [
        (magician(""), "needs a mentor"),
        (magician("mentor = \"owl\""), "unknown mentor `owl`"),
        (magician("mentor = \"mentor/cat\""), "needs a skill"),
        (
            magician("mentor = \"mentor/cat\"\nskill = \"skill/con\""),
            "the mentor does not offer skill `skill/con`",
        ),
        (
            magician("mentor = \"mentor/cat\"\nknowledge = \"Cats\""),
            "the mentor offers no knowledge skill",
        ),
        (
            magician("mentor = \"mentor/bear\"\nskill = \"skill/con\""),
            "takes no skill",
        ),
        (
            magician("mentor = \"mentor/bear\"\nside = \"adept\""),
            "takes no side",
        ),
        (mystic(""), "needs a mentor advantage side"),
    ];
    for (c, error) in cases {
        let errors = errors(c);
        assert!(
            errors.iter().any(|e| e.ends_with(error)),
            "{error}: {errors:?}"
        );
    }
    let lucky = Character::from_toml(&format!(
        "{BRICK}\n[[quality]]\nid = \"quality/lucky\"\nmentor = \"mentor/bear\"\n"
    ))
    .unwrap();
    assert!(errors(lucky).iter().any(|e| e.ends_with("takes no mentor")));

    // Ruling Q3: aspected magicians get the magician advantage, flagged when unusable.
    let follow_as = |mentor: &str, aspect: &str| {
        let magic = format!(
            "type = \"magic-type/aspected-magician\"\naspect = \"{aspect}\"\ntradition = \"tradition/hermetic\""
        );
        follower(&magic, &format!("mentor = \"{mentor}\""))
    };
    let aspected = |aspect: &str| follow_as("mentor/bear", aspect);
    let warned = |c: Character| {
        c.creation_report(&rules)
            .warnings
            .texts()
            .iter()
            .any(|w| w.contains("magician advantage unusable"))
    };
    assert_eq!(
        spell(&aspected("skill-group/sorcery"), SpellCategory::Health),
        2
    );
    assert!(!warned(aspected("skill-group/sorcery")));
    assert!(!warned(aspected("skill-group/enchanting")));
    assert!(warned(aspected("skill-group/conjuring")));

    // Boar: an extra service from every spirit type, usable by conjurers only.
    let boar = magician("mentor = \"mentor/boar\"");
    assert_eq!(boar.spirit_services(&rules, "spirit/fire"), 1);
    assert_eq!(boar.spirit_services(&rules, "spirit/guardian"), 1);
    assert_eq!(bear.spirit_services(&rules, "spirit/fire"), 0);
    assert!(!warned(follow_as("mentor/boar", "skill-group/conjuring")));
    assert!(warned(follow_as("mentor/boar", "skill-group/sorcery")));
}

#[test]
fn bonuses_name_their_source() {
    let rules = rules();
    let picks = "\n[[quality]]\nid = \"quality/catlike\"\n[[gear]]\nid = \"vision/glasses\"\nrating = 3\n\
        [[gear.with]]\nid = \"vision/enhancement\"\nrating = 2\n";
    let magic = r#"type = "magic-type/adept"
power = [{ id = "adept-power/improved-ability", skill = "skill/sneaking", level = 2 }, { id = "adept-power/improved-potential", limit = "physical", level = 1 }]"#;
    let text = magical(BRICK, magic, "magic = 6\n") + picks;
    let c = Character::from_toml(&text).unwrap();
    let names = |bonuses: &[Bonus]| -> Vec<_> {
        let bonuses = bonuses.iter().filter(|b| b.when.is_none());
        let mut names: Vec<_> = bonuses
            .map(|b| (b.source.name().to_owned(), b.by))
            .collect();
        names.sort();
        names
    };
    let named = |id: &str, by| (id.to_owned(), by);
    let sneaking = skill_dice(&c, &rules, "skill/sneaking");
    let expected = [
        named("adept-power/improved-ability", 2),
        named("quality/catlike", 2),
    ];
    assert_eq!(names(&sneaking.bonuses), expected);
    // Agility 1, untrained.
    let base = [
        (BasePart::Attribute(Attribute::Agility), 1),
        (BasePart::Defaulting, -1),
    ];
    assert_eq!(sneaking.base, base);
    assert_eq!(sneaking.total(), 4);

    let physical = c.limit(&rules, Limit::Physical);
    assert_eq!(
        names(&physical.bonuses),
        [named("adept-power/improved-potential", 1)]
    );
    assert_eq!(i32::from(physical.total()), physical.base.value() + 1);

    let perception = skill_dice(&c, &rules, "skill/perception");
    let hosts: Vec<_> = perception.bonuses.iter().map(|b| b.source).collect();
    let host = |s: &Source| match s {
        Source::Gear { pick, host, .. } => Some((pick.id.clone(), host.unwrap().id.clone())),
        _ => None,
    };
    let part = Some(("vision/enhancement".to_owned(), "vision/glasses".to_owned()));
    assert_eq!(
        hosts.iter().map(host).collect::<Vec<_>>(),
        [part.clone(), part]
    );
}

#[test]
fn improved_sense_adds_what_the_chosen_sense_gives() {
    let rules = rules();
    let with = |detail: &str| {
        Character::from_toml(&format!(
            "{BRICK}\n[magic]\ntype = \"magic-type/adept\"\n\n[[magic.power]]\nid = \"adept-power/improved-sense\"\ndetail = {detail}\n"
        ))
        .unwrap()
    };
    let bonus = |detail: &str, skill: &str| {
        let dice = |c: &Character| skill_dice(c, &rules, skill).total();
        dice(&with(detail)) - dice(&with("{ custom = \"Taste\" }"))
    };
    assert_eq!(bonus("\"direction-sense\"", "skill/navigation"), 2);
    let own = "{ custom = \"Direction Sense\" }";
    assert_eq!(bonus(own, "skill/navigation"), 0);
    assert_eq!(bonus("\"improved-tactile\"", "skill/navigation"), 0);
    let touch = with("\"improved-tactile\"");
    let dice = conditional(&skill_dice(&touch, &rules, "skill/perception"));
    let by_touch = ("condition/noticing-by-touch".to_owned(), 2);
    assert!(dice.contains(&by_touch), "{dice:?}");
}

#[test]
fn what_helps_against_spells_counts() {
    use crate::rules::SpellAttack;
    let rules = rules();
    let pools = |c: &Character| {
        SpellAttack::ALL.map(|attack| {
            let pool = c.test_pool(&rules, Test::Spell(attack));
            (pool.modifier(), conditional(&pool))
        })
    };
    let own = |picks: &str| Character::from_toml(&format!("{BRICK}\n{picks}")).unwrap();
    let plain = pools(&own(""));
    // Always counts, so it is no longer a condition.
    let resistant = pools(&own(
        "[[quality]]\nid = \"quality/magic-resistance\"\nrating = 3",
    ));
    for ((before, own), (after, conditions)) in plain.iter().zip(resistant) {
        assert_eq!((after - before, &conditions), (3, own));
    }
    // Only against its own kind of spells.
    let power = rules.adept_powers.iter().find(|p| {
        let mut effects = p.effects.iter();
        effects.any(|e| matches!(e, Effect::Dice { when: Some(when), .. } if when == "condition/resisting-illusions"))
    });
    let illusions = format!(
        "[magic]\ntype = \"magic-type/adept\"\n[[magic.power]]\nid = \"{}\"\nlevel = 2",
        power.unwrap().id
    );
    let gained = pools(&own(&illusions)).map(|(dice, _)| dice);
    let gained: Vec<_> = gained.iter().zip(&plain).map(|(a, b)| a - b.0).collect();
    assert_eq!(gained, [0, 0, 0, 2, 2, 0, 0]);

    assert_eq!(own("").spell_defense(&rules), 0);
}

#[test]
fn aids_come_from_birth_gear_and_powers() {
    use crate::rules::Aid;
    let rules = rules();
    let mut c = Character::from_toml(BRICK).unwrap();
    c.gear.clear();
    c.metatype = "metatype/human".into();
    assert!(!c.has_aid(&rules, Aid::LowLight) && !c.has_aid(&rules, Aid::Smartlink));
    c.metatype = "metatype/elf".into();
    assert!(c.has_aid(&rules, Aid::LowLight) && !c.has_aid(&rules, Aid::Thermographic));

    let goggles = "id = \"vision/goggles\"\nrating = 2\nwith = [{ id = \"vision/smartlink\" }, { id = \"vision/flare-compensation\" }]";
    c.gear = vec![toml::from_str(goggles).unwrap()];
    assert!(c.has_aid(&rules, Aid::Smartlink) && c.has_aid(&rules, Aid::FlareCompensation));
    c.gear[0].stowed = true;
    assert!(!c.has_aid(&rules, Aid::Smartlink) && !c.has_aid(&rules, Aid::FlareCompensation));

    let power = "type = \"magic-type/adept\"\npower = [{ id = \"adept-power/improved-sense\", detail = \"thermographic-vision\" }]";
    c.magic = Some(toml::from_str(power).unwrap());
    assert!(c.has_aid(&rules, Aid::Thermographic) && !c.has_aid(&rules, Aid::Magnification));
}

#[test]
fn more_dice_make_up_for_what_is_below_zero_first() {
    let pool = |by: i32| DicePool {
        base: vec![
            (BasePart::Attribute(Attribute::Agility), 1),
            (BasePart::Defaulting, by),
        ],
        bonuses: Vec::new(),
    };
    let below = pool(-3);
    assert_eq!((below.sum(), below.total()), (-2, 0));
    assert_eq!([1, 2, 5].map(|more| below.total_with(more)), [0, 0, 3]);
    assert_eq!(
        [below.below_zero(), pool(-1).below_zero()],
        [Some(-2), None]
    );
    assert_eq!((pool(2).sum(), pool(2).total()), (3, 3));
}

#[test]
fn a_test_with_both_attributes_counts_once() {
    let rules = rules();
    let bulb = "\n[[quality]]\nid = \"quality/dimmer-bulb\"\nrating = 2\n";
    let c = Character::from_toml(&format!("{BRICK}{bulb}")).unwrap();
    let plain = Character::from_toml(BRICK).unwrap();
    let dice = |skill| {
        skill_dice(&c, &rules, skill).modifier() - skill_dice(&plain, &rules, skill).modifier()
    };
    assert_eq!((dice("skill/perception"), dice("skill/sneaking")), (-2, 0));
    let effect =
        "effects = [{ dice = { pool = { any-attribute = [\"willpower\", \"logic\"] }, by = -1 } }]";
    let mut rules = rules;
    let both = format!("id = \"both\"\nkind = \"negative\"\nkarma = 1\n{effect}");
    rules.qualities.push(toml::from_str(&both).unwrap());
    let c = Character::from_toml(&format!("{BRICK}\n[[quality]]\nid = \"both\"\n")).unwrap();
    // Logic + Willpower.
    let test = Test::Memory;
    let lost = c.test_pool(&rules, test).modifier() - plain.test_pool(&rules, test).modifier();
    assert_eq!(lost, -1);
}

#[test]
fn tohu_wa_bohu_grants_its_qualities() {
    let rules = rules();
    let granted = |kind: &str| {
        let text = magical(BRICK, &format!("type = \"{kind}\""), "magic = 1\n");
        let mentor = "id = \"quality/mentor-spirit\"\nmentor = \"mentor/tohu-wa-bohu\"\nskill = \"skill/intimidation\"";
        let c = Character::from_toml(&format!("{text}\n[[quality]]\n{mentor}\n")).unwrap();
        let granted = c.granted_qualities(&rules).into_iter();
        let mut granted: Vec<_> = granted
            .filter(|g| matches!(g.by, Source::Mentor(_)))
            .map(|g| (g.id.to_owned(), g.detail.map(str::to_owned)))
            .collect();
        granted.sort();
        granted
    };
    let hate = (QualityId::new("quality/witness-my-hate"), None);
    let driven = (
        QualityId::new("quality/driven"),
        Some("destruction".to_owned()),
    );
    let both = [driven, hate];
    assert_eq!(granted("magic-type/adept"), both[..1]);
    assert_eq!(granted("magic-type/magician"), both);
}
