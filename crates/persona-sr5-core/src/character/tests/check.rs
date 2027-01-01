use super::*;

/// Asserts that `PRIORITY` with `from` replaced by `to` fails `check` with `message`.
#[track_caller]
fn assert_check(rules: &Rules, from: &str, to: &str, message: &str) {
    assert!(PRIORITY.contains(from), "no `{from}` in the fixture");
    let character = Character::from_toml(&PRIORITY.replacen(from, to, 1)).unwrap();
    let errors = character.check(rules).texts();
    assert!(
        errors.iter().any(|e| e.contains(message)),
        "no `{message}` in {errors:#?}"
    );
    // The app shows these beside the errors, so broken picks must not panic.
    character.karma_budget(rules);
    character.pools(rules);
    character.power_points(rules);
    character.formula_limits(rules);
    character.complex_form_limits(rules);
}

#[test]
fn check_passes_fixture() {
    let character = Character::from_toml(PRIORITY).unwrap();
    assert_eq!(character.check(&rules()).texts(), Vec::<String>::new());
}

#[test]
fn check_unknown_ids() {
    let rules = rules();
    assert_check(
        &rules,
        "\"metatype/elf\"",
        "\"gnome\"",
        "unknown metatype `gnome`",
    );
    assert_check(
        &rules,
        "\"skill-group/athletics\" = 2",
        "sports = 2",
        "unknown skill group `sports`",
    );
    assert_check(
        &rules,
        "\"skill/pistols\"",
        "\"guns\"",
        "unknown skill `guns`",
    );
    assert_check(
        &rules,
        "\"semi-automatics\"",
        "\"lasers\"",
        "unknown specialization `lasers`",
    );
    assert_check(
        &rules,
        "\"quality/allergy\"",
        "\"lucky-socks\"",
        "unknown quality `lucky-socks`",
    );
}

#[test]
fn check_attributes() {
    let rules = rules();
    assert_check(&rules, "edge = 4\n", "", "Edge: missing");
    assert_check(
        &rules,
        "edge = 4",
        "edge = 4\nmagic = 3",
        "Magic: needs a magic type",
    );
    assert_check(
        &rules,
        "charisma = 4",
        "charisma = 2",
        "Charisma: below metatype minimum 3",
    );
    assert_check(
        &rules,
        "agility = 4",
        "agility = 5",
        "Agility: more points than ranks",
    );
}

#[test]
fn check_magic() {
    let rules = rules();
    let errors = |magic, attributes| {
        Character::from_toml(&magical(PRIORITY, magic, attributes))
            .unwrap()
            .check(&rules)
            .texts()
    };
    assert_eq!(
        errors("type = \"magic-type/adept\"", "magic = 6\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        errors("type = \"shaman\"", ""),
        ["unknown magic type `shaman`"]
    );
    assert_eq!(
        errors(
            "type = \"magic-type/magician\"\ntradition = \"druid\"",
            "magic = 6\n"
        ),
        ["unknown tradition `druid`"]
    );
    assert_eq!(
        errors("type = \"magic-type/aspected-magician\"", "magic = 2\n"),
        ["magic type `magic-type/aspected-magician`: needs an aspect"]
    );
    assert_eq!(
        errors(
            "type = \"magic-type/adept\"\naspect = \"skill-group/sorcery\"",
            "magic = 6\n"
        ),
        ["magic type `magic-type/adept`: cannot take aspect `skill-group/sorcery`"]
    );
    assert_eq!(
        errors("type = \"magic-type/magician\"", "resonance = 3\n"),
        [
            "Magic: missing",
            "Resonance: not with magic type `magic-type/magician`"
        ]
    );
    // Adept at B starts at Magic 6; elf C has 3 special attribute points.
    let adept_b = magical(PRIORITY, "type = \"magic-type/adept\"", "magic = 6\n")
        .replacen("magic = \"E\"", "magic = \"B\"", 1)
        .replacen("edge = 3\n", "edge = 2\nmagic = 1\n", 1);
    assert_eq!(
        Character::from_toml(&adept_b)
            .unwrap()
            .check(&rules)
            .texts(),
        ["Magic: more points than ranks above the starting rating"]
    );
}

