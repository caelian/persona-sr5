use super::*;

/// Asserts that `PRIORITY` with `from` replaced by `to` fails `check` with `message`.
#[track_caller]
fn assert_check(rules: &Rules, from: &str, to: &str, message: &str) {
    assert!(PRIORITY.contains(from), "no `{from}` in the fixture");
    let character = Character::from_toml(&PRIORITY.replacen(from, to, 1)).unwrap();
    let errors = character.check(rules);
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
    assert_eq!(character.check(&rules()), Vec::<String>::new());
}

#[test]
fn check_unknown_ids() {
    let rules = rules();
    assert_check(&rules, "\"elf\"", "\"gnome\"", "unknown metatype `gnome`");
    assert_check(
        &rules,
        "athletics = 2",
        "sports = 2",
        "unknown skill group `sports`",
    );
    assert_check(&rules, "\"pistols\"", "\"guns\"", "unknown skill `guns`");
    assert_check(
        &rules,
        "\"semi-automatics\"",
        "\"lasers\"",
        "unknown specialization `lasers`",
    );
    assert_check(
        &rules,
        "\"allergy\"",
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
    };
    assert_eq!(
        errors("type = \"adept\"", "magic = 6\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        errors("type = \"shaman\"", ""),
        ["unknown magic type `shaman`"]
    );
    assert_eq!(
        errors("type = \"magician\"\ntradition = \"druid\"", "magic = 6\n"),
        ["unknown tradition `druid`"]
    );
    assert_eq!(
        errors("type = \"aspected-magician\"", "magic = 2\n"),
        ["magic type `aspected-magician`: needs an aspect"]
    );
    assert_eq!(
        errors("type = \"adept\"\naspect = \"sorcery\"", "magic = 6\n"),
        ["magic type `adept`: cannot take aspect `sorcery`"]
    );
    assert_eq!(
        errors("type = \"magician\"", "resonance = 3\n"),
        [
            "Magic: missing",
            "Resonance: not with magic type `magician`"
        ]
    );
    // Adept at B starts at Magic 6; elf C has 3 special attribute points.
    let adept_b = magical(PRIORITY, "type = \"adept\"", "magic = 6\n")
        .replacen("magic = \"E\"", "magic = \"B\"", 1)
        .replacen("edge = 3\n", "edge = 2\nmagic = 1\n", 1);
    assert_eq!(
        Character::from_toml(&adept_b).unwrap().check(&rules),
        ["Magic: more points than ranks above the starting rating"]
    );
}

