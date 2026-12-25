use super::*;

#[test]
fn power_effects() {
    let mut rules = rules();
    // Bought once: counts as level 1.
    let astral = rules
        .adept_powers
        .iter_mut()
        .find(|p| p.id == "astral-perception");
    astral.unwrap().effects.push(Effect::Dice {
        pool: Some(PoolTarget::Test(Test::Defense)),
        by: Amount::PerLevel { per_level: 1 },
        when: None,
    });
    let powers = r#"{ id = "improved-ability", skill = "pistols", level = 2 }, { id = "combat-sense", level = 3 }, { id = "astral-perception" }, { id = "improved-potential", limit = "mental", level = 2 }"#;
    let magic = format!("type = \"adept\"\npower = [{powers}]");
    let brick = Character::from_toml(&magical(BRICK, &magic, "magic = 6\n")).unwrap();
    let plain = Character::from_toml(BRICK).unwrap();
    assert_eq!(brick.check(&rules), Vec::<String>::new());
    let pistols = |c: &Character| c.dice_pool(&rules, "pistols", None).unwrap().modifier();
    assert_eq!(pistols(&brick) - pistols(&plain), 2);
    let defense = brick.test_pool(&rules, Test::Defense);
    let (rea, int) = (Attribute::Reaction, Attribute::Intuition);
    let sum = i32::from(brick.attribute(&rules, rea) + brick.attribute(&rules, int));
    assert_eq!((defense.base(), defense.modifier()), (sum, 4));
    let (after, before) = (brick.derived(&rules), plain.derived(&rules));
    assert_eq!(after.mental_limit, before.mental_limit + 2);
    assert_eq!(after.physical_limit, before.physical_limit);
    let tolerant = format!(
        "{}\n[[quality]]\nid = \"high-pain-tolerance\"\nrating = 1\n",
        magical(
            BRICK,
            "type = \"adept\"\npower = [{ id = \"pain-resistance\", level = 1 }]",
            "magic = 6\n"
        )
    );
    let errors = Character::from_toml(&tolerant)
        .unwrap()
        .creation_report(&rules)
        .errors;
    assert!(errors.contains(&"quality `high-pain-tolerance`: requirements not met".to_owned()));
}

#[test]
fn power_bonuses_sum_the_powers_alone() {
    let rules = rules();
    let adept = |powers: &str| {
        let magic = format!("type = \"adept\"\npower = [{powers}]");
        Character::from_toml(&magical(BRICK, &magic, "magic = 6\n")).unwrap()
    };
    // Reaction +3 and +2 stop at +4; perception adds up over two powers.
    let c = adept(
        r#"{ id = "improved-reflexes", level = 3 },
        { id = "improved-physical-attribute", attribute = "reaction", level = 2 },
        { id = "enhanced-perception", level = 1 },
        { id = "improved-ability", skill = "perception", level = 2 },
        { id = "improved-potential", limit = "mental", level = 1 },
        { id = "flexibility", level = 2 }"#,
    );
    let bonuses = c.power_bonuses(&rules);
    let find = |to: BonusTo| {
        let mut found = bonuses.iter().filter(|b| b.to == to);
        let bonus = found.next().unwrap();
        assert_eq!(found.next(), None);
        (bonus.by, bonus.kind == BonusKind::Threshold, bonus.when)
    };
    let skill = |id| BonusTo::Skill(SkillKey::Active(id, None));
    let plain = |by| (by, false, None);
    assert_eq!(find(BonusTo::Attribute(Attribute::Reaction)), plain(4));
    assert_eq!(find(BonusTo::Stat(&Stat::InitiativeDice)), plain(3));
    assert_eq!(find(BonusTo::Limit(Limit::Mental)), plain(1));
    assert_eq!(find(skill("perception")), plain(3));
    assert_eq!(find(skill("assensing")), plain(1));
    assert_eq!(find(skill("escape-artist")), (-2, true, None));
    assert_eq!(
        find(BonusTo::Situation),
        (2, false, Some("resisting-subdual"))
    );
    assert_eq!(bonuses.len(), 7);

    // No effect of any power is left out.
    for power in &rules.adept_powers {
        let c = adept(&format!("{{ id = \"{}\" }}", power.id));
        let count = c.power_bonuses(&rules).len();
        assert_eq!(count, power.effects.len(), "{}", power.id);
    }
}

#[test]
fn power_threshold_per_level() {
    let rules = rules();
    let magic = "type = \"adept\"\npower = [{ id = \"flexibility\", level = 2 }]";
    let brick = Character::from_toml(&magical(BRICK, magic, "magic = 6\n")).unwrap();
    let pool = brick.dice_pool(&rules, "escape-artist", None).unwrap();
    assert_eq!(of(&pool, BonusKind::Threshold), [(None, -2)]);
}