#[test]
fn check_free_skills() {
    let rules = rules();
    let errors = |free: &str, edits: &[(&str, &str)]| {
        let magic = format!("type = \"magic-type/adept\"\nfree-skills = {free}");
        let mut text =
            magical(PRIORITY, &magic, "magic = 6\n").replacen("magic = \"E\"", "magic = \"B\"", 1);
        for (from, to) in edits {
            assert!(text.contains(from), "no `{from}` in the fixture");
            text = text.replacen(from, to, 1);
        }
        Character::from_toml(&text).unwrap().check(&rules).texts()
    };
    // Adept at B: one free skill at 4; pistols is the first rating 6 entry.
    let pistols = "rating = 6\npoints = 6";
    let above_free = [(pistols, "rating = 6\npoints = 2")];
    assert_eq!(
        errors("[\"skill/pistols\"]", &above_free),
        Vec::<String>::new()
    );
    assert_eq!(
        errors("[\"skill/pistols\"]", &[]),
        ["skill `skill/pistols`: more points than ranks"]
    );
    assert_eq!(
        errors(
            "[\"skill/pistols\"]",
            &[(pistols, "rating = 3\npoints = 0")]
        ),
        ["skill `skill/pistols`: below its free rating 4"]
    );
    assert_eq!(errors("[\"guns\"]", &[]), ["unknown free skill `guns`"]);
    assert_eq!(
        errors("[\"skill/archery\"]", &[]),
        ["free skill `skill/archery`: needs exactly one [[skill]] entry"]
    );
    assert_eq!(
        errors("[\"skill/pistols\", \"skill/pistols\"]", &above_free),
        ["free skill `skill/pistols`: listed twice"]
    );

    let techno = magical(
        BRICK,
        "type = \"magic-type/technomancer\"\nfree-skills = [\"skill/hacking\"]",
        "resonance = 3\n",
    );
    let errors = Character::from_toml(&techno).unwrap().check(&rules).texts();
    assert!(
        errors.contains(
            &"magic type `magic-type/technomancer`: free skills need priority or sum-to-ten"
                .to_owned()
        ),
        "{errors:#?}"
    );
}

#[test]
fn check_points_need_priority() {
    let rules = rules();
    let point_buy = |field| {
        let text = PRIORITY.replace("method = \"priority\"", "method = \"point-buy\"");
        let start = text.find("[creation.priorities]").unwrap();
        let end = text.find("[attributes]").unwrap();
        let text = format!("{}{}", &text[..start], &text[end..]);
        Character::from_toml(&text)
            .unwrap()
            .check(&rules)
            .texts()
            .into_iter()
            .any(|e| e.starts_with(field) && e.contains("points need priority"))
    };
    assert!(point_buy("attribute-points"));
    assert!(point_buy("skill `skill/pistols`"));
}

#[test]
fn check_skill_picks() {
    let rules = rules();
    let extra = "[[skill]]\nid = \"skill/exotic-ranged-weapon\"\ndetail = \"weapon/grapple-gun\"\nrating = 2\n\n[[knowledge]]";
    assert_check(
        &rules,
        "[[knowledge]]",
        extra,
        "(weapon/grapple-gun): listed twice",
    );
    assert_check(
        &rules,
        "detail = \"weapon/grapple-gun\"\n",
        "",
        "exotic-ranged-weapon`: needs a detail",
    );
    assert_check(
        &rules,
        "id = \"skill/pistols\"",
        "id = \"skill/pistols\"\ndetail = { custom = \"Ares Predator\" }",
        "(Ares Predator): takes no detail",
    );
    assert_check(
        &rules,
        "rating = 6\npoints = 6",
        "rating = 6\npoints = 7",
        "skill `skill/pistols`: more points than ranks",
    );
    assert_check(
        &rules,
        "specialization-points = 1",
        "specialization-points = 3",
        "more specialization points than specializations",
    );
    let member = "[[skill]]\nid = \"skill/gymnastics\"\nrating = 1\n\n[[knowledge]]";
    assert_check(
        &rules,
        "[[knowledge]]",
        member,
        "gymnastics`: below its group rating 2",
    );
    let member = "[[skill]]\nid = \"skill/gymnastics\"\nrating = 3\npoints = 2\n\n[[knowledge]]";
    assert_check(
        &rules,
        "[[knowledge]]",
        member,
        "gymnastics`: more points than ranks",
    );
}