#[test]
fn check_free_skills() {
    let rules = rules();
    let errors = |free: &str, edits: &[(&str, &str)]| {
        let magic = format!("type = \"adept\"\nfree-skills = {free}");
        let mut text =
            magical(PRIORITY, &magic, "magic = 6\n").replacen("magic = \"E\"", "magic = \"B\"", 1);
        for (from, to) in edits {
            assert!(text.contains(from), "no `{from}` in the fixture");
            text = text.replacen(from, to, 1);
        }
        Character::from_toml(&text).unwrap().check(&rules)
    };
    // Adept at B: one free skill at 4; pistols is the first rating 6 entry.
    let pistols = "rating = 6\npoints = 6";
    let above_free = [(pistols, "rating = 6\npoints = 2")];
    assert_eq!(errors("[\"pistols\"]", &above_free), Vec::<String>::new());
    assert_eq!(
        errors("[\"pistols\"]", &[]),
        ["skill `pistols`: more points than ranks"]
    );
    assert_eq!(
        errors("[\"pistols\"]", &[(pistols, "rating = 3\npoints = 0")]),
        ["skill `pistols`: below its free rating 4"]
    );
    assert_eq!(errors("[\"guns\"]", &[]), ["unknown free skill `guns`"]);
    assert_eq!(
        errors("[\"archery\"]", &[]),
        ["free skill `archery`: needs exactly one [[skill]] entry"]
    );
    assert_eq!(
        errors("[\"pistols\", \"pistols\"]", &above_free),
        ["free skill `pistols`: listed twice"]
    );

    let techno = magical(
        BRICK,
        "type = \"technomancer\"\nfree-skills = [\"hacking\"]",
        "resonance = 3\n",
    );
    let errors = Character::from_toml(&techno).unwrap().check(&rules);
    assert!(
        errors.contains(
            &"magic type `technomancer`: free skills need priority or sum-to-ten".to_owned()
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
            .into_iter()
            .any(|e| e.starts_with(field) && e.contains("points need priority"))
    };
    assert!(point_buy("attribute-points"));
    assert!(point_buy("skill-groups"));
    assert!(point_buy("skill `pistols`"));
}

#[test]
fn check_skill_picks() {
    let rules = rules();
    let extra = "[[skill]]\nid = \"exotic-ranged-weapon\"\ndetail = \"Grapple gun\"\nrating = 2\n\n[[knowledge]]";
    assert_check(
        &rules,
        "[[knowledge]]",
        extra,
        "(Grapple gun): listed twice",
    );
    assert_check(
        &rules,
        "detail = \"Grapple gun\"\n",
        "",
        "exotic-ranged-weapon`: needs a detail",
    );
    assert_check(
        &rules,
        "id = \"pistols\"",
        "id = \"pistols\"\ndetail = \"Ares Predator\"",
        "(Ares Predator): takes no detail",
    );
    assert_check(
        &rules,
        "rating = 6\npoints = 6",
        "rating = 6\npoints = 7",
        "skill `pistols`: more points than ranks",
    );
    assert_check(
        &rules,
        "specialization-points = 1",
        "specialization-points = 3",
        "more specialization points than specializations",
    );
    let member = "[[skill]]\nid = \"gymnastics\"\nrating = 1\n\n[[knowledge]]";
    assert_check(
        &rules,
        "[[knowledge]]",
        member,
        "gymnastics`: below its group rating 2",
    );
    let member = "[[skill]]\nid = \"gymnastics\"\nrating = 3\npoints = 2\n\n[[knowledge]]";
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
        "native = true\nspecializations = [\"Speak\"]",
        "a native language has no specialization",
    );
    assert_check(
        &rules,
        "rating = 4\npoints = 4",
        "rating = 4\npoints = 4\nspecialization-points = 1",
        "Seattle gangs`: more specialization points than specializations",
    );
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
        format!("[[quality]]\nid = \"high-pain-tolerance\"\n{extra}\n[[quality]]\nid = \"allergy\"")
    };
    let allergy = "[[quality]]\nid = \"allergy\"";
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
        "detail = \"Pollen\"",
        "attribute = \"body\"",
        "allergy`: takes no attribute",
    );
    let twice = |id: &str, a: &str, b: &str| {
        format!("[[quality]]\nid = \"{id}\"\n{a}\n[[quality]]\nid = \"{id}\"\n{b}\n{allergy}")
    };
    assert_check(
        &rules,
        allergy,
        &twice("bilingual", "", ""),
        "`bilingual`: listed twice",
    );
    let rated = twice("magic-resistance", "rating = 2", "rating = 1");
    assert_check(&rules, allergy, &rated, "`magic-resistance`: listed twice");
    let category = |c| format!("parts = {{ category = \"{c}\" }}");
    let home = twice(
        "home-ground",
        &category("digital-turf"),
        &format!("{}\ndetail = \"Another host\"", category("digital-turf")),
    );
    assert_check(&rules, allergy, &home, "`home-ground`: listed twice");
    let home = twice(
        "home-ground",
        &category("street-politics"),
        &category("on-the-lam"),
    );
    let character = Character::from_toml(&PRIORITY.replacen(allergy, &home, 1)).unwrap();
    assert_eq!(character.check(&rules), Vec::<String>::new());
    // Without karma parts, `detail` tells the picks apart.
    let practice = |a: &str, b: &str| {
        let twice = twice(
            "practice-practice-practice",
            &format!("detail = \"{a}\""),
            &format!("detail = \"{b}\""),
        );
        let text = PRIORITY.replacen(allergy, &twice, 1) + "\n[rules]\nbooks = [\"ht\"]\n";
        Character::from_toml(&text).unwrap().check(&rules)
    };
    assert_eq!(practice("Sneaking", "Hacking"), Vec::<String>::new());
    assert_eq!(
        practice("Sneaking", "Sneaking"),
        ["quality `practice-practice-practice`: listed twice"]
    );
}