#[test]
fn augmented_attributes() {
    let rules = rules();
    let adept = |body_level: u8| {
        let powers = format!(
            "{{ id = \"improved-physical-attribute\", attribute = \"body\", level = {body_level} }}, \
             {{ id = \"improved-reflexes\", level = 2 }}"
        );
        let magic = format!("type = \"adept\"\npower = [{powers}]");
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
    assert_eq!(d.astral_initiative, before.astral_initiative);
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
        .find(|q| q.id == quality)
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
    effects(&mut rules, "allergy").clear();
    let pistols = || PoolTarget::Skill(SkillRef::Id("pistols".into()));
    effects(&mut rules, "exceptional-attribute").extend([
        dice(pistols(), 2, None),
        dice(PoolTarget::Attribute(Attribute::Agility), 1, None),
        dice(pistols(), 3, Some("in-darkness")),
    ]);
    // Granted by the elf metatype.
    let perception = PoolTarget::Skill(SkillRef::Id("perception".into()));
    effects(&mut rules, "low-light-vision").push(dice(perception, 1, None));
    let kyra = Character::from_toml(PRIORITY).unwrap();
    let pool = |skill, detail| {
        kyra.dice_pool(&rules, skill, detail)
            .map(|p| (p.base(), p.modifier(), conditional(&p)))
    };
    let darkness = vec![("in-darkness".to_owned(), 3)];
    assert_eq!(pool("pistols", None), Some((12, 3, darkness)));
    assert_eq!(pool("perception", None), Some((11, 1, vec![])));
    // Athletics 2 + Agility 6.
    assert_eq!(pool("gymnastics", None), Some((8, 1, vec![])));
    assert_eq!(pool("archery", None), Some((5, 1, vec![])));
    assert_eq!(
        pool("exotic-ranged-weapon", Some("Grapple gun")),
        Some((7, 1, vec![]))
    );
    assert_eq!(pool("exotic-ranged-weapon", Some("Bow")), None);
    assert_eq!(pool("arcana", None), None);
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
    effects(&mut rules, "exceptional-attribute").extend([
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
fn quality_dice() {
    let mut rules = rules();
    effects(&mut rules, "allergy").clear();
    let picks = concat!(
        "\n[[quality]]\nid = \"catlike\"\n",
        "\n[[quality]]\nid = \"natural-athlete\"\n",
        "\n[[quality]]\nid = \"photographic-memory\"\n",
        "\n[[quality]]\nid = \"toughness\"\n",
        "\n[[quality]]\nid = \"guts\"\n",
        "\n[[quality]]\nid = \"magic-resistance\"\nrating = 3\n",
    );
    let brick = Character::from_toml(&format!("{BRICK}{picks}")).unwrap();
    let modifier = |skill| brick.dice_pool(&rules, skill, None).unwrap().modifier();
    assert_eq!(modifier("sneaking"), 2);
    assert_eq!(modifier("running"), 2);
    assert_eq!(modifier("gymnastics"), 2);
    assert_eq!(modifier("escape-artist"), 0);
    assert_eq!(brick.test_pool(&rules, Test::Memory).modifier(), 2);
    // Body 7 + troll dermal armor 1, Toughness +1.
    let damage = brick.test_pool(&rules, Test::DamageResistance);
    assert_eq!((damage.base(), damage.modifier()), (8, 1));
    let mut situational = situational_of(&brick, &rules);
    situational.sort();
    let expected = [("resisting-fear", 2), ("resisting-spells", 3)];
    assert_eq!(situational, expected.map(|(c, n)| (c.to_owned(), n)));

    let dwarf = Character::from_toml(&BRICK.replacen("troll", "dwarf", 1)).unwrap();
    // Body 7 + Willpower 1, dwarf trait +2.
    let toxin = dwarf.test_pool(&rules, Test::ToxinResistance);
    assert_eq!((toxin.base(), toxin.modifier()), (8, 2));
    let pathogens = [("resisting-pathogens".to_owned(), 2)];
    assert_eq!(situational_of(&dwarf, &rules), pathogens);
}

#[test]
fn conditional_quality_effects() {
    let rules = rules();
    // BRICK has a common, mild allergy.
    let picks = |severity: &str| {
        let picks = "\n[[quality]]\nid = \"juryrigger\"\n\n[[quality]]\nid = \"social-stress\"\n";
        let brick = BRICK.replacen("\"mild\"", &format!("\"{severity}\""), 1);
        Character::from_toml(&format!("{brick}{picks}")).unwrap()
    };
    let exposure = |n| vec![("allergen-exposure".to_owned(), n)];
    let attack = |n| ("allergen-attack".to_owned(), n);

    let mild = picks("mild");
    assert_eq!(
        conditional(&skill_dice(&mild, &rules, "running")),
        exposure(-2)
    );
    assert_eq!(
        conditional(&skill_dice(&mild, &rules, "perception")),
        vec![]
    );
    let surprise = mild.test_pool(&rules, Test::Surprise);
    assert_eq!(conditional(&surprise), exposure(-2));
    // Agility 1 + Body 7.
    assert_eq!(mild.test_pool(&rules, Test::UnsteadyHands).base(), 8);
    assert_eq!(situational_of(&mild, &rules), vec![attack(-1)]);
    let armorer = skill_dice(&mild, &rules, "armorer");
    let juryrigging = Some("juryrigging".to_owned());
    assert_eq!(conditional(&armorer), vec![("juryrigging".to_owned(), 2)]);
    assert_eq!(of(&armorer, BonusKind::Threshold), vec![(juryrigging, -1)]);
    assert_eq!(
        of(&skill_dice(&mild, &rules, "leadership"), BonusKind::Glitch),
        vec![(None, -1)]
    );
    assert_eq!(
        of(&skill_dice(&mild, &rules, "negotiation"), BonusKind::Glitch),
        vec![]
    );

    let severe = picks("severe");
    assert_eq!(conditional(&skill_dice(&severe, &rules, "running")), vec![]);
    let mut situational = situational_of(&severe, &rules);
    situational.sort();
    assert_eq!(situational, [attack(-3), exposure(-4).remove(0)]);
}

#[test]
fn karma_part_dice() {
    let mut rules = rules();
    effects(&mut rules, "allergy").clear();
    let brick = |resists: &str, category: &str| {
        let picks = format!(
            "\n[[quality]]\nid = \"resistance-to-pathogens-toxins\"\n\
             parts = {{ resists = \"{resists}\" }}\n\
             \n[[quality]]\nid = \"home-ground\"\nparts = {{ category = \"{category}\" }}\n"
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
    let expected = dice(&[("chasing-on-home-ground", 2), ("resisting-pathogens", 1)]);
    assert_eq!(situational(&both), expected);
    let sneaking = both.dice_pool(&rules, "sneaking", None).unwrap();
    assert_eq!(
        conditional(&sneaking),
        dice(&[("evading-on-home-ground", 2)])
    );

    let toxins = brick("toxins", "astral-acclimation");
    assert_eq!(toxin(&toxins), 1);
    assert_eq!(situational(&toxins), vec![]);
    assert_eq!(toxin(&brick("pathogens", "digital-turf")), 0);
}

#[test]
fn addiction_effects() {
    let mut rules = rules();
    effects(&mut rules, "allergy").clear();
    let brick = |severity: &str| {
        let pick =
            format!("\n[[quality]]\nid = \"addiction\"\nparts = {{ severity = \"{severity}\" }}\n");
        Character::from_toml(&format!("{BRICK}{pick}")).unwrap()
    };
    let social = |c: &Character| {
        let etiquette = c.dice_pool(&rules, "etiquette", None).unwrap().modifier();
        let tests = [Test::Composure, Test::JudgeIntentions, Test::Memory];
        (etiquette, tests.map(|t| c.test_pool(&rules, t).modifier()))
    };
    let withdrawal = |c: &Character| situational_of(c, &rules);

    assert_eq!(social(&brick("mild")), (0, [0, 0, 0]));
    assert_eq!(
        withdrawal(&brick("mild")),
        vec![("in-withdrawal".to_owned(), -2)]
    );
    assert_eq!(social(&brick("severe")), (-2, [-2, -2, 0]));
    assert_eq!(social(&brick("burnout")), (-3, [-3, -3, 0]));
    assert_eq!(
        withdrawal(&brick("burnout")),
        vec![("in-withdrawal".to_owned(), -6)]
    );
}

#[test]
fn first_impression_and_combat_paralysis() {
    let mut rules = rules();
    effects(&mut rules, "allergy").clear();
    let brick =
        |id: &str| Character::from_toml(&format!("{BRICK}\n[[quality]]\nid = \"{id}\"\n")).unwrap();

    let first = brick("first-impression");
    let etiquette = first.dice_pool(&rules, "etiquette", None).unwrap();
    assert_eq!(etiquette.modifier(), 0);
    assert_eq!(
        conditional(&etiquette),
        vec![("first-meeting".to_owned(), 2)]
    );

    let frozen = brick("combat-paralysis");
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
        vec![(Some("in-combat".to_owned()), 1)]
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
        "\n[[quality]]\nid = \"will-to-live\"\nrating = 2\n",
        "\n[[quality]]\nid = \"low-pain-tolerance\"\n",
        "\n[[quality]]\nid = \"natural-hardening\"\n",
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
        let magic = format!("type = \"adept\"\npower = [{powers}]");
        let text = magical(BRICK, &magic, "magic = 3\n");
        Character::from_toml(&text).unwrap().derived(&rules)
    };
    let (plain, tough) = (
        adept(""),
        adept(r#"{ id = "supernatural-toughness", level = 2 }"#),
    );
    assert_eq!(tough.physical_monitor, plain.physical_monitor + 2);
    assert_eq!(tough.stun_monitor, plain.stun_monitor + 2);
}

#[test]
fn focused_concentration_sustains_up_to_its_rating() {
    let rules = rules();
    let text = "\n[[quality]]\nid = \"focused-concentration\"\nrating = 3\n";
    let mage = magical(BRICK, "type = \"magician\"", "magic = 1\n") + text;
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
        "\n[[quality]]\nid = \"bad-rep\"\n",
        "\n[[quality]]\nid = \"lucky\"\n",
        "\n[[quality]]\nid = \"sinner-layered\"\nparts = { sin = \"criminal\" }\n",
        "\n[[quality]]\nid = \"indomitable\"\nrating = 3\nlimits = { physical = 2, social = 1 }\n",
    );
    let character = with(picks);
    assert_eq!(character.check(&rules), Vec::<String>::new());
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
    let bland = with("\n[[quality]]\nid = \"blandness\"\n").derived(&rules);
    assert_eq!(bland.notoriety, 0);

    let errors = with(&picks.replace("social = 1", "social = 0")).check(&rules);
    assert!(
        errors
            .iter()
            .any(|e| e.contains("`limits` must add up to the rating"))
    );
    let errors = with("\n[[quality]]\nid = \"lucky\"\nlimits = { mental = 1 }\n").check(&rules);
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
    let c = with(&pistols_7, &quality("aptitude", "skill = \"pistols\""));
    assert_eq!(c.check(&rules), Vec::<String>::new());
    assert_eq!(above(&c), Vec::<String>::new());
    let c = with(
        &japanese_7,
        &quality("aptitude", "knowledge = \"Japanese\""),
    );
    assert_eq!(above(&c), Vec::<String>::new());
    let c = with(&japanese_7, &quality("aptitude", "skill = \"pistols\""));
    assert_eq!(above(&c), ["knowledge `Japanese`: above 6"]);
    let grapple = quality(
        "aptitude",
        "skill = \"exotic-ranged-weapon\"\ndetail = \"Grapple gun\"",
    );
    let c = with(&[], &grapple);
    assert_eq!(c.check(&rules), Vec::<String>::new());
    let exotic = |detail| SkillKey::Active("exotic-ranged-weapon", Some(detail));
    assert_eq!(c.skill_max(&rules, exotic("Grapple gun")), 7);
    assert_eq!(c.skill_max(&rules, exotic("Net gun")), 6);

    // Loss of Confidence: -2 dice on the named skill, rated 4 or more.
    let plain = with(&[], "");
    let plain = skill_dice(&plain, &rules, "perception");
    let c = with(
        &[],
        &quality("loss-of-confidence", "skill = \"perception\""),
    );
    let pool = c.dice_pool(&rules, "perception", None).unwrap();
    assert_eq!(pool.modifier(), plain.modifier() - 2);
    let pistols = |c: &Character| c.dice_pool(&rules, "pistols", None).unwrap().modifier();
    assert_eq!(pistols(&c), pistols(&with(&[], "")));
    let low = |c: &Character| {
        let report = c.creation_report(&rules);
        report
            .errors
            .into_iter()
            .any(|e| e.contains("skill rated below 4"))
    };
    assert!(!low(&c));
    assert!(!low(&with(
        &[],
        &quality("loss-of-confidence", "knowledge = \"Seattle gangs\"")
    )));
    let c = with(
        &[],
        &quality("loss-of-confidence", "knowledge = \"English\""),
    );
    assert!(low(&c));
    let grapple = grapple.replace("aptitude", "loss-of-confidence");
    assert!(low(&with(&[], &grapple)));

    let errors = |pick: &str| with(&[], pick).check(&rules);
    let cases = [
        (quality("aptitude", ""), "needs a skill"),
        (quality("lucky", "skill = \"pistols\""), "takes no skill"),
        (
            quality("aptitude", "skill = \"juggling\""),
            "unknown skill `juggling`",
        ),
        (
            quality("aptitude", "skill = \"exotic-ranged-weapon\""),
            "needs a detail",
        ),
        (
            quality("aptitude", "skill = \"pistols\"\ndetail = \"Hold-outs\""),
            "takes no detail",
        ),
        (
            quality("aptitude", "knowledge = \"Klingon\""),
            "no knowledge skill `Klingon`",
        ),
        (
            quality("aptitude", "skill = \"pistols\"\nknowledge = \"Japanese\""),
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
    let slinger = |id: &str| quality(id, "matrix-action = \"brute-force\"");
    let pool = |c: &Character, action| {
        let pool = c.matrix_pool(&rules, action).unwrap();
        (pool.base(), pool.modifier())
    };

    // The test's attribute replaces the skill's linked one (Control Device: Intuition).
    let plain = brick("");
    let attribute = |a| i32::from(plain.attributes[&a]);
    let decker = brick("\n[[skill]]\nid = \"electronic-warfare\"\nrating = 1\n");
    let ew = decker
        .dice_pool(&rules, "electronic-warfare", None)
        .unwrap();
    assert_eq!(
        pool(&decker, "control-device").0 - ew.base(),
        attribute(Attribute::Intuition) - attribute(Attribute::Logic)
    );

    // Codeslinger and Codeblock: +2 / -2 on the named action only.
    for (id, by) in [("codeslinger", 2), ("codeblock", -2)] {
        let c = brick(&slinger(id));
        assert_eq!(c.check(&rules), Vec::<String>::new());
        assert_eq!(pool(&c, "brute-force").1, by);
        assert_eq!(pool(&c, "crash-program").1, 0);
        assert_eq!(
            skill_dice(&c, &rules, "cybercombat").total(),
            skill_dice(&plain, &rules, "cybercombat").total()
        );
    }

    let errors = |pick: &str| brick(pick).check(&rules);
    let cases = [
        (quality("codeslinger", ""), "needs a Matrix action"),
        (slinger("lucky"), "takes no Matrix action"),
        (
            quality("codeslinger", "matrix-action = \"juggling\""),
            "unknown Matrix action `juggling`",
        ),
        (
            quality("codeblock", "matrix-action = \"change-icon\""),
            "Matrix action `change-icon` has no test",
        ),
    ];
    for (pick, error) in cases {
        let errors = errors(&pick);
        assert!(errors.iter().any(|e| e.ends_with(error)), "{errors:?}");
    }

    // Ruling (user): only a character with Resonance erases Matrix signatures.
    let erase = quality("codeslinger", "matrix-action = \"erase-matrix-signature\"");
    let c = brick(&erase);
    assert_eq!(c.matrix_pool(&rules, "erase-matrix-signature"), None);
    assert!(
        c.creation_report(&rules).errors.contains(
            &"matrix action `erase-matrix-signature`: not available to mundanes".to_owned()
        )
    );
    let techno = magical(BRICK, "type = \"technomancer\"", "resonance = 3\n");
    let c = Character::from_toml(&format!("{techno}{erase}")).unwrap();
    assert_eq!(pool(&c, "erase-matrix-signature").1, 2);
    assert!(
        !c.creation_report(&rules)
            .errors
            .iter()
            .any(|e| e.starts_with("matrix action"))
    );
}

/// Mega Pulse, Core p.108; Resonance left out.
#[test]
fn derived_matches_core_sample() {
    let character = Character::from_toml(
        r#"name = "Mega Pulse"
metatype = "human"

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
            astral_initiative: Initiative { base: 8, dice: 2 },
            physical_limit: 4,
            mental_limit: 5,
            social_limit: 5,
            physical_monitor: 10,
            stun_monitor: 10,
            overflow: 3,
            lift: 45,
            carry: 30,
            walk: 4,
            run: 8,
            armor: 0,
            hardened_armor: 0,
            hardened_mystic_armor: 0,
            reach: 0,
            biofeedback_filtering: 0,
            wound_interval: 3,
            wound_boxes_ignored: 0,
            wound_boxes_shared: 0,
            no_wound_modifiers: false,
            notoriety: 0,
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
        let magic = format!("type = \"magician\"\n{tradition}");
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
    let (pool, willpower, logic, _) = drain("tradition = \"hermetic\"");
    assert_eq!(pool, willpower + logic);
    let (pool, willpower, _, charisma) = drain("tradition = \"shamanic\"");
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
fn spirit_qualities() {
    let rules = rules();
    let skills: String = ["summoning", "binding", "banishing"]
        .map(|id| format!("\n[[skill]]\nid = \"{id}\"\nrating = 1\n"))
        .concat();
    let magician = magical(
        BRICK,
        "type = \"magician\"\ntradition = \"hermetic\"",
        "magic = 1\n",
    );
    let quality = |id: &str, pick: &str| format!("\n[[quality]]\nid = \"{id}\"\n{pick}\n");
    let fire = |id: &str| quality(id, "spirit = \"fire\"");
    let mage = |picks: &str| Character::from_toml(&format!("{magician}{skills}{picks}")).unwrap();
    let plain = mage("");
    fn against<'a>(c: &'a Character, rules: &'a Rules, skill: &str, spirit: &str) -> DicePool<'a> {
        c.spirit_pool(rules, skill, spirit).unwrap()
    }

    // Affinity: +1 Binding and +1 service against the type only.
    let affinity = mage(&fire("spirit-affinity"));
    assert_eq!(affinity.check(&rules), Vec::<String>::new());
    assert_eq!(against(&affinity, &rules, "binding", "fire").modifier(), 1);
    assert_eq!(
        against(&affinity, &rules, "binding", "air"),
        against(&plain, &rules, "binding", "air")
    );
    assert_eq!(
        against(&affinity, &rules, "summoning", "fire").modifier(),
        0
    );
    // The skill alone names it without counting it.
    let binding = skill_dice(&affinity, &rules, "binding");
    assert_eq!(
        binding.total(),
        skill_dice(&plain, &rules, "binding").total()
    );
    assert_eq!(binding.bonuses.len(), 1);
    assert_eq!(binding.bonuses[0].scope, Scope::Spirit("fire"));
    assert_eq!(skill_dice(&affinity, &rules, "summoning").bonuses, []);
    assert_eq!(affinity.spirit_services(&rules, "fire"), 1);
    assert_eq!(affinity.spirit_services(&rules, "air"), 0);

    // Bane: -2 to summon and bind, the spirit +2 to resist banishing.
    let bane = mage(&fire("spirit-bane"));
    assert_eq!(bane.check(&rules), Vec::<String>::new());
    assert_eq!(against(&bane, &rules, "summoning", "fire").modifier(), -2);
    assert_eq!(against(&bane, &rules, "binding", "fire").modifier(), -2);
    let banishing = against(&bane, &rules, "banishing", "fire");
    assert_eq!(
        (banishing.modifier(), of(&banishing, BonusKind::Opposed)),
        (0, vec![(None, 2)])
    );
    assert_eq!(
        of(
            &against(&bane, &rules, "banishing", "air"),
            BonusKind::Opposed
        ),
        []
    );
    assert_eq!(bane.spirit_services(&rules, "fire"), 0);

    let errors = |pick: &str| mage(pick).check(&rules);
    let cases = [
        (quality("spirit-affinity", ""), "needs a spirit type"),
        (
            quality("lucky", "spirit = \"fire\""),
            "takes no spirit type",
        ),
        (
            quality("spirit-bane", "spirit = \"watcher\""),
            "unknown spirit type `watcher`",
        ),
    ];
    for (pick, error) in cases {
        let errors = errors(&pick);
        assert!(errors.iter().any(|e| e.ends_with(error)), "{errors:?}");
    }

    // Ruling (user, Q5): both qualities only on different types.
    let same = "spirit affinity and spirit bane: both on spirit type `fire`".to_owned();
    let both = |bane: &str| {
        let picks = format!(
            "{}{}",
            fire("spirit-affinity"),
            quality("spirit-bane", bane)
        );
        mage(&picks).creation_report(&rules).errors.contains(&same)
    };
    assert!(both("spirit = \"fire\""));
    assert!(!both("spirit = \"water\""));
}

#[test]
fn mentor_adept_powers() {
    let rules = rules();
    let adept = |kind: &str, mentor: &str, powers: &str| {
        let magic = format!("type = \"{kind}\"\npower = [{powers}]");
        let text = magical(BRICK, &magic, "magic = 3\n");
        let pick = format!("\n[[quality]]\nid = \"mentor-spirit\"\nmentor = \"{mentor}\"\n");
        Character::from_toml(&format!("{text}{pick}")).unwrap()
    };
    let free = r#"{ id = "rapid-healing", level = 1, mentor = true }"#;
    let fine = |c: &Character| assert_eq!(c.check(&rules), Vec::<String>::new());

    // Free levels cost no Power Points and stack with bought ones (ruling Q8).
    let bear = adept("adept", "bear", free);
    fine(&bear);
    assert_eq!(bear.power_points(&rules), (0.0, 3.0));
    let report = bear.creation_report(&rules);
    assert!(!report.warnings.iter().any(|w| w.starts_with("free power")));
    let stacked = adept(
        "adept",
        "bear",
        &format!(r#"{free}, {{ id = "rapid-healing", level = 2 }}"#),
    );
    fine(&stacked);
    assert_eq!(stacked.power_points(&rules), (1.0, 3.0));
    let bought = &stacked.magic.as_ref().unwrap().powers[1];
    assert_eq!(stacked.stacked_level(bought), 3);
    assert_eq!(stacked.power_level_max(&rules, bought), 2);
    let over = adept(
        "adept",
        "bear",
        &format!(r#"{free}, {{ id = "rapid-healing", level = 3 }}"#),
    );
    let errors = over.creation_report(&rules).errors;
    let capped = "power `rapid-healing`: level 4, at most Magic 3".to_owned();
    assert_eq!(
        errors.iter().filter(|e| **e == capped).count(),
        1,
        "{errors:?}"
    );
    // Mystic adepts on the adept side get them too, without bought Power Points.
    let mystic = adept(
        "mystic-adept\"\ntradition = \"hermetic",
        "bear\"\nside = \"adept",
        free,
    );
    fine(&mystic);
    assert_eq!(mystic.power_points(&rules).0, 0.0);
    // Unpicked free power: a warning.
    let report = adept("adept", "bear", "").creation_report(&rules);
    assert!(
        report
            .warnings
            .contains(&"free power `rapid-healing` not picked".to_owned()),
        "{:?}",
        report.warnings
    );
    let report = adept("adept", "raven", "").creation_report(&rules);
    let either = "free power `traceless-walk` or `voice-control` not picked";
    assert!(report.warnings.contains(&either.to_owned()));

    for (mentor, powers) in [
        (
            "dog",
            r#"{ id = "improved-sense", detail = "smell", mentor = true }, { id = "improved-sense", detail = "hearing", mentor = true }"#,
        ),
        ("raven", r#"{ id = "traceless-walk", mentor = true }"#),
        (
            "raven",
            r#"{ id = "voice-control", level = 1, mentor = true }"#,
        ),
        (
            "fire-bringer\"\nskill = \"artisan",
            r#"{ id = "improved-ability", skill = "sneaking", level = 1, mentor = true }"#,
        ),
        (
            "sea",
            r#"{ id = "improved-ability", skill = "swimming", level = 1, mentor = true }"#,
        ),
        (
            "seducer",
            r#"{ id = "improved-ability", skill = "con", level = 1, mentor = true }"#,
        ),
        (
            "wise-warrior\"\nskill = \"leadership",
            r#"{ id = "improved-ability", skill = "pistols", level = 1, mentor = true }"#,
        ),
        (
            "wolf",
            r#"{ id = "attribute-boost", attribute = "agility", level = 2, mentor = true }"#,
        ),
    ] {
        let c = adept("adept", mentor, powers);
        assert_eq!(c.check(&rules), Vec::<String>::new(), "{mentor}: {powers}");
        assert!(
            !c.creation_report(&rules)
                .warnings
                .iter()
                .any(|w| w.starts_with("free power"))
        );
    }

    let not_free = "not a free power of the mentor or tradition";
    for (kind, mentor, powers, error) in [
        (
            "adept",
            "bear",
            r#"{ id = "rapid-healing", level = 2, mentor = true }"#,
            not_free,
        ),
        (
            "adept",
            "bear",
            r#"{ id = "combat-sense", level = 1, mentor = true }"#,
            not_free,
        ),
        ("magician\"\ntradition = \"hermetic", "bear", free, not_free),
        ("adept", "bear", &format!("{free}, {free}"), not_free),
        (
            "adept",
            "fire-bringer\"\nskill = \"artisan",
            r#"{ id = "improved-ability", skill = "pistols", level = 1, mentor = true }"#,
            not_free,
        ),
        (
            "adept",
            "sea",
            r#"{ id = "improved-ability", skill = "sneaking", level = 1, mentor = true }"#,
            not_free,
        ),
        (
            "adept",
            "wolf",
            r#"{ id = "attribute-boost", attribute = "strength", level = 2, mentor = true }"#,
            not_free,
        ),
        // Ruling Q4: two different senses.
        (
            "adept",
            "dog",
            r#"{ id = "improved-sense", detail = "smell", mentor = true }, { id = "improved-sense", detail = "smell", mentor = true }"#,
            "listed twice",
        ),
        // Bought once: nothing to stack.
        (
            "adept",
            "shark",
            r#"{ id = "killing-hands", mentor = true }, { id = "killing-hands" }"#,
            "listed twice",
        ),
    ] {
        let errors = adept(kind, mentor, powers).check(&rules);
        assert!(
            errors.iter().any(|e| e.ends_with(error)),
            "{mentor} {powers}: {errors:?}"
        );
    }
}

#[test]
fn tradition_effects() {
    let rules = rules();
    let skills: String = ["spellcasting", "summoning"]
        .map(|id| format!("\n[[skill]]\nid = \"{id}\"\nrating = 1\n"))
        .concat();
    let magician = |tradition: &str| {
        let magic = format!("type = \"magician\"\ntradition = \"{tradition}\"");
        let text = magical(BRICK, &magic, "magic = 1\n");
        Character::from_toml(&format!("{text}{skills}")).unwrap()
    };
    let summon = |c: &Character, t| c.spirit_pool(&rules, "summoning", t).unwrap().modifier();
    let spell = |c: &Character, category| {
        c.spell_pool(&rules, "spellcasting", category)
            .unwrap()
            .modifier()
    };

    let ancestor = magician("shamanic-ancestor");
    assert_eq!(
        (summon(&ancestor, "man"), summon(&ancestor, "beasts")),
        (2, -2)
    );
    // Also a type outside the tradition's list.
    assert_eq!(summon(&ancestor, "guardian"), -2);
    let summoning = ancestor.dice_pool(&rules, "summoning", None).unwrap();
    assert_eq!(summoning.modifier(), 0);
    let missionist = magician("missionist");
    assert_eq!(spell(&missionist, SpellCategory::Health), 2);
    assert_eq!(spell(&missionist, SpellCategory::Combat), -2);
    let elder = magician("elder-god");
    assert_eq!(elder.test_pool(&rules, Test::Drain).modifier(), -2);
    let hermetic = magician("hermetic");
    assert_eq!(summon(&hermetic, "man"), 0);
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
        let warnings = c.creation_report(&rules).warnings.into_iter();
        warnings.filter(|w| w.starts_with("tradition:")).collect()
    };
    let unpicked = |id: &str| [format!("tradition: free quality `{id}` not picked")];

    // Free once the requirements are met, and only for the tradition's followers.
    let vexcraft = quality("vexcraft");
    let trained = skill("disenchanting") + &vexcraft;
    let westphalian = "christian-theurgy-westphalian";
    assert_eq!(costs(&character("magician", westphalian, &trained)), (0, 0));
    assert_eq!(costs(&character("magician", "hermetic", &trained)), (7, 0));
    let unmet = "quality `vexcraft`: requirements not met".to_owned();
    let untrained = character("magician", westphalian, &vexcraft);
    assert!(untrained.creation_report(&rules).errors.contains(&unmet));
    assert!(warnings(&character("magician", westphalian, "")).is_empty());
    let trained = character("magician", westphalian, &skill("disenchanting"));
    assert_eq!(warnings(&trained), unpicked("vexcraft"));

    // A negative one gives no Karma.
    let shaman = character(
        "magician",
        "shamanic-traditionalist",
        &quality("code-of-honor"),
    );
    assert_eq!((costs(&shaman), warnings(&shaman)), ((0, 0), vec![]));

    // The mentor of a Way takes the free Mentor Spirit quality's place.
    let druid = |rest: &str| character("adept", "druidic-traditionalist", rest);
    assert_eq!(warnings(&druid("")), unpicked("mentor-spirit"));
    for id in ["mentor-spirit", "beasts-way"] {
        let picked = druid(&(quality(id) + "mentor = \"bear\"\n"));
        assert!(warnings(&picked).is_empty(), "{id}");
        assert_eq!(costs(&picked).0 == 0, id == "mentor-spirit");
    }

    // One mastery quality of up to 5 Karma.
    let romani = |rest: &str| character("magician", "romani", rest);
    let none = ["tradition: free mastery quality of up to 5 Karma not picked"];
    assert_eq!(warnings(&romani("")), none);
    assert_eq!(warnings(&romani(&vexcraft)), none);
    assert_eq!(costs(&romani(&vexcraft)), (7, 0));
    let two = romani(&(quality("spiritual-lodge") + &quality("spiritual-pilgrim")));
    assert_eq!((costs(&two), warnings(&two)), ((5, 0), vec![]));
}

#[test]
fn tradition_free_power() {
    let rules = rules();
    let berserker = |kind: &str, mentor: &str, powers: &str| {
        let magic =
            format!("type = \"{kind}\"\ntradition = \"norse-berserker\"\npower = [{powers}]");
        let text = magical(BRICK, &magic, "magic = 5\n");
        Character::from_toml(&format!("{text}\n{mentor}")).unwrap()
    };
    let berserk = r#"{ id = "berserk", mentor = true }"#;
    let hunt =
        "[[quality]]\nid = \"mentor-spirit\"\nmentor = \"wild-hunt\"\nskill = \"intimidation\"";
    // The Wild Hunt grants it too: still one pick.
    for mentor in ["", hunt] {
        assert_eq!(
            berserker("adept", mentor, "").mentor_powers(&rules).1.len(),
            1
        );
        let picked = berserker("adept", mentor, berserk);
        let (extra, left) = picked.mentor_powers(&rules);
        assert!(extra.is_empty() && left.is_empty(), "{mentor}");
        assert_eq!(picked.power_points(&rules).0, 0.0);
    }
    // For adepts only.
    let mystic = berserker("mystic-adept", "", berserk);
    assert_eq!(mystic.mentor_powers(&rules).0.len(), 1);
}

/// An adept or mystic adept with Magic 5, qualities as TOML tables.
fn on_way(kind: &str, qualities: &str, powers: &str) -> Character {
    let magic = format!("type = \"{kind}\"\npower = [{powers}]");
    let text = magical(BRICK, &magic, "magic = 5\n");
    Character::from_toml(&format!(
        "{text}\n{qualities}\n[rules]\nbooks = [\"sg\", \"sota-adl\"]\n"
    ))
    .unwrap()
}

#[test]
fn way_discounts() {
    let rules = rules();
    let way = |id: &str| format!("[[quality]]\nid = \"{id}\"\n");
    let errors = |c: &Character| c.check(&rules).join("; ");
    let warrior = |powers: &str| on_way("adept", &way("warriors-way"), powers);

    // Half of one level: 3 x 0.5 - 0.25, and 1 - 0.5.
    let powers = r#"{ id = "combat-sense", level = 3, way = true }, { id = "counterstrike", level = 1, way = true }"#;
    let fine = warrior(powers);
    assert_eq!(errors(&fine), "");
    assert_eq!(fine.power_points(&rules), (1.75, 5.0));
    // Magic 5 allows two discounts.
    let too_many = |c: &Character| {
        let errors = c.creation_report(&rules).errors;
        errors.contains(&"Way discounts: 3, at most 2".to_owned())
    };
    assert!(!too_many(&fine));
    let third = r#"{ id = "missile-mastery", way = true }"#;
    assert!(too_many(&warrior(&format!("{powers}, {third}"))));

    let ability = |skill: &str| {
        warrior(&format!(
            r#"{{ id = "improved-ability", level = 1, skill = "{skill}", way = true }}"#
        ))
    };
    assert_eq!(errors(&ability("blades")), "");
    let unlisted = "Way discount: not on the Way's list";
    assert!(errors(&ability("sneaking")).contains(unlisted));
    let potential = |limit: &str| {
        warrior(&format!(
            r#"{{ id = "improved-potential", level = 1, limit = "{limit}", way = true }}"#
        ))
    };
    assert_eq!(errors(&potential("physical")), "");
    assert!(errors(&potential("social")).contains(unlisted));
    // 0.25 Power Points are never halved, nor are the mentor's free powers.
    let cheap = on_way(
        "adept",
        &way("magicians-way"),
        r#"{ id = "linguistics", way = true }"#,
    );
    assert!(errors(&cheap).contains("cost cannot be halved"));
    let magicians = |power: &str| errors(&on_way("adept", &way("magicians-way"), power));
    assert_eq!(magicians(r#"{ id = "skate", way = true }"#), "");
    assert!(magicians(r#"{ id = "improved-reflexes", level = 1, way = true }"#).contains("halved"));
    let none = on_way("adept", "", r#"{ id = "skate", way = true }"#);
    assert!(errors(&none).contains("no Way to discount it"));

    // The Spiritual Way: one power from another Way's list.
    let spiritual = |powers: &str| {
        let quality = way("spiritual-way") + "mentor = \"mountain\"\n";
        errors(&on_way("adept", &quality, powers))
    };
    let skate = r#"{ id = "skate", way = true }"#;
    let magic_sense = r#"{ id = "magic-sense", way = true }"#;
    assert_eq!(spiritual(&format!("{skate}, {magic_sense}")), "");
    assert!(spiritual(&format!("{skate}, {third}")).contains("only one power from another"));
    let nowhere = r#"{ id = "smashing-blow", way = true }"#;
    assert!(spiritual(nowhere).contains(unlisted));

    let two = way("warriors-way") + &way("athletes-way");
    let report = on_way("adept", &two, "").creation_report(&rules);
    assert!(report.errors.contains(&"only one Way at a time".to_owned()));
}

#[test]
fn ways_bring_a_mentor() {
    let rules = rules();
    let way =
        |id: &str, mentor: &str| format!("[[quality]]\nid = \"{id}\"\nmentor = \"{mentor}\"\n");
    let free = r#"{ id = "traceless-walk", mentor = true }, { id = "voice-control", level = 1, mentor = true }"#;
    // Pure adepts get both alternatives, mystic adepts both advantages (SG-DE p.208 errata).
    let adept = on_way("adept", &way("beasts-way", "raven"), free);
    assert_eq!(adept.check(&rules), Vec::<String>::new());
    let mystic = "mystic-adept\"\ntradition = \"hermetic";
    let bear = r#"{ id = "rapid-healing", level = 1, mentor = true }"#;
    let both = on_way(mystic, &way("beasts-way", "bear"), bear);
    assert_eq!(both.check(&rules), Vec::<String>::new());
    let healing = |c: &Character| {
        let pool = c.spell_pool(&rules, "spellcasting", SpellCategory::Health);
        pool.map(|p| p.modifier())
    };
    let plain = on_way(mystic, "", "");
    assert_eq!(healing(&both), healing(&plain).map(|dice| dice + 2));
    assert_eq!(both.mentor_powers(&rules).1.len(), 0);

    let mountain = on_way("adept", &way("beasts-way", "mountain"), "");
    let problem = "quality `beasts-way`: mentor `mountain` is no animal".to_owned();
    assert!(mountain.check(&rules).contains(&problem));
    let twice = way("spiritual-way", "bear") + &way("mentor-spirit", "cat");
    let report = on_way("adept", &twice, "").creation_report(&rules);
    let problem = "only one mentor spirit at a time".to_owned();
    assert!(report.errors.contains(&problem));
}

#[test]
fn mentor_points_split() {
    let rules = rules();
    let follower = |kind: &str, quality: &str, mentor: &str, powers: &str| {
        let pick = format!("[[quality]]\nid = \"{quality}\"\nmentor = \"{mentor}\"\n");
        on_way(kind, &pick, powers)
    };
    let power = |rest: &str| format!("{{ id = {rest}, mentor = true }}");
    let armor = |n: u8| power(&format!("\"mystic-armor\", level = {n}"));
    let pain = |n: u8| power(&format!("\"pain-resistance\", level = {n}"));
    let limit = |l: &str, n: u8| {
        power(&format!(
            "\"improved-potential\", limit = \"{l}\", level = {n}"
        ))
    };
    let accuracy = |s: &str| power(&format!("\"enhanced-accuracy\", skill = \"{s}\""));
    let resistance = power("\"spell-resistance\", level = 1");

    // Mentor, powers, entries it doesn't give, entries left.
    let cases = [
        ("berserker", vec![armor(2)], 0, 0),
        ("berserker", vec![armor(1), pain(1)], 0, 0),
        ("berserker", vec![armor(1)], 0, 1),
        ("berserker", vec![armor(2), pain(1)], 1, 0),
        ("berserker", vec![armor(3)], 1, 1),
        ("chaos", vec![limit("mental", 2)], 0, 0),
        ("chaos", vec![limit("mental", 1), limit("social", 1)], 0, 0),
        (
            "moon-goddess",
            vec![accuracy("pistols"), accuracy("blades")],
            0,
            0,
        ),
        ("moon-goddess", vec![resistance.clone()], 0, 0),
        (
            "moon-goddess",
            vec![accuracy("pistols"), resistance.clone()],
            1,
            1,
        ),
    ];
    let boost = |attribute: &str| {
        power(&format!(
            "\"attribute-boost\", attribute = \"{attribute}\", level = 2"
        ))
    };
    let motion = power("\"motion-sense\"");
    let more = [
        ("marmot", vec![boost("reaction")], 0, 0),
        ("marmot", vec![motion.clone()], 0, 0),
        ("marmot", vec![boost("strength")], 1, 1),
        ("marmot", vec![boost("reaction"), motion], 1, 0),
    ];
    for (mentor, powers, extra, left) in cases.into_iter().chain(more) {
        let c = follower("adept", "mentor-spirit", mentor, &powers.join(", "));
        let (not_given, free) = c.mentor_powers(&rules);
        assert_eq!(
            (not_given.len(), free.len()),
            (extra, left),
            "{mentor}: {powers:?}"
        );
        assert_eq!(c.check(&rules).len(), extra, "{:?}", c.check(&rules));
    }

    // The levels still on offer.
    let half = follower("adept", "mentor-spirit", "berserker", &armor(1));
    let pain_resistance = rules
        .adept_powers
        .iter()
        .find(|p| p.id == "pain-resistance")
        .unwrap();
    let left = half.mentor_powers(&rules).1;
    assert_eq!(left[0].levels(pain_resistance), [Some(1)]);
    // Pure adepts on a Way get every alternative.
    let both = [accuracy("pistols"), resistance, accuracy("blades")].join(", ");
    let way = follower("adept", "spiritual-way", "moon-goddess", &both);
    let (extra, left) = way.mentor_powers(&rules);
    assert_eq!((extra.len(), left.len()), (0, 0));
    // But none twice instead of another.
    let skills = ["pistols", "blades", "clubs", "longarms"];
    let four = skills.map(accuracy).join(", ");
    let way = follower("adept", "spiritual-way", "moon-goddess", &four);
    let (extra, left) = way.mentor_powers(&rules);
    assert_eq!(extra.len(), 2);
    assert_eq!(left[0].powers, ["spell-resistance"]);
}

#[test]
fn mentor_powers_from_other_books() {
    let rules = rules();
    for (mentor, power) in [
        ("green-man", r#"id = "rooting", level = 2"#),
        ("boar", r#"id = "rooting", level = 2"#),
        ("giraffe", r#"id = "piercing-senses", level = 2"#),
        (
            "whale\"\nskill = \"swimming",
            r#"id = "iron-lungs", level = 2"#,
        ),
        ("adversary", r#"id = "iron-will", level = 1"#),
        (
            "tohu-wa-bohu\"\nskill = \"intimidation",
            r#"id = "adept-accident""#,
        ),
    ] {
        let magic = format!("type = \"adept\"\npower = [{{ {power}, mentor = true }}]");
        let text = magical(BRICK, &magic, "magic = 3\n");
        let c = Character::from_toml(&format!(
            "{text}\n[[quality]]\nid = \"mentor-spirit\"\nmentor = \"{mentor}\"\n\n[rules]\nbooks = [\"fa\", \"hs\", \"ht\", \"ssp\"]\n"
        ))
        .unwrap();
        assert_eq!(c.check(&rules), Vec::<String>::new(), "{mentor}");
        let warnings = c.creation_report(&rules).warnings;
        assert!(!warnings.iter().any(|w| w.starts_with("free power")));
    }
}

#[test]
fn mentor_choices_and_requirements() {
    let rules = rules();
    let follower = |magic: &str, pick: &str| {
        let text = magical(BRICK, magic, "magic = 1\n");
        Character::from_toml(&format!(
            "{text}\n[[skill]]\nid = \"summoning\"\nrating = 1\n\n[[quality]]\nid = \"mentor-spirit\"\n{pick}\n\n[rules]\nbooks = [\"sg\", \"fa\"]\n"
        ))
        .unwrap()
    };
    let magician = |tradition: &str, pick: &str| {
        follower(
            &format!("type = \"magician\"\ntradition = \"{tradition}\""),
            pick,
        )
    };

    // One alternative of the magician advantage.
    let oak = magician("hermetic", "mentor = \"oak\"\nadvantage = \"air\"");
    assert_eq!(oak.check(&rules), Vec::<String>::new());
    let summon = |t| oak.spirit_pool(&rules, "summoning", t).unwrap().modifier();
    assert_eq!((summon("air"), summon("plant")), (2, 0));
    let adept = "type = \"adept\"";
    for (c, error) in [
        (
            magician("hermetic", "mentor = \"oak\""),
            "needs a magician advantage",
        ),
        (
            magician("hermetic", "mentor = \"oak\"\nadvantage = \"fire\""),
            "unknown magician advantage `fire`",
        ),
        (
            magician("hermetic", "mentor = \"moon\"\nadvantage = \"air\""),
            "takes no magician advantage",
        ),
        (
            follower(adept, "mentor = \"oak\"\nadvantage = \"air\""),
            "takes no magician advantage",
        ),
    ] {
        let errors = c.check(&rules);
        assert!(errors.iter().any(|e| e.ends_with(error)), "{errors:?}");
    }

    let unmet = |c: &Character| {
        let errors = c.creation_report(&rules).errors;
        errors
            .iter()
            .any(|e| e.starts_with("mentor `") && e.ends_with("requirements not met"))
    };
    assert!(!unmet(&oak));
    let mut frail = magician("hermetic", "mentor = \"oak\"\nadvantage = \"air\"");
    frail.attributes.insert(Attribute::Body, 3);
    assert!(unmet(&frail));
    assert!(unmet(&magician("hermetic", "mentor = \"planar-entity\"")));
    let planar = magician("planar", "mentor = \"planar-entity\"");
    assert!(!unmet(&planar));
    assert!(unmet(&magician("tarot", "mentor = \"arcana\"")));
    assert!(!unmet(&magician("hermetic", "mentor = \"arcana\"")));

    // A mentor's free power waives its prerequisite (Killing Hands), a bought one doesn't.
    let strike = |free: &str| {
        let power = format!("{{ id = \"elemental-strike\", element = \"electricity\"{free} }}");
        let magic = format!("type = \"adept\"\npower = [{power}]");
        let c = follower(&magic, "mentor = \"electro-marten\"\nskill = \"hardware\"");
        let needs = "power `elemental-strike`: requirements not met".to_owned();
        (
            c.check(&rules),
            c.creation_report(&rules).errors.contains(&needs),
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
    let mut oracle = magician("hermetic", "mentor = \"oracle\"");
    oracle.attributes.insert(Attribute::Intuition, 5);
    let expected = sum(&oracle, [Attribute::Intuition, Attribute::Willpower]);
    assert_eq!(base(&oracle), expected);
    let mut moon = magician("hermetic", "mentor = \"moon\"");
    moon.attributes.insert(Attribute::Intuition, 5);
    let expected = sum(&moon, [Attribute::Charisma, Attribute::Willpower]);
    assert_eq!(base(&moon), expected);

    // No warning for a mentor without a modelled magician advantage.
    let aspected = "type = \"aspected-magician\"\naspect = \"sorcery\"\ntradition = \"planar\"";
    let report = follower(aspected, "mentor = \"planar-entity\"").creation_report(&rules);
    assert!(!report.warnings.iter().any(|w| w.starts_with("mentor `")));
}

#[test]
fn mentor_spirits() {
    let rules = rules();
    let skills: String = ["spellcasting", "summoning", "sneaking", "gymnastics", "con"]
        .map(|id| format!("\n[[skill]]\nid = \"{id}\"\nrating = 1\n"))
        .concat();
    let follower = |magic: &str, pick: &str| {
        let text = magical(BRICK, magic, "magic = 1\n");
        let pick = format!("\n[[quality]]\nid = \"mentor-spirit\"\n{pick}\n");
        Character::from_toml(&format!("{text}{skills}{pick}")).unwrap()
    };
    let magician = |pick: &str| follower("type = \"magician\"\ntradition = \"hermetic\"", pick);
    let spell = |c: &Character, category| {
        c.spell_pool(&rules, "spellcasting", category)
            .unwrap()
            .modifier()
    };

    // All + magician advantage; the category bonus only for its spells.
    let bear = magician("mentor = \"bear\"");
    assert_eq!(bear.check(&rules), Vec::<String>::new());
    assert_eq!(bear.test_pool(&rules, Test::DamageResistance).modifier(), 2);
    assert_eq!(spell(&bear, SpellCategory::Health), 2);
    assert_eq!(spell(&bear, SpellCategory::Combat), 0);
    let plain = magician("mentor = \"wolf\"");
    assert_eq!(
        skill_dice(&bear, &rules, "spellcasting").total(),
        skill_dice(&plain, &rules, "spellcasting").total()
    );
    // Magician advantage on spirits of the type.
    let eagle = magician("mentor = \"eagle\"");
    let summon = |c: &Character, t| c.spirit_pool(&rules, "summoning", t).unwrap().modifier();
    assert_eq!((summon(&eagle, "air"), summon(&eagle, "fire")), (2, 0));
    // Disadvantage: the granted Allergy with its parts (common, mild), on top of
    // the fixture's own Allergy.
    let exposure = |c: &Character| conditional(&skill_dice(c, &rules, "sneaking"));
    let mut expected = exposure(&plain);
    expected.push(("allergen-exposure".to_owned(), -2));
    assert_eq!(exposure(&eagle), expected);
    // A chosen All skill from the mentor's list.
    let cat = magician("mentor = \"cat\"\nskill = \"gymnastics\"");
    assert_eq!(cat.check(&rules), Vec::<String>::new());
    let pool = |c: &Character, s| c.dice_pool(&rules, s, None).unwrap().modifier();
    assert_eq!((pool(&cat, "gymnastics"), pool(&cat, "sneaking")), (2, 0));

    // Adepts get no magician advantage; mystic adepts the side picked.
    let adept = follower("type = \"adept\"", "mentor = \"bear\"");
    assert_eq!(adept.check(&rules), Vec::<String>::new());
    assert_eq!(spell(&adept, SpellCategory::Health), 0);
    assert_eq!(
        adept.test_pool(&rules, Test::DamageResistance).modifier(),
        2
    );
    let mystic = |side: &str| {
        let magic = "type = \"mystic-adept\"\ntradition = \"hermetic\"";
        follower(magic, &format!("mentor = \"bear\"\n{side}"))
    };
    assert_eq!(
        spell(&mystic("side = \"magician\""), SpellCategory::Health),
        2
    );
    assert_eq!(spell(&mystic("side = \"adept\""), SpellCategory::Health), 0);

    let errors = |c: Character| c.check(&rules);
    let cases = [
        (magician(""), "needs a mentor"),
        (magician("mentor = \"owl\""), "unknown mentor `owl`"),
        (magician("mentor = \"cat\""), "needs a skill"),
        (
            magician("mentor = \"cat\"\nskill = \"con\""),
            "the mentor does not offer skill `con`",
        ),
        (
            magician("mentor = \"cat\"\nknowledge = \"Cats\""),
            "the mentor offers no knowledge skill",
        ),
        (
            magician("mentor = \"bear\"\nskill = \"con\""),
            "takes no skill",
        ),
        (
            magician("mentor = \"bear\"\nside = \"adept\""),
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
        "{BRICK}\n[[quality]]\nid = \"lucky\"\nmentor = \"bear\"\n"
    ))
    .unwrap();
    assert!(errors(lucky).iter().any(|e| e.ends_with("takes no mentor")));

    // Ruling Q3: aspected magicians get the magician advantage, flagged when unusable.
    let follow_as = |mentor: &str, aspect: &str| {
        let magic = format!(
            "type = \"aspected-magician\"\naspect = \"{aspect}\"\ntradition = \"hermetic\""
        );
        follower(&magic, &format!("mentor = \"{mentor}\""))
    };
    let aspected = |aspect: &str| follow_as("bear", aspect);
    let warned = |c: Character| {
        c.creation_report(&rules)
            .warnings
            .iter()
            .any(|w| w.contains("magician advantage unusable"))
    };
    assert_eq!(spell(&aspected("sorcery"), SpellCategory::Health), 2);
    assert!(!warned(aspected("sorcery")));
    assert!(!warned(aspected("enchanting")));
    assert!(warned(aspected("conjuring")));

    // Boar: an extra service from every spirit type, usable by conjurers only.
    let boar = magician("mentor = \"boar\"");
    assert_eq!(boar.spirit_services(&rules, "fire"), 1);
    assert_eq!(boar.spirit_services(&rules, "guardian"), 1);
    assert_eq!(bear.spirit_services(&rules, "fire"), 0);
    assert!(!warned(follow_as("boar", "conjuring")));
    assert!(warned(follow_as("boar", "sorcery")));
}

#[test]
fn bonuses_name_their_source() {
    let rules = rules();
    let picks = "\n[[quality]]\nid = \"catlike\"\n[[gear]]\nid = \"vision/glasses\"\nrating = 3\n\
        [[gear.with]]\nid = \"vision/enhancement\"\nrating = 2\n";
    let magic = r#"type = "adept"
power = [{ id = "improved-ability", skill = "sneaking", level = 2 }, { id = "improved-potential", limit = "physical", level = 1 }]"#;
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
    let sneaking = skill_dice(&c, &rules, "sneaking");
    let expected = [named("catlike", 2), named("improved-ability", 2)];
    assert_eq!(names(&sneaking.bonuses), expected);
    // Agility 1, untrained.
    let base = [
        (BasePart::Attribute(Attribute::Agility), 1),
        (BasePart::Defaulting, -1),
    ];
    assert_eq!(sneaking.base, base);
    assert_eq!(sneaking.total(), 4);

    let physical = c.limit(&rules, Limit::Physical);
    assert_eq!(names(&physical.bonuses), [named("improved-potential", 1)]);
    assert_eq!(i32::from(physical.total()), physical.base.value() + 1);

    let perception = skill_dice(&c, &rules, "perception");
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