#[test]
fn check_knowledge() {
    let rules = rules();
    assert_check(
        &rules,
        "native = true",
        "native = true\nrating = 3",
        "native language has no rating",
    );
    assert_check(
        &rules,
        "kind = \"language\"",
        "kind = \"street\"",
        "only a language can be native",
    );
    assert_check(
        &rules,
        "rating = 4\npoints = 4",
        "points = 4",
        "Seattle gangs`: needs a rating",
    );
    assert_check(
        &rules,
        "rating = 4\npoints = 4",
        "rating = 2\npoints = 4",
        "more points than ranks",
    );
    assert_check(
        &rules,
        "native = true",
        "native = true\nspecializations = [\"speak\"]",
        "a native language has no specialization",
    );
    assert_check(
        &rules,
        "rating = 4\npoints = 4",
        "rating = 4\npoints = 4\nspecialization-points = 1",
        "Seattle gangs`: more specialization points than specializations",
    );
    assert_check(
        &rules,
        "\"knowledge-skill/japanese\"",
        "\"Japanese\"",
        "unknown knowledge `Japanese`",
    );
    // One in brackets asks for another, which `custom-specializations` or a skill that answers it has.
    let special = |skill: &str, id: &str| {
        let text = format!("name = \"knowledge-skill/{skill}\"\nspecializations = [\"{id}\"]");
        BRICK.replace("name = \"knowledge-skill/english\"", &text)
    };
    let unknown = |skill: &str, id: &str| {
        let problems = Character::from_toml(&special(skill, id))
            .unwrap()
            .check(&rules);
        let problem = format!("unknown specialization `{id}`");
        problems.texts().iter().any(|p| p.contains(&problem))
    };
    assert!(!unknown("mr-johnsons", "syndicates"));
    assert!(!unknown("mr-johnsons", "aztechnology"));
    assert!(unknown("mr-johnsons", "corporation"));
    assert!(unknown("mr-johnsons", "speak"));
}

#[test]
fn check_contacts() {
    assert_check(
        &rules(),
        "loyalty = 2",
        "loyalty = 0",
        "connection and loyalty start at 1",
    );
}