#[test]
fn check_spell_picks() {
    let rules = rules();
    let errors = |spells: &str| {
        let magic = format!("type = \"magician\"\n{spells}");
        let text = magical(PRIORITY, &magic, "magic = 2\n") + "\n[rules]\nbooks = [\"sg\"]\n";
        let mut e = Character::from_toml(&text).unwrap().check(&rules);
        e.retain(|e| {
            ["spell", "ritual", "preparation", "spirit type"]
                .iter()
                .any(|w| e.contains(w))
        });
        e
    };
    assert!(
        errors("spell = [{ id = \"fireball\" }, { id = \"detect-object\", detail = \"guns\" }]")
            .is_empty()
    );
    assert_eq!(
        errors(
            "spell = [{ id = \"nope\" }, { id = \"fireball\" }, { id = \"fireball\" }, { id = \"fireball\", detail = \"x\" }]"
        ),
        [
            "unknown spell `nope`",
            "spell `fireball`: listed twice",
            "spell `fireball`: takes no version",
        ]
    );
    assert_eq!(
        errors(
            "preparation = [{ id = \"increase-attribute\" }, { id = \"increase-attribute\", attribute = \"edge\" }, { id = \"detect-object\", detail = \" \" }]"
        ),
        [
            "preparation `increase-attribute`: needs a physical or mental `attribute`",
            "preparation `increase-attribute`: needs a physical or mental `attribute`",
            "preparation `detect-object`: needs a `detail`",
        ]
    );
    // The same spell as a spell and as a preparation, and per version.
    assert!(
        errors(
            "spell = [{ id = \"heal\" }, { id = \"increase-attribute\", attribute = \"body\" }, { id = \"increase-attribute\", attribute = \"logic\" }]\npreparation = [{ id = \"heal\" }]"
        )
        .is_empty()
    );
    assert_eq!(
        errors("ritual = [{ id = \"ward\" }, { id = \"ward\" }, { id = \"nope\" }]"),
        ["ritual `ward`: listed twice", "unknown ritual `nope`"]
    );
    // Calling [Spirit Type]: one per spirit type (SG p.126).
    assert_eq!(
        errors(
            "ritual = [{ id = \"calling-spirit-type\" }, { id = \"calling-spirit-type\", detail = \"fire\" }, { id = \"calling-spirit-type\", detail = \"guardian\" }, { id = \"calling-spirit-type\", detail = \"fier\" }, { id = \"calling-spirit-type\", detail = \"corpse\" }, { id = \"ward\", detail = \"x\" }]"
        ),
        [
            "ritual `calling-spirit-type`: needs a spirit type as `detail`",
            "ritual `calling-spirit-type`: unknown spirit type `fier`",
            "ritual `ward`: takes no version",
            // Forbidden Arcana spirit, only Street Grimoire allowed.
            "spirit type `corpse`: not in the allowed books",
        ]
    );
}

#[test]
fn check_complex_form_picks() {
    let rules = rules();
    let errors = |forms: &str| {
        let magic = format!("type = \"technomancer\"\n{forms}");
        let text = magical(PRIORITY, &magic, "resonance = 2\n");
        let mut e = Character::from_toml(&text).unwrap().check(&rules);
        e.retain(|e| e.contains("complex form"));
        e
    };
    assert!(
        errors(
            "complex-form = [{ id = \"editor\" }, { id = \"infusion-of-matrix-attribute\", matrix-attribute = \"attack\" }, { id = \"infusion-of-matrix-attribute\", matrix-attribute = \"sleaze\" }]"
        )
        .is_empty()
    );
    assert_eq!(
        errors(
            "complex-form = [{ id = \"nope\" }, { id = \"editor\" }, { id = \"editor\" }, { id = \"editor\", matrix-attribute = \"firewall\" }, { id = \"diffusion-of-matrix-attribute\" }]"
        ),
        [
            "unknown complex form `nope`",
            "complex form `editor`: listed twice",
            "complex form `editor`: takes no version",
            "complex form `diffusion-of-matrix-attribute`: needs a `matrix-attribute`",
        ]
    );
}