#[test]
fn check_quality_picks() {
    let rules = rules();
    let quality = |extra: &str| {
        format!(
            "[[quality]]\nid = \"quality/high-pain-tolerance\"\n{extra}\n[[quality]]\nid = \"quality/allergy\""
        )
    };
    let allergy = "[[quality]]\nid = \"quality/allergy\"";
    assert_check(
        &rules,
        allergy,
        &quality(""),
        "high-pain-tolerance`: needs a rating",
    );
    assert_check(
        &rules,
        allergy,
        &quality("rating = 4"),
        "rating 4 not in 1-3",
    );
    assert_check(
        &rules,
        "severity = \"mild\"\n",
        "",
        "one option for each karma part",
    );
    assert_check(
        &rules,
        "prevalence = \"common\"",
        "prevalence = \"rare\"",
        "one option for each karma part",
    );
    assert_check(
        &rules,
        allergy,
        &quality("parts = { severity = \"mild\" }"),
        "one option for each karma part",
    );
    assert_check(
        &rules,
        "attribute = \"agility\"\n",
        "",
        "exceptional-attribute`: needs an attribute",
    );
    assert_check(&rules, "\"agility\"\n", "\"edge\"\n", "cannot choose Edge");
    assert_check(
        &rules,
        "id = \"quality/allergy\"",
        "id = \"quality/allergy\"\nattribute = \"body\"",
        "allergy`: takes no attribute",
    );
    // What is not named leaves the budgets as they are.
    let unnamed = |from: &str, to: &str| {
        let character = Character::from_toml(&PRIORITY.replacen(from, to, 1)).unwrap();
        assert_eq!(character.check(&rules).texts(), Vec::<String>::new());
        let errors = character.creation_report(&rules).errors.texts();
        let missing = errors.into_iter().filter(|e| e.ends_with(" missing"));
        missing.collect::<Vec<_>>()
    };
    for detail in ["", "[quality.detail]\ncustom = \" \"\n"] {
        let named = "[quality.detail]\ncustom = \"Pollen\"\n";
        assert_eq!(
            unnamed(named, detail),
            ["quality `quality/allergy`: Allergen missing"]
        );
    }
    // Of the codes only the protected group has a name.
    let honor = |more: &str| {
        let code = format!("[[quality]]\nid = \"quality/code-of-honor\"\n{more}\n\n{allergy}");
        unnamed(allergy, &code)
    };
    let group = "parts = { code = \"protected-group\" }";
    assert_eq!(
        honor(group),
        ["quality `quality/code-of-honor`: Group missing"]
    );
    let children = format!("{group}\ndetail = {{ custom = \"Children\" }}");
    assert_eq!(honor(&children), Vec::<String>::new());
    let creed = "parts = { code = \"assassins-creed\" }";
    assert_eq!(honor(creed), Vec::<String>::new());
    // The codes of Run Faster need the book, the quality doesn't.
    let omerta = "[[quality]]\nid = \"quality/code-of-honor\"\nparts = { code = \"omerta\" }\n";
    assert_check(
        &rules,
        allergy,
        &format!("{omerta}\n{allergy}"),
        "quality `quality/code-of-honor`, `omerta`: not in the allowed books",
    );
    let allowed = format!("{PRIORITY}\n{omerta}\n[rules]\nbooks = [\"book/rf\"]\n");
    let allowed = Character::from_toml(&allowed).unwrap();
    assert_eq!(allowed.check(&rules).texts(), Vec::<String>::new());
    // Senses add up to at most 25 Karma.
    let reduced = |senses: &[&str]| {
        let senses = senses.iter().map(|sense| {
            format!(
                "[[quality]]\nid = \"quality/reduced-sense\"\nparts = {{ sense = \"{sense}\" }}\n"
            )
        });
        let senses: String = senses.collect();
        let text = format!("{PRIORITY}\n{senses}\n[rules]\nbooks = [\"book/rf\"]\n");
        Character::from_toml(&text).unwrap().check(&rules).texts()
    };
    let most = ["touch", "sight", "hearing", "astral-sight"];
    assert_eq!(reduced(&most), Vec::<String>::new());
    assert_eq!(
        reduced(&[&most[..], &["smell", "taste"]].concat()),
        ["quality `quality/reduced-sense`: at most 25 Karma in all"]
    );
    let twice = |id: &str, a: &str, b: &str| {
        format!("[[quality]]\nid = \"{id}\"\n{a}\n[[quality]]\nid = \"{id}\"\n{b}\n{allergy}")
    };
    assert_check(
        &rules,
        allergy,
        &twice("quality/bilingual", "", ""),
        "`quality/bilingual`: listed twice",
    );
    let rated = twice("quality/magic-resistance", "rating = 2", "rating = 1");
    assert_check(
        &rules,
        allergy,
        &rated,
        "`quality/magic-resistance`: listed twice",
    );
    let category = |c| format!("parts = {{ category = \"{c}\" }}");
    let home = twice(
        "quality/home-ground",
        &category("digital-turf"),
        &format!(
            "{}\ndetail = {{ custom = \"Another host\" }}",
            category("digital-turf")
        ),
    );
    assert_check(
        &rules,
        allergy,
        &home,
        "`quality/home-ground`: listed twice",
    );
    let home = twice(
        "quality/home-ground",
        &format!(
            "{}\ndetail = {{ custom = \"Redmond\" }}",
            category("street-politics")
        ),
        &format!(
            "{}\ndetail = {{ custom = \"Redmond\" }}",
            category("on-the-lam")
        ),
    );
    let character = Character::from_toml(&PRIORITY.replacen(allergy, &home, 1)).unwrap();
    assert_eq!(character.check(&rules).texts(), Vec::<String>::new());
    // Without karma parts, `detail` tells the picks apart.
    let practice = |a: &str, b: &str| {
        let twice = twice(
            "quality/practice-practice-practice",
            &format!("detail = {{ custom = \"{a}\" }}"),
            &format!("detail = {{ custom = \"{b}\" }}"),
        );
        let text = PRIORITY.replacen(allergy, &twice, 1) + "\n[rules]\nbooks = [\"book/ht\"]\n";
        Character::from_toml(&text).unwrap().check(&rules).texts()
    };
    assert_eq!(practice("Sneaking", "Hacking"), Vec::<String>::new());
    assert_eq!(
        practice("Sneaking", "Sneaking"),
        ["quality `quality/practice-practice-practice`: listed twice"]
    );
}

#[test]
fn check_spell_picks() {
    let rules = rules();
    let errors = |spells: &str| {
        let magic = format!("type = \"magic-type/magician\"\n{spells}");
        let text = magical(PRIORITY, &magic, "magic = 2\n") + "\n[rules]\nbooks = [\"book/sg\"]\n";
        let mut e = Character::from_toml(&text).unwrap().check(&rules).texts();
        e.retain(|e| {
            ["spell", "ritual", "preparation", "spirit type"]
                .iter()
                .any(|w| e.contains(w))
        });
        e
    };
    assert!(
        errors("spell = [{ id = \"spell/fireball\" }, { id = \"spell/detect-object\", detail = \"guns\" }]")
            .is_empty()
    );
    assert_eq!(
        errors(
            "spell = [{ id = \"nope\" }, { id = \"spell/fireball\" }, { id = \"spell/fireball\" }, { id = \"spell/fireball\", detail = \"x\" }]"
        ),
        [
            "unknown spell `nope`",
            "spell `spell/fireball`: listed twice",
            "spell `spell/fireball`: takes no version",
        ]
    );
    assert_eq!(
        errors(
            "preparation = [{ id = \"spell/increase-attribute\" }, { id = \"spell/increase-attribute\", attribute = \"edge\" }, { id = \"spell/detect-object\", detail = \" \" }]"
        ),
        [
            "preparation `spell/increase-attribute`: needs a physical or mental `attribute`",
            "preparation `spell/increase-attribute`: needs a physical or mental `attribute`",
            "preparation `spell/detect-object`: needs a `detail`",
        ]
    );
    // The same spell as a spell and as a preparation, and per version.
    assert!(
        errors(
            "spell = [{ id = \"spell/heal\" }, { id = \"spell/increase-attribute\", attribute = \"body\" }, { id = \"spell/increase-attribute\", attribute = \"logic\" }]\npreparation = [{ id = \"spell/heal\" }]"
        )
        .is_empty()
    );
    assert_eq!(
        errors("ritual = [{ id = \"ritual/ward\" }, { id = \"ritual/ward\" }, { id = \"nope\" }]"),
        [
            "ritual `ritual/ward`: listed twice",
            "unknown ritual `nope`"
        ]
    );
    // Calling [Spirit Type]: one per spirit type (SG p.126).
    assert_eq!(
        errors(
            "ritual = [{ id = \"ritual/calling-spirit-type\" }, { id = \"ritual/calling-spirit-type\", detail = \"spirit/fire\" }, { id = \"ritual/calling-spirit-type\", detail = \"spirit/guardian\" }, { id = \"ritual/calling-spirit-type\", detail = \"fier\" }, { id = \"ritual/calling-spirit-type\", detail = \"spirit/corpse\" }, { id = \"ritual/ward\", detail = \"x\" }]"
        ),
        [
            "ritual `ritual/calling-spirit-type`: needs a spirit type as `detail`",
            "ritual `ritual/calling-spirit-type`: unknown spirit type `fier`",
            "ritual `ritual/ward`: takes no version",
            // Forbidden Arcana spirit, only Street Grimoire allowed.
            "spirit type `spirit/corpse`: not in the allowed books",
        ]
    );
}