#[test]
fn check_power_picks() {
    let rules = rules();
    let errors = |powers: &str| {
        let magic = format!("type = \"adept\"\npower = [{powers}]");
        let text = magical(BRICK, &magic, "magic = 6\n") + "\n[rules]\nbooks = [\"sg\"]\n";
        let mut e = Character::from_toml(&text).unwrap().check(&rules);
        e.retain(|e| e.contains("power"));
        e
    };
    let fine = [
        r#"{ id = "astral-perception" }"#,
        r#"{ id = "improved-reflexes", level = 3 }"#,
        r#"{ id = "critical-strike", skill = "blades" }"#,
        r#"{ id = "critical-strike", skill = "exotic-melee-weapon", detail = "Whip" }"#,
        r#"{ id = "enhanced-accuracy", skill = "throwing-weapons" }"#,
        r#"{ id = "improved-ability", skill = "pistols", level = 1 }"#,
        r#"{ id = "improved-physical-attribute", attribute = "body", level = 1 }"#,
        r#"{ id = "improved-physical-attribute", attribute = "agility", level = 1 }"#,
        r#"{ id = "improved-potential", limit = "physical", level = 1 }"#,
        r#"{ id = "improved-sense", detail = "Direction Sense" }"#,
        r#"{ id = "elemental-strike", element = "fire" }"#,
        r#"{ id = "elemental-strike", element = "cold" }"#,
        r#"{ id = "toxic-strike", element = "radiation" }"#,
    ];
    assert_eq!(errors(&fine.join(", ")), Vec::<String>::new());
    let cases = [
        (r#"{ id = "nope" }"#, "unknown power `nope`"),
        (r#"{ id = "elemental-strike" }"#, "needs an `element`"),
        (
            r#"{ id = "toxic-strike", element = "fire" }"#,
            "element `fire` not allowed",
        ),
        (
            r#"{ id = "elemental-strike", element = "sound" }"#,
            "unknown element `sound`",
        ),
        (
            r#"{ id = "astral-perception", level = 1 }"#,
            "takes no level",
        ),
        (r#"{ id = "combat-sense" }"#, "needs a level"),
        (r#"{ id = "combat-sense", level = 0 }"#, "needs a level"),
        (
            r#"{ id = "improved-reflexes", level = 4 }"#,
            "needs a level from 1 to 3",
        ),
        (
            r#"{ id = "astral-perception", limit = "social" }"#,
            "takes no choice",
        ),
        (
            r#"{ id = "critical-strike", skill = "pistols" }"#,
            "skill `pistols` not allowed",
        ),
        (
            r#"{ id = "enhanced-accuracy", skill = "unarmed-combat" }"#,
            "not allowed",
        ),
        (
            r#"{ id = "critical-strike", skill = "exotic-melee-weapon" }"#,
            "needs a detail",
        ),
        (
            r#"{ id = "critical-strike", skill = "blades", detail = "x" }"#,
            "takes no detail",
        ),
        (
            r#"{ id = "critical-strike", skill = "nah" }"#,
            "unknown skill `nah`",
        ),
        (
            r#"{ id = "critical-strike", limit = "social" }"#,
            "needs a `skill`",
        ),
        (
            r#"{ id = "attribute-boost", attribute = "logic", level = 1 }"#,
            "Physical",
        ),
        (
            r#"{ id = "improved-potential", level = 1 }"#,
            "needs a `limit`",
        ),
        (
            r#"{ id = "improved-sense", detail = " " }"#,
            "needs a `detail`",
        ),
    ];
    for (power, error) in cases {
        let e = errors(power);
        assert!(e.len() == 1 && e[0].contains(error), "{power}: {e:?}");
    }
    // Q5: once per attribute; levels don't make it a different pick.
    let twice = r#"{ id = "improved-physical-attribute", attribute = "body", level = 1 }, { id = "improved-physical-attribute", attribute = "body", level = 2 }"#;
    assert_eq!(
        errors(twice),
        ["power `improved-physical-attribute`: listed twice"]
    );
}

#[test]
fn check_allowed_books() {
    let mut rules = rules();
    for (id, language, translation_of) in [("sg", "en", None), ("sg-de", "de", Some("sg"))] {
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
        text.get_mut("skills")
            .unwrap()
            .get_mut("pistols")
            .unwrap()
            .source
            .book = book.into();
    };
    let errors = |rules: &Rules, books: &str| {
        let text = format!("{PRIORITY}\n[rules]\nbooks = [{books}]\n");
        Character::from_toml(&text).unwrap().check(rules)
    };
    let disallowed = "skill `pistols`: not in the allowed books".to_owned();
    // Only the German text moved: the English one still cites Core.
    cite(&mut rules, "de", "sg-de");
    assert_eq!(errors(&rules, ""), Vec::<String>::new());
    cite(&mut rules, "en", "sg");
    assert_eq!(errors(&rules, ""), std::slice::from_ref(&disallowed));
    assert_eq!(errors(&rules, "\"sg\""), Vec::<String>::new());
    assert_eq!(
        errors(&rules, "\"sg-de\", \"nope\""),
        [
            "book `sg-de`: a translation, list `sg`".to_owned(),
            "unknown book `nope`".to_owned(),
            disallowed
        ]
    );
}