#[test]
fn check_complex_form_picks() {
    let rules = rules();
    let errors = |forms: &str| {
        let magic = format!("type = \"magic-type/technomancer\"\n{forms}");
        let text = magical(PRIORITY, &magic, "resonance = 2\n");
        let mut e = Character::from_toml(&text).unwrap().check(&rules).texts();
        e.retain(|e| e.contains("complex form"));
        e
    };
    assert!(
        errors(
            "complex-form = [{ id = \"complex-form/editor\" }, { id = \"complex-form/infusion-of-matrix-attribute\", matrix-attribute = \"attack\" }, { id = \"complex-form/infusion-of-matrix-attribute\", matrix-attribute = \"sleaze\" }]"
        )
        .is_empty()
    );
    assert_eq!(
        errors(
            "complex-form = [{ id = \"nope\" }, { id = \"complex-form/editor\" }, { id = \"complex-form/editor\" }, { id = \"complex-form/editor\", matrix-attribute = \"firewall\" }, { id = \"complex-form/diffusion-of-matrix-attribute\" }]"
        ),
        [
            "unknown complex form `nope`",
            "complex form `complex-form/editor`: listed twice",
            "complex form `complex-form/editor`: takes no version",
            "complex form `complex-form/diffusion-of-matrix-attribute`: needs a `matrix-attribute`",
        ]
    );
}

#[test]
fn check_power_picks() {
    let rules = rules();
    let errors = |powers: &str| {
        let magic = format!("type = \"magic-type/adept\"\npower = [{powers}]");
        let text = magical(BRICK, &magic, "magic = 6\n") + "\n[rules]\nbooks = [\"book/sg\"]\n";
        let mut e = Character::from_toml(&text).unwrap().check(&rules).texts();
        e.retain(|e| e.contains("power"));
        e
    };
    let fine = [
        r#"{ id = "adept-power/astral-perception" }"#,
        r#"{ id = "adept-power/improved-reflexes", level = 3 }"#,
        r#"{ id = "adept-power/critical-strike", skill = "skill/blades" }"#,
        r#"{ id = "adept-power/critical-strike", skill = "skill/exotic-melee-weapon", detail = "weapon/monofilament-whip" }"#,
        r#"{ id = "adept-power/enhanced-accuracy", skill = "skill/throwing-weapons" }"#,
        r#"{ id = "adept-power/improved-ability", skill = "skill/pistols", level = 1 }"#,
        r#"{ id = "adept-power/improved-physical-attribute", attribute = "body", level = 1 }"#,
        r#"{ id = "adept-power/improved-physical-attribute", attribute = "agility", level = 1 }"#,
        r#"{ id = "adept-power/improved-potential", limit = "physical", level = 1 }"#,
        r#"{ id = "adept-power/improved-sense", detail = "direction-sense" }"#,
        r#"{ id = "adept-power/elemental-strike", element = "element/fire" }"#,
        r#"{ id = "adept-power/elemental-strike", element = "element/cold" }"#,
        r#"{ id = "adept-power/toxic-strike", element = "element/radiation" }"#,
    ];
    assert_eq!(errors(&fine.join(", ")), Vec::<String>::new());
    let cases = [
        (r#"{ id = "nope" }"#, "unknown power `nope`"),
        (
            r#"{ id = "adept-power/elemental-strike" }"#,
            "needs an `element`",
        ),
        (
            r#"{ id = "adept-power/toxic-strike", element = "element/fire" }"#,
            "element `element/fire` not allowed",
        ),
        (
            r#"{ id = "adept-power/elemental-strike", element = "sound" }"#,
            "unknown element `sound`",
        ),
        (
            r#"{ id = "adept-power/astral-perception", level = 1 }"#,
            "takes no level",
        ),
        (r#"{ id = "adept-power/combat-sense" }"#, "needs a level"),
        (
            r#"{ id = "adept-power/combat-sense", level = 0 }"#,
            "needs a level",
        ),
        (
            r#"{ id = "adept-power/improved-reflexes", level = 4 }"#,
            "needs a level from 1 to 3",
        ),
        (
            r#"{ id = "adept-power/astral-perception", limit = "social" }"#,
            "takes no choice",
        ),
        (
            r#"{ id = "adept-power/critical-strike", skill = "skill/pistols" }"#,
            "skill `skill/pistols` not allowed",
        ),
        (
            r#"{ id = "adept-power/enhanced-accuracy", skill = "skill/unarmed-combat" }"#,
            "not allowed",
        ),
        (
            r#"{ id = "adept-power/critical-strike", skill = "skill/exotic-melee-weapon" }"#,
            "needs a detail",
        ),
        (
            r#"{ id = "adept-power/critical-strike", skill = "skill/blades", detail = { custom = "x" } }"#,
            "takes no detail",
        ),
        (
            r#"{ id = "adept-power/critical-strike", skill = "nah" }"#,
            "unknown skill `nah`",
        ),
        (
            r#"{ id = "adept-power/critical-strike", limit = "social" }"#,
            "needs a `skill`",
        ),
        (
            r#"{ id = "adept-power/attribute-boost", attribute = "logic", level = 1 }"#,
            "Physical",
        ),
        (
            r#"{ id = "adept-power/improved-potential", level = 1 }"#,
            "needs a `limit`",
        ),
        (
            r#"{ id = "adept-power/improved-sense", detail = { custom = " " } }"#,
            "needs a `detail`",
        ),
    ];
    for (power, error) in cases {
        let e = errors(power);
        assert!(e.len() == 1 && e[0].contains(error), "{power}: {e:?}");
    }
    // Q5: once per attribute; levels don't make it a different pick.
    let twice = r#"{ id = "adept-power/improved-physical-attribute", attribute = "body", level = 1 }, { id = "adept-power/improved-physical-attribute", attribute = "body", level = 2 }"#;
    assert_eq!(
        errors(twice),
        ["power `adept-power/improved-physical-attribute`: listed twice"]
    );
}

#[test]
fn check_allowed_books() {
    let mut rules = rules();
    for (id, language, translation_of) in [
        ("book/sg", "en", None),
        ("book/sg-de", "de", Some("book/sg")),
    ] {
        rules.books.push(crate::rules::Book {
            id: id.into(),
            code: id.into(),
            name: id.into(),
            language: language.into(),
            translation_of: translation_of.map(Into::into),
        });
    }
    let cite = |rules: &mut Rules, lang: &str, book: &str| {
        let text = rules.texts.get_mut(lang).unwrap();
        text.get_mut(&Category::Skills)
            .unwrap()
            .get_mut("skill/pistols")
            .unwrap()
            .source
            .as_mut()
            .unwrap()
            .book = book.into();
    };
    let errors = |rules: &Rules, books: &str| {
        let text = format!("{PRIORITY}\n[rules]\nbooks = [{books}]\n");
        Character::from_toml(&text).unwrap().check(rules).texts()
    };
    let disallowed = "skill `skill/pistols`: not in the allowed books".to_owned();
    // Only the German text moved: the English one still cites Core.
    cite(&mut rules, "de", "book/sg-de");
    assert_eq!(errors(&rules, ""), Vec::<String>::new());
    cite(&mut rules, "en", "book/sg");
    assert_eq!(errors(&rules, ""), std::slice::from_ref(&disallowed));
    assert_eq!(errors(&rules, "\"book/sg\""), Vec::<String>::new());
    assert_eq!(
        errors(&rules, "\"book/sg-de\", \"nope\""),
        [
            "book `book/sg-de`: a translation, list `book/sg`".to_owned(),
            "unknown book `nope`".to_owned(),
            disallowed
        ]
    );
}
