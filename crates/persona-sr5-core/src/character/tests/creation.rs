use super::*;

/// `PRIORITY` with `from` replaced by `to`, checked against the creation limits.
#[track_caller]
fn creation_errors(rules: &Rules, from: &str, to: &str) -> Vec<String> {
    assert!(PRIORITY.contains(from), "no `{from}` in the fixture");
    Character::from_toml(&PRIORITY.replacen(from, to, 1))
        .unwrap()
        .creation_report(rules)
        .errors
        .texts()
}

#[track_caller]
fn assert_creation(rules: &Rules, from: &str, to: &str, message: &str) {
    let errors = creation_errors(rules, from, to);
    assert!(
        errors.iter().any(|e| e.contains(message)),
        "no `{message}` in {errors:#?}"
    );
}

/// Its errors, then its warnings.
fn both(report: CreationReport) -> [Vec<String>; 2] {
    [report.errors, report.warnings].map(|problems| problems.texts())
}

#[track_caller]
fn priority_report(rules: &Rules, edits: &[(&str, &str)]) -> CreationReport {
    let mut text = PRIORITY.to_owned();
    for (from, to) in edits {
        assert!(text.contains(from), "no `{from}` in the fixture");
        text = text.replacen(from, to, 1);
    }
    Character::from_toml(&text).unwrap().creation_report(rules)
}

#[test]
fn creation_passes_fixture() {
    let character = Character::from_toml(PRIORITY).unwrap();
    assert_eq!(
        character.creation_report(&rules()),
        CreationReport::default()
    );
}

#[test]
fn creation_attribute_limits() {
    let rules = rules();
    assert_creation(
        &rules,
        "agility = 6",
        "agility = 9",
        "Agility: above maximum 8",
    );
    assert_eq!(
        creation_errors(&rules, "agility = 6", "agility = 8"),
        ["Karma: 86 spent, 13 available"]
    );
    let two = "natural maximum: Body, Agility";
    let body_agility = "body = 3\nagility = 6";
    assert_creation(&rules, body_agility, "body = 6\nagility = 7", two);
    assert_creation(&rules, body_agility, "body = 6\nagility = 8", two);
    assert_eq!(
        creation_errors(&rules, "charisma = 4\nedge = 4", "charisma = 8\nedge = 6"),
        ["Karma: 196 spent, 13 available"]
    );
}

#[test]
fn creation_skill_limits() {
    let rules = rules();
    assert_creation(
        &rules,
        "rating = 6",
        "rating = 7",
        "skill `skill/pistols`: above 6",
    );
    assert_creation(
        &rules,
        "\"skill-group/athletics\" = 2",
        "\"skill-group/athletics\" = 7",
        "skill group `skill-group/athletics`: above 6",
    );
    assert_creation(
        &rules,
        "specialization-points = 1",
        "custom-specializations = [\"Ares Predator\"]\nspecialization-points = 1",
        "skill `skill/pistols`: only one specialization at creation",
    );
    let next = "[[skill]]\nid = \"skill/exotic-ranged-weapon\"";
    let artisan = |spec: &str| {
        let to = format!("[[skill]]\nid = \"skill/artisan\"\nrating = 1\n{spec}\n\n{next}");
        creation_errors(&rules, next, &to)
    };
    let needs = "skill `skill/artisan`: needs a specialization".to_owned();
    assert!(artisan("").contains(&needs));
    assert!(!artisan("custom-specializations = [\"Pottery\"]").contains(&needs));
    assert_creation(
        &rules,
        "name = \"knowledge-skill/japanese\"\nkind = \"language\"\nrating = 6",
        "name = \"knowledge-skill/japanese\"\nkind = \"language\"\nrating = 7",
        "knowledge `Japanese`: above 6",
    );
    assert_creation(
        &rules,
        "name = \"knowledge-skill/japanese\"",
        "name = \"knowledge-skill/japanese\"\nspecializations = [\"read-write\", \"speak\"]",
        "knowledge `Japanese`: only one specialization at creation",
    );
}

#[test]
fn creation_native_languages() {
    let rules = rules();
    let natives = |edits: &[(&str, &str)]| {
        let report = priority_report(&rules, edits);
        let lines = report
            .errors
            .texts()
            .into_iter()
            .chain(report.warnings.texts());
        lines.filter(|l| l.contains("native")).collect::<Vec<_>>()
    };
    let japanese = (
        "kind = \"language\"\nrating = 6\npoints = 6",
        "kind = \"language\"\nnative = true",
    );
    let bilingual = (
        "[[quality]]\nid = \"quality/allergy\"",
        "[[quality]]\nid = \"quality/bilingual\"\n\n[[quality]]\nid = \"quality/allergy\"",
    );
    let wine = (
        "kind = \"interest\"\nrating = 6\npoints = 6",
        "kind = \"language\"\nnative = true",
    );
    let english = ("native = true", "rating = 1");
    assert_eq!(natives(&[]), Vec::<String>::new());
    assert_eq!(natives(&[japanese]), ["native languages: 2, at most 1"]);
    assert_eq!(natives(&[japanese, bilingual]), Vec::<String>::new());
    assert_eq!(
        natives(&[japanese, bilingual, wine]),
        ["native languages: 3, at most 2"]
    );
    assert_eq!(natives(&[english]), ["no native language"]);
}

#[test]
fn creation_quality_requirements() {
    let rules = rules();
    let allergy = "[[quality]]\nid = \"quality/allergy\"";
    let lucky = "[[quality]]\nid = \"quality/lucky\"\n\n[[quality]]\nid = \"quality/allergy\"";
    assert_creation(
        &rules,
        allergy,
        lucky,
        "`quality/lucky`: requirements not met",
    );
    assert_creation(
        &rules,
        allergy,
        lucky,
        "`quality/exceptional-attribute`: requirements not met",
    );
    let poser = "[[quality]]\nid = \"quality/elf-poser\"\n\n[[quality]]\nid = \"quality/allergy\"";
    assert_creation(
        &rules,
        allergy,
        poser,
        "`quality/elf-poser`: requirements not met",
    );
}

#[test]
fn creation_magic_requirement() {
    let rules = rules();
    let errors = |magic: &str, attributes: &str, quality: &str| {
        let mut text = BRICK.to_owned();
        if !magic.is_empty() {
            text = magical(&text, magic, attributes);
        }
        text += &format!("\n[[quality]]\nid = \"{quality}\"\n");
        Character::from_toml(&text)
            .unwrap()
            .creation_report(&rules)
            .errors
            .texts()
    };
    let unmet = |q: &str| format!("quality `{q}`: requirements not met");
    let mage = "type = \"magic-type/magician\"";
    let techno = "type = \"magic-type/technomancer\"";
    assert!(
        errors("", "", "quality/astral-chameleon").contains(&unmet("quality/astral-chameleon"))
    );
    assert!(
        errors(techno, "resonance = 1\n", "quality/astral-chameleon")
            .contains(&unmet("quality/astral-chameleon"))
    );
    assert!(
        !errors(mage, "magic = 1\n", "quality/astral-chameleon")
            .contains(&unmet("quality/astral-chameleon"))
    );
    // Still a magic user at Magic 0.
    assert!(
        !errors(mage, "magic = 0\n", "quality/astral-chameleon")
            .contains(&unmet("quality/astral-chameleon"))
    );
    assert!(
        errors(mage, "magic = 1\n", "quality/magic-resistance")
            .contains(&unmet("quality/magic-resistance"))
    );
    assert!(
        !errors("", "", "quality/magic-resistance").contains(&unmet("quality/magic-resistance"))
    );

    // Ruling (user): Sorcery available or technomancer.
    let focused = |magic: &str, attributes: &str| {
        !errors(magic, attributes, "quality/focused-concentration")
            .contains(&unmet("quality/focused-concentration"))
    };
    let aspected =
        |group: &str| format!("type = \"magic-type/aspected-magician\"\naspect = \"{group}\"");
    assert!(!focused("", ""));
    assert!(focused(mage, "magic = 1\n"));
    assert!(focused("type = \"magic-type/mystic-adept\"", "magic = 1\n"));
    assert!(focused(&aspected("skill-group/sorcery"), "magic = 1\n"));
    assert!(!focused(&aspected("skill-group/conjuring"), "magic = 1\n"));
    assert!(!focused("type = \"magic-type/adept\"", "magic = 1\n"));
    let spell = "type = \"magic-type/adept\"\npower = [{ id = \"adept-power/adept-spell\" }]";
    assert!(focused(spell, "magic = 1\n"));
    assert!(focused(techno, "resonance = 1\n"));
}

#[test]
fn creation_skill_restrictions() {
    let rules = rules();
    let blocked = |magic: &str, attributes: &str, skill: &str| {
        let mut text = BRICK.to_owned();
        if !magic.is_empty() {
            text = magical(&text, magic, attributes);
        }
        text += &format!("\n[[skill]]\nid = \"{skill}\"\nrating = 1\n");
        let errors = Character::from_toml(&text)
            .unwrap()
            .creation_report(&rules)
            .errors
            .texts();
        errors
            .into_iter()
            .find(|e| e.starts_with(&format!("skill `{skill}`: not available")))
    };
    let adept = "type = \"magic-type/adept\"";
    let conjurer = "type = \"magic-type/aspected-magician\"\naspect = \"skill-group/conjuring\"";
    let mage = "type = \"magic-type/magician\"";
    let techno = "type = \"magic-type/technomancer\"";
    let magic = "magic = 1\n";
    assert_eq!(
        blocked(adept, magic, "skill/spellcasting").as_deref(),
        Some("skill `skill/spellcasting`: not available to `magic-type/adept`")
    );
    assert_eq!(blocked(adept, magic, "skill/astral-combat"), None);
    assert!(blocked(conjurer, magic, "skill/spellcasting").is_some());
    assert_eq!(blocked(conjurer, magic, "skill/summoning"), None);
    assert_eq!(blocked(conjurer, magic, "skill/assensing"), None);
    assert_eq!(blocked("", "", "skill/arcana"), None);
    assert_eq!(
        blocked("", "", "skill/astral-combat").as_deref(),
        Some("skill `skill/astral-combat`: not available to mundanes")
    );
    assert!(blocked(mage, magic, "skill/compiling").is_some());
    assert_eq!(blocked(techno, "resonance = 1\n", "skill/compiling"), None);
    assert_eq!(blocked(mage, magic, "skill/spellcasting"), None);
    // Q7a: adepts and mystic adepts assense only with Astral Perception.
    let perceiving = "power = [{ id = \"adept-power/astral-perception\" }]";
    for kind in ["magic-type/adept", "magic-type/mystic-adept"] {
        let kind = format!("type = \"{kind}\"");
        assert!(blocked(&kind, magic, "skill/assensing").is_some());
        let with = format!("{kind}\n{perceiving}");
        assert_eq!(blocked(&with, magic, "skill/assensing"), None);
    }

    let report = priority_report(
        &rules,
        &[(
            "\"skill-group/athletics\" = 2\n",
            "\"skill-group/athletics\" = 2\n\"skill-group/sorcery\" = 1\n",
        )],
    );
    assert!(
        report
            .errors
            .texts()
            .contains(&"skill group `skill-group/sorcery`: not available to mundanes".to_owned())
    );
}

#[test]
fn incompetent_skill_group() {
    let rules = rules();
    let incompetent = |pick: &str, skills: &str| {
        let text =
            format!("{PRIORITY}{skills}\n[[quality]]\nid = \"quality/incompetent\"\n{pick}\n");
        Character::from_toml(&text).unwrap()
    };
    let errors = |c: &Character| -> Vec<String> {
        let mut errors = c.check(&rules).texts();
        errors.extend(c.creation_report(&rules).errors.texts());
        errors.retain(|e| e.contains("group") || e.contains("ruled out"));
        errors
    };

    // Unaware: no defaulting, not even for a defaultable member.
    let c = incompetent("group = \"skill-group/electronics\"", "");
    assert_eq!(errors(&c), Vec::<String>::new());
    assert!(
        incompetent("", "")
            .dice_pool(&rules, &SkillId::new("skill/computer"), None)
            .is_some()
    );
    assert!(
        c.dice_pool(&rules, &SkillId::new("skill/computer"), None)
            .is_none()
    );
    assert!(
        c.dice_pool(&rules, &SkillId::new("skill/pistols"), None)
            .is_some()
    );
    let computer = rules
        .skills
        .iter()
        .find(|s| s.id == SkillId::new("skill/computer"))
        .unwrap();
    assert!(!c.skill_available(&rules, computer));

    let c = incompetent(
        "group = \"skill-group/electronics\"",
        "\n[[skill]]\nid = \"skill/computer\"\nrating = 1\n",
    );
    assert_eq!(
        errors(&c),
        ["skill `skill/computer`: ruled out by `quality/incompetent`"]
    );
    let c = incompetent("group = \"skill-group/athletics\"", "");
    assert_eq!(
        errors(&c),
        ["skill group `skill-group/athletics`: ruled out by `quality/incompetent`"]
    );
    let c = incompetent("group = \"skill-group/sorcery\"", "");
    assert_eq!(
        errors(&c),
        [
            "quality `quality/incompetent`: skill group `skill-group/sorcery` not available to mundanes"
        ]
    );

    for (pick, message) in [
        ("", "needs a skill group"),
        ("group = \"nope\"", "unknown skill group `nope`"),
    ] {
        assert!(
            errors(&incompetent(pick, ""))
                .iter()
                .any(|e| e.ends_with(message)),
            "{message}"
        );
    }
    let text = format!(
        "{PRIORITY}\n[[quality]]\nid = \"quality/lucky\"\ngroup = \"skill-group/electronics\"\n"
    );
    let lucky = Character::from_toml(&text).unwrap();
    assert!(
        errors(&lucky)
            .iter()
            .any(|e| e.ends_with("takes no skill group"))
    );
}

/// The character `base` with `extra` and the quality.
fn with(base: &str, extra: &str, quality: &str) -> Character {
    let text = format!("{base}{extra}\n[[quality]]\nid = \"{quality}\"\n");
    Character::from_toml(&text).unwrap()
}

/// The points used of the pool.
fn used(rules: &Rules, c: &Character, name: &str) -> u32 {
    let pools = c.pools(rules);
    pools.iter().find(|p| p.name == name).unwrap().used
}

#[test]
fn schooling_halves_the_ranks_of_its_kind_together() {
    let rules = rules();
    let skill = |name: &str, kind: &str, rest: &str| {
        format!("\n[[knowledge]]\nname = {{ custom = \"{name}\" }}\nkind = \"{kind}\"\n{rest}\n")
    };
    let spec = "custom-specializations = [\"Any\"]";
    for (quality, kind) in [
        ("quality/college-education", "academic"),
        ("quality/technical-school-education", "professional"),
        ("quality/school-of-hard-knocks", "street"),
        ("quality/linguist", "language"),
    ] {
        let change = |knowledge: &str| {
            let [none, some] = ["", knowledge].map(|k| with(BRICK, k, quality));
            let points = |c: &Character| used(&rules, c, "free knowledge points");
            let [before, after] = [none.karma(&rules), some.karma(&rules)];
            (
                points(&some) - points(&none),
                after.knowledge - before.knowledge,
                after.specializations - before.specializations,
            )
        };
        // 3 + 6 + 1 Karma, halved once; the specialization costs all of its 7.
        let karma =
            skill("A", kind, &format!("rating = 3\n{spec}")) + &skill("B", kind, "rating = 1");
        // 1 + 2 + 3 + 1 = 7, rounded up.
        assert_eq!(change(&karma), (0, 4, 7), "{quality}");
        // 3 + 2 points together 3, and one more for the specialization.
        let points = skill(
            "A",
            kind,
            &format!("rating = 3\npoints = 3\n{spec}\nspecialization-points = 1"),
        ) + &skill("B", kind, "rating = 2\npoints = 2");
        assert_eq!(change(&points), (4, 0, 0), "{quality}");
        assert_eq!(change(&skill("C", "interest", "rating = 3")), (0, 6, 0));
    }
}

#[test]
fn uncouth_and_uneducated() {
    let rules = rules();
    let used = |c: &Character, name: &str| used(&rules, c, name);
    let skill_points = |c: &Character| used(c, "skill points");

    // Uncouth: Social ranks cost double skill points (etiquette, con 6 each),
    // the Combat spec point does not.
    let kyra = Character::from_toml(PRIORITY).unwrap();
    let uncouth = with(PRIORITY, "", "quality/uncouth");
    assert_eq!(skill_points(&kyra), 36);
    assert_eq!(skill_points(&uncouth), 48);
    assert!(
        kyra.dice_pool(&rules, &SkillId::new("skill/intimidation"), None)
            .is_some()
    );
    assert!(
        uncouth
            .dice_pool(&rules, &SkillId::new("skill/intimidation"), None)
            .is_none()
    );
    assert!(
        situational_of(&uncouth, &rules)
            .contains(&("condition/resisting-impulsive-acts".to_owned(), -2))
    );
    let etiquette = "id = \"skill/etiquette\"\nrating = 6\npoints = 6\n";
    let street = format!("{etiquette}specializations = [\"street\"]\nspecialization-points = 1\n");
    let spec = PRIORITY.replace(etiquette, &street);
    assert_eq!(skill_points(&with(&spec, "", "quality/uncouth")), 50);
    let acting = PRIORITY.replace("\"skill-group/stealth\" = 3", "\"skill-group/acting\" = 3");
    let errors = with(&acting, "", "quality/uncouth")
        .creation_report(&rules)
        .errors
        .texts();
    assert!(
        errors.contains(
            &"skill group `skill-group/acting`: ruled out by `quality/uncouth`".to_owned()
        )
    );
    let acting = |c: &Character| {
        [
            "skill-group/athletics",
            "skill-group/acting",
            "skill-group/influence",
        ]
        .map(|g| c.group_available(&rules, g))
    };
    assert_eq!(acting(&uncouth), [true, false, false]);

    // Point-buy: Acting all at 1 is a group (5) without Uncouth; with it only
    // single ranks at double Karma (3 x 2 x 2).
    let members = "\n[[skill]]\nid = \"skill/con\"\nrating = 1\n\n[[skill]]\nid = \"skill/impersonation\"\nrating = 1\n\n[[skill]]\nid = \"skill/performance\"\nrating = 1\n";
    let brick = Character::from_toml(BRICK)
        .unwrap()
        .karma(&rules)
        .active_skills;
    let plain = with(BRICK, members, "quality/lucky")
        .karma(&rules)
        .active_skills;
    assert_eq!(plain - brick, 5);
    let doubled = with(BRICK, members, "quality/uncouth")
        .karma(&rules)
        .active_skills;
    assert_eq!(doubled - brick, 12);
    let street =
        "\n[[skill]]\nid = \"skill/etiquette\"\nrating = 1\nspecializations = [\"street\"]\n";
    let specs = |q| with(BRICK, street, q).karma(&rules).specializations;
    assert_eq!(specs("quality/uncouth") - specs("quality/lucky"), 7);

    // Uneducated: double Karma for Technical ranks and specializations and
    // academic/professional knowledge; Outdoors counts as Technical through
    // Navigation, so its group costs 10 and single ranks (2 x 2 + 2 + 2) win.
    let uneducated = |extra: &str| with(BRICK, extra, "quality/uneducated").karma(&rules);
    let computer =
        "\n[[skill]]\nid = \"skill/computer\"\nrating = 2\nspecializations = [\"hacking\"]\n";
    let karma = uneducated(computer);
    assert_eq!(karma.active_skills - brick, 12);
    assert_eq!(karma.specializations, 14 + 14);
    let academic =
        "\n[[knowledge]]\nname = \"knowledge-skill/chemistry\"\nkind = \"academic\"\nrating = 2\n";
    assert_eq!(uneducated(academic).knowledge, 6 + 6);
    // 7 Karma or a point for a knowledge specialization, here doubled.
    let anatomy = format!("{academic}custom-specializations = [\"Anatomy\"]\n");
    let plain = with(BRICK, &anatomy, "quality/lucky")
        .karma(&rules)
        .specializations;
    let double = uneducated(&anatomy).specializations;
    assert_eq!(double - uneducated("").specializations, 14);
    assert_eq!(
        plain
            - with(BRICK, "", "quality/lucky")
                .karma(&rules)
                .specializations,
        7
    );
    let paid = format!("{anatomy}specialization-points = 1\n");
    assert_eq!(
        uneducated(&paid).specializations,
        uneducated("").specializations
    );
    assert_eq!(
        used(
            &with(BRICK, &paid, "quality/uneducated"),
            "free knowledge points"
        ),
        2
    );
    let outdoors = "\n[[skill]]\nid = \"skill/navigation\"\nrating = 1\n\n[[skill]]\nid = \"skill/survival\"\nrating = 1\n\n[[skill]]\nid = \"skill/tracking\"\nrating = 1\n";
    assert_eq!(
        with(BRICK, outdoors, "quality/lucky")
            .karma(&rules)
            .active_skills
            - brick,
        5
    );
    assert_eq!(uneducated(outdoors).active_skills - brick, 8);
    assert!(
        with(BRICK, "", "quality/uneducated")
            .dice_pool(&rules, &SkillId::new("skill/computer"), None)
            .is_none()
    );

    // Uneducated, Priority: double points for Technical ranks (first aid 5),
    // groups (Electronics 3) and academic knowledge (2, beyond the free 16).
    let technical = PRIORITY.replace(
        "\"skill-group/stealth\" = 3",
        "\"skill-group/electronics\" = 3",
    );
    let chemistry = academic.replace("rating = 2", "rating = 2\npoints = 2");
    let c = with(&technical, &chemistry, "quality/uneducated");
    assert_eq!(used(&c, "skill group points"), 2 + 6);
    assert_eq!(used(&c, "free knowledge points"), 16);
    assert_eq!(skill_points(&c), 36 + 5 + 4);

    // Converting spends double points on Social ranks and never overspends.
    let con = "\n[[skill]]\nid = \"skill/con\"\nrating = 6\n";
    let text = format!("{BRICK}{con}\n[[quality]]\nid = \"quality/uncouth\"\n");
    let c = converted(&rules, &text, false);
    let pools = c.pools(&rules);
    let pool = pools.iter().find(|p| p.name == "skill points").unwrap();
    assert!(pool.used <= pool.available, "{pool:?}");
    assert!(
        c.skills
            .iter()
            .any(|p| p.id == SkillId::new("skill/con") && p.points > 0)
    );
}

#[test]
fn creation_contact_limit() {
    let rules = rules();
    assert_creation(
        &rules,
        "loyalty = 2",
        "loyalty = 4",
        "contact `Fixer`: more than 7 Karma",
    );
    assert_eq!(
        creation_errors(&rules, "loyalty = 2", "loyalty = 3"),
        Vec::<String>::new()
    );
}

#[test]
fn creation_methods_need_run_faster() {
    let rules = rules();
    let errors = |text: &str| {
        Character::from_toml(text)
            .unwrap()
            .creation_report(&rules)
            .errors
            .texts()
    };
    let core_only = "creation method: not in the allowed books".to_owned();
    let without = |text: &str| text.replace("books = [\"book/rf\"]", "books = []");
    assert!(!errors(PRIORITY).contains(&core_only));
    assert!(!errors(POINT_BUY).contains(&core_only));
    assert!(errors(&without(POINT_BUY)).contains(&core_only));
    let sum = PRIORITY.replace("method = \"priority\"", "method = \"sum-to-ten\"");
    assert!(errors(&sum).contains(&core_only));
}

#[test]
fn creation_point_buy_has_no_level() {
    let text = POINT_BUY.replace(
        "method = \"point-buy\"",
        "method = \"point-buy\"\nlevel = \"street\"",
    );
    let errors = Character::from_toml(&text)
        .unwrap()
        .creation_report(&rules())
        .errors
        .texts();
    assert_eq!(errors, ["point-buy has no play levels"]);
}

#[test]
fn creation_quality_caps() {
    let rules = rules();
    assert_creation(
        &rules,
        "id = \"quality/exceptional-attribute\"",
        "id = \"quality/lucky\"\n\n[[quality]]\nid = \"quality/exceptional-attribute\"",
        "positive qualities: 26 Karma, at most 25",
    );
    let allergy = "severity = \"mild\"";
    assert_eq!(
        creation_errors(&rules, allergy, "severity = \"extreme\""),
        Vec::<String>::new()
    );
    assert_creation(
        &rules,
        "severity = \"mild\"",
        "severity = \"extreme\"\n\n[[quality]]\nid = \"quality/combat-paralysis\"",
        "negative qualities: 37 Karma, at most 25",
    );
}

#[test]
fn creation_point_buy_budgets() {
    let rules = rules();
    let report = |text: &str| {
        let mut c = Character::from_toml(text).unwrap();
        c.rules.books.push(RUN_FASTER.into());
        c.creation_report(&rules)
    };
    // karma_point_buy's lines, contacts less CHA 1 x 3:
    // 90 + 75 + 93 + 14 + 6 + 3 + 14 - 10 = 285.
    assert_eq!(
        both(report(BRICK)),
        [
            vec![],
            vec![
                "free knowledge points: 4 unspent".to_owned(),
                "Karma: 515 unspent, lost after creation".to_owned(),
            ],
        ]
    );

    // Seattle gangs from 3 free points: knowledge 6 -> 0 Karma.
    let gangs = "kind = \"street\"\nrating = 3";
    let free = BRICK.replace(gangs, &format!("{gangs}\npoints = 3"));
    assert_eq!(
        report(&free).warnings.texts(),
        [
            "free knowledge points: 1 unspent",
            "Karma: 521 unspent, lost after creation"
        ]
    );
    let over = BRICK.replace(gangs, "kind = \"street\"\nrating = 5\npoints = 5");
    assert_eq!(
        report(&over).errors.texts(),
        ["free knowledge points: 5 spent, 4 available"]
    );

    // + 5 x 93 attribute ranks (Str 6-9 30, Bod 8-9 17, Rea 2-5 14, Wil 2-5 14,
    // Edg 3-6 18), Agi 2-4 45 and a 5 Karma contact = 515.
    let full = BRICK
        .replace("body = 7", "body = 9")
        .replace("agility = 1", "agility = 4")
        .replace("reaction = 1", "reaction = 5")
        .replace("strength = 5", "strength = 9")
        .replace("willpower = 1", "willpower = 5")
        .replace("edge = 2", "edge = 6")
        .replace(
            "[[quality]]\nid = \"quality/high",
            "[[contact]]\nname = \"Bartender\"\nconnection = 3\nloyalty = 2\n\n[[quality]]\nid = \"quality/high",
        );
    assert_eq!(
        both(report(&full)),
        [vec![], vec!["free knowledge points: 4 unspent".to_owned()],]
    );
    let one_over = full.replace("loyalty = 2\n\n[[quality]]", "loyalty = 3\n\n[[quality]]");
    assert_eq!(
        report(&one_over).errors.texts(),
        ["Karma: 801 spent, 800 available"]
    );
}

#[test]
fn creation_priority_letters() {
    let rules = rules();
    assert_creation(
        &rules,
        "skills = \"B\"",
        "skills = \"A\"",
        "priority A: chosen more than once",
    );
    assert_creation(
        &rules,
        "metatype = \"C\"",
        "metatype = \"E\"",
        "metatype `metatype/elf`: not available at priority E",
    );
}

/// `PRIORITY` as an adept at magic B with `magic`, skills dropped to E.
fn adept_report(rules: &Rules, magic: &str, edits: &[(&str, &str)]) -> CreationReport {
    let mut text = magical(
        PRIORITY,
        "type = \"magic-type/adept\"",
        &format!("magic = {magic}\n"),
    )
    .replacen("magic = \"E\"", "magic = \"B\"", 1)
    .replacen("skills = \"B\"", "skills = \"E\"", 1);
    for (from, to) in edits {
        assert!(text.contains(from), "no `{from}` in the fixture");
        text = text.replacen(from, to, 1);
    }
    Character::from_toml(&text).unwrap().creation_report(rules)
}

#[test]
fn creation_magic_priority() {
    let rules = rules();
    let magic_errors = |report: CreationReport| -> Vec<String> {
        let magic = |e: &&String| e.contains("Magic") || e.contains("magic");
        report
            .errors
            .texts()
            .iter()
            .filter(magic)
            .cloned()
            .collect()
    };
    assert_eq!(
        magic_errors(adept_report(&rules, "6", &[])),
        Vec::<String>::new()
    );
    assert_eq!(
        magic_errors(adept_report(&rules, "7", &[])),
        ["Magic: above maximum 6"]
    );
    let exceptional = [("attribute = \"agility\"", "attribute = \"magic\"")];
    assert_eq!(
        magic_errors(adept_report(&rules, "7", &exceptional)),
        Vec::<String>::new()
    );
    assert_eq!(
        magic_errors(adept_report(&rules, "5", &[])),
        ["Magic: below starting rating 6"]
    );
    // Magic at its maximum does not count toward the one-at-maximum rule.
    let agility_max = [("agility = 6", "agility = 7")];
    let report = adept_report(&rules, "6", &agility_max);
    assert!(
        !report
            .errors
            .texts()
            .iter()
            .any(|e| e.contains("natural maximum"))
    );
    assert_eq!(
        magic_errors(adept_report(
            &rules,
            "6",
            &[("magic = \"B\"", "magic = \"E\"")]
        )),
        ["magic type `magic-type/adept`: not available at priority E"]
    );
    // Only the free ranks: a magic rating at its start costs nothing.
    let text = magical(PRIORITY, "type = \"magic-type/adept\"", "magic = 6\n").replacen(
        "magic = \"E\"",
        "magic = \"B\"",
        1,
    );
    let character = Character::from_toml(&text).unwrap();
    assert_eq!(character.attribute_karma(&rules, Attribute::Magic), 0);

    let mundane = priority_report(&rules, &[("magic = \"E\"", "magic = \"D\"")]);
    assert!(
        mundane
            .warnings
            .texts()
            .contains(&"magic priority D: no magic type chosen".to_owned()),
        "{mundane:#?}"
    );
}

#[test]
fn creation_powers() {
    let rules = rules();
    // Brick (point-buy troll): Pistols 5.
    let character = |magic: &str, rating: u8| {
        let text = magical(BRICK, magic, &format!("magic = {rating}\n"));
        Character::from_toml(&text).unwrap()
    };
    let report = |c: &Character| {
        assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
        let r = c.creation_report(&rules);
        let lines = r.errors.texts().into_iter().chain(r.warnings.texts());
        lines.filter(|l| l.contains("ower")).collect::<Vec<_>>()
    };
    let adept = |powers: &str, rating| {
        character(
            &format!("type = \"magic-type/adept\"\npower = [{powers}]"),
            rating,
        )
    };
    // 1.5 + 0.5 + 0.25 x 2 = 2.5 of Magic 3.
    let some = r#"{ id = "adept-power/improved-reflexes", level = 1 }, { id = "adept-power/critical-strike", skill = "skill/blades" }, { id = "adept-power/danger-sense", level = 2 }"#;
    let a = adept(some, 3);
    assert_eq!(a.power_points(&rules), (2.5, 3.0));
    // Shown as "spent 0", not "-0".
    assert!(adept("", 3).power_points(&rules).0.is_sign_positive());
    assert_eq!(report(&a), ["Power Points: 0.5 unspent"]);
    assert_eq!(
        report(&adept(some, 2)),
        ["Power Points: 2.5 spent, 2 available"]
    );
    assert_eq!(
        report(&adept(
            r#"{ id = "adept-power/danger-sense", level = 4 }"#,
            3
        )),
        [
            "power `adept-power/danger-sense`: level 4, at most Magic 3",
            "Power Points: 2 unspent",
        ]
    );
    // Q3: Pistols 5 allows at most ceil(7.5) - 5 = 3 levels.
    assert_eq!(
        report(&adept(
            r#"{ id = "adept-power/improved-ability", skill = "skill/pistols", level = 4 }"#,
            6
        )),
        [
            "power `adept-power/improved-ability`: level 4, at most 3 for `skill/pistols` rated 5",
            "Power Points: 4 unspent",
        ]
    );

    let mystic = |rest: &str, rating| {
        character(
            &format!("type = \"magic-type/mystic-adept\"\n{rest}"),
            rating,
        )
    };
    let m = mystic(
        "power-points = 2\npower = [{ id = \"adept-power/astral-perception\" }]",
        3,
    );
    assert_eq!(m.karma(&rules).power_points, 10);
    assert_eq!(report(&m), ["Power Points: 1 unspent"]);
    assert_eq!(
        report(&mystic("power-points = 4", 3)),
        [
            "power points: 4, at most Magic 3",
            "Power Points: 4 unspent"
        ]
    );
    assert_eq!(
        report(&character(
            "type = \"magic-type/adept\"\npower-points = 1",
            1
        )),
        [
            "power-points: only mystic adepts buy Power Points",
            "Power Points: 1 unspent",
        ]
    );
    assert_eq!(
        report(&character(
            "type = \"magic-type/magician\"\npower = [{ id = \"adept-power/astral-perception\" }]",
            1
        )),
        [
            "adept powers: not available to `magic-type/magician`",
            "Power Points: 1 spent, 0 available",
        ]
    );
}

#[test]
fn adept_spell() {
    let rules = rules();
    // Karma for spells, and the report lines about them.
    let spells = |kind: &str, power: &str, lists: &str| {
        let magic = format!("type = \"{kind}\"\npower = [{power}]\n{lists}");
        let c = Character::from_toml(&magical(BRICK, &magic, "magic = 3\n")).unwrap();
        let r = c.creation_report(&rules);
        let mut lines: Vec<_> = r
            .errors
            .texts()
            .into_iter()
            .chain(r.warnings.texts())
            .collect();
        lines.retain(|l| l.contains("spell"));
        (c.karma(&rules).spells, lines)
    };
    let power = r#"{ id = "adept-power/adept-spell" }"#;
    let one = r#"spell = [{ id = "spell/manabolt" }]"#;
    let two = r#"spell = [{ id = "spell/manabolt" }, { id = "spell/manaball" }]"#;
    assert_eq!(spells("magic-type/adept", power, one), (0, vec![]));
    let none = spells("magic-type/adept", power, "").1;
    assert_eq!(none, ["0 of 1 free spells chosen"]);
    let many = spells("magic-type/adept", power, two).1;
    assert_eq!(many, ["spells, rituals and preparations: 2, at most 1"]);
    let without = spells("magic-type/adept", "", one).1;
    assert!(without.contains(
        &"spells: skill `skill/spellcasting` not available to `magic-type/adept`".to_owned()
    ));
    // A mystic adept learns more for Karma, and the free one is a spell.
    let rate = u32::from(rules.point_buy.spell);
    assert_eq!(spells("magic-type/mystic-adept", power, two).0, rate);
    let preparation = r#"preparation = [{ id = "spell/manabolt" }]"#;
    assert_eq!(
        spells("magic-type/mystic-adept", power, preparation).0,
        rate
    );
}

#[test]
fn power_level_max() {
    let rules = rules();
    // Brick (point-buy troll): Pistols 5.
    let max = |power: &str, magic: u8| {
        let text = magical(
            BRICK,
            &format!("type = \"magic-type/adept\"\npower = [{power}]"),
            &format!("magic = {magic}\n"),
        );
        let c = Character::from_toml(&text).unwrap();
        c.power_level_max(&rules, &c.magic.as_ref().unwrap().powers[0])
    };
    assert_eq!(
        max(r#"{ id = "adept-power/danger-sense", level = 1 }"#, 4),
        4
    );
    assert_eq!(
        max(r#"{ id = "adept-power/improved-reflexes", level = 1 }"#, 6),
        3
    );
    let pistols = r#"{ id = "adept-power/improved-ability", skill = "skill/pistols", level = 1 }"#;
    assert_eq!(max(pistols, 6), 3);
    assert_eq!(max(pistols, 2), 2);
}

#[test]
fn power_cap_and_requires() {
    let rules = rules();
    let adept = |powers: &str| {
        let magic = format!("type = \"magic-type/adept\"\npower = [{powers}]");
        let text = magical(BRICK, &magic, "magic = 4\n");
        Character::from_toml(&format!("{text}\n[rules]\nbooks = [\"book/sg\"]\n")).unwrap()
    };
    let errors = |c: &Character| {
        let r = c.creation_report(&rules);
        let mut e: Vec<_> = c
            .check(&rules)
            .texts()
            .into_iter()
            .chain(r.errors.texts())
            .collect();
        e.retain(|e| e.contains("power `"));
        e
    };
    let flexible = adept(r#"{ id = "adept-power/flexibility", level = 1 }"#);
    assert_eq!(
        flexible.power_level_max(&rules, &flexible.magic.as_ref().unwrap().powers[0]),
        3
    );
    assert_eq!(
        errors(&adept(r#"{ id = "adept-power/flexibility", level = 4 }"#)),
        ["power `adept-power/flexibility`: needs a level from 1 to 3"]
    );
    // Stacked picks (free mentor + bought, ruling Q8) are capped together; creation
    // alone sums them, so `check`'s "listed twice" for two bought ones stays out.
    let stacked = adept(
        r#"{ id = "adept-power/flexibility", level = 1 }, { id = "adept-power/flexibility", level = 3 }"#,
    );
    let creation = stacked.creation_report(&rules).errors.texts();
    assert!(
        creation.contains(&"power `adept-power/flexibility`: level 4, at most 3".to_owned()),
        "{creation:?}"
    );
    let rage = r#"{ id = "adept-power/berserkers-rage" }"#;
    assert_eq!(
        errors(&adept(rage)),
        ["power `adept-power/berserkers-rage`: requirements not met"]
    );
    let with_berserk = adept(&format!(r#"{rage}, {{ id = "adept-power/berserk" }}"#));
    assert_eq!(errors(&with_berserk), Vec::<String>::new());
}

#[test]
fn creation_spells() {
    let rules = rules();
    // Magician at B: Magic 4, 7 free spells, at most 8 (Magic x 2).
    let character = |magic: &str| {
        let text =
            magical(PRIORITY, magic, "magic = 4\n").replacen("magic = \"E\"", "magic = \"B\"", 1);
        Character::from_toml(&text).unwrap()
    };
    let spells = |n: usize| {
        let ids = [
            "spell/fireball",
            "spell/heal",
            "spell/manabolt",
            "spell/punch",
            "spell/clout",
            "spell/blast",
            "spell/stunbolt",
        ];
        let list: Vec<_> = ids
            .iter()
            .take(n)
            .map(|i| format!("{{ id = \"{i}\" }}"))
            .collect();
        format!("spell = [{}]", list.join(", "))
    };
    let report = |c: &Character| {
        let r = c.creation_report(&rules);
        let lines = r.errors.texts().into_iter().chain(r.warnings.texts());
        lines
            .filter(|l| {
                ["spell", "ritual", "preparation"]
                    .iter()
                    .any(|w| l.contains(w))
            })
            .collect::<Vec<_>>()
    };
    let magician = |rest: &str| {
        character(&format!(
            "type = \"magic-type/magician\"\nfree-skills = [\"skill/pistols\"]\n{rest}"
        ))
    };
    let seven = magician(&spells(7));
    assert!(report(&seven).is_empty(), "{:?}", report(&seven));
    assert_eq!(seven.karma(&rules).spells, 0);
    assert_eq!(report(&magician(&spells(5))), ["5 of 7 free spells chosen"]);
    // Adept rituals (SG-DE p.142) are not for magicians.
    let attune = magician(&format!(
        "{}\nritual = [{{ id = \"ritual/attune-item\" }}]",
        spells(6)
    ));
    assert_eq!(
        report(&attune),
        ["ritual `ritual/attune-item`: requirements not met"]
    );
    // Two beyond the free seven, 5 Karma each; nine is over the cap.
    let nine = magician(&format!(
        "{}\npreparation = [{{ id = \"spell/heal\" }}]\nritual = [{{ id = \"ritual/ward\" }}]",
        spells(7)
    ));
    assert_eq!(nine.karma(&rules).spells, 10);
    assert_eq!(
        report(&nine),
        ["spells, rituals and preparations: 9, at most 8"]
    );

    let aspected = |aspect: &str, rest: &str| {
        character(&format!(
            "type = \"magic-type/aspected-magician\"\naspect = \"{aspect}\"\n{rest}"
        ))
    };
    assert!(
        report(&aspected(
            "skill-group/sorcery",
            "spell = [{ id = \"spell/heal\" }]\nritual = [{ id = \"ritual/ward\" }]"
        ))
        .is_empty()
    );
    assert_eq!(
        report(&aspected(
            "skill-group/sorcery",
            "preparation = [{ id = \"spell/heal\" }]"
        )),
        ["preparations: skill `skill/alchemy` not available to `magic-type/aspected-magician`"]
    );
    assert_eq!(
        report(&aspected(
            "skill-group/enchanting",
            "spell = [{ id = \"spell/heal\" }]\nritual = [{ id = \"ritual/ward\" }]"
        )),
        [
            "spells: skill `skill/spellcasting` not available to `magic-type/aspected-magician`",
            "rituals: skill `skill/ritual-spellcasting` not available to `magic-type/aspected-magician`",
        ]
    );

    // Point-buy: no free spells.
    let text = magical(
        BRICK,
        "type = \"magic-type/magician\"\nspell = [{ id = \"spell/heal\" }]",
        "magic = 1\n",
    );
    let point_buy = Character::from_toml(&text).unwrap();
    assert_eq!(point_buy.karma(&rules).spells, 5);
    assert!(report(&point_buy).is_empty(), "{:?}", report(&point_buy));
}

#[test]
fn creation_complex_forms() {
    let rules = rules();
    let report = |c: &Character| {
        let r = c.creation_report(&rules);
        let lines = r.errors.texts().into_iter().chain(r.warnings.texts());
        lines
            .filter(|l| l.contains("complex form"))
            .collect::<Vec<_>>()
    };
    let forms = |n: usize| {
        let ids = [
            "complex-form/cleaner",
            "complex-form/editor",
            "complex-form/static-veil",
            "complex-form/pulse-storm",
            "complex-form/puppeteer",
            "complex-form/resonance-channel",
            "complex-form/resonance-spike",
            "complex-form/resonance-veil",
        ];
        let list: Vec<_> = ids
            .iter()
            .take(n)
            .map(|i| format!("{{ id = \"{i}\" }}"))
            .collect();
        format!("complex-form = [{}]", list.join(", "))
    };
    // Technomancer at B: Resonance 4, 4 free forms, at most 8 (Resonance x 2).
    let techno = |rest: &str| {
        let magic = format!("type = \"magic-type/technomancer\"\n{rest}");
        let text = magical(PRIORITY, &magic, "resonance = 4\n").replacen(
            "magic = \"E\"",
            "magic = \"B\"",
            1,
        );
        Character::from_toml(&text).unwrap()
    };
    let four = techno(&forms(4));
    assert!(report(&four).is_empty(), "{:?}", report(&four));
    assert_eq!(four.karma(&rules).complex_forms, 0);
    assert_eq!(
        report(&techno(&forms(2))),
        ["2 of 4 free complex forms chosen"]
    );
    // Five beyond the free four, 4 Karma each (Core p.98 / GRW p.98).
    let nine = techno(&forms(8).replace(
        "]",
        ", { id = \"complex-form/infusion-of-matrix-attribute\", matrix-attribute = \"attack\" }]",
    ));
    assert_eq!(nine.karma(&rules).complex_forms, 20);
    assert_eq!(report(&nine), ["complex forms: 9, at most 8"]);

    let magician = magical(
        PRIORITY,
        "type = \"magic-type/magician\"\ncomplex-form = [{ id = \"complex-form/editor\" }]",
        "magic = 2\n",
    );
    assert_eq!(
        report(&Character::from_toml(&magician).unwrap()),
        [
            "complex forms: not available to `magic-type/magician`",
            "complex forms: 1, at most 0",
        ]
    );

    // Point-buy: no free forms.
    let text = magical(
        BRICK,
        &format!("type = \"magic-type/technomancer\"\n{}", forms(1)),
        "resonance = 1\n",
    );
    let point_buy = Character::from_toml(&text).unwrap();
    assert_eq!(point_buy.karma(&rules).complex_forms, 4);
    assert!(report(&point_buy).is_empty(), "{:?}", report(&point_buy));
}

#[test]
fn creation_sprites() {
    let rules = rules();
    // Resonance 4, Logic 2.
    let techno = |kind: &str, tasks: &[u8]| {
        let sprites = tasks.iter();
        let sprites = sprites.map(|tasks| format!("{{ id = \"sprite/data\", tasks = {tasks} }}"));
        let sprites = sprites.collect::<Vec<_>>().join(", ");
        let magic = format!("type = \"magic-type/{kind}\"\nsprite = [{sprites}]");
        let text = magical(BRICK, &magic, "resonance = 4\n");
        let mut c = Character::from_toml(&text).unwrap();
        c.set_natural(&rules, Attribute::Logic, 2);
        c
    };
    let report = |c: &Character| {
        let mut errors = c.creation_report(&rules).errors.texts();
        errors.retain(|e| e.contains("sprite"));
        errors
    };
    // Two of a kind are fine.
    let two = techno("technomancer", &[3, 1]);
    assert_eq!(report(&two), Vec::<String>::new());
    assert_eq!(two.karma(&rules).sprites, 4);
    let paid = two.karma_budget(&rules).0;
    assert_eq!(paid - techno("technomancer", &[]).karma_budget(&rules).0, 4);
    assert_eq!(
        report(&techno("technomancer", &[1, 1, 1])),
        ["sprites: 3, at most Logic 2"]
    );
    assert_eq!(
        report(&techno("magician", &[1])),
        ["sprites: not available to `magic-type/magician`"]
    );
    let idle = techno("technomancer", &[0]).check(&rules).texts();
    assert_eq!(idle, ["sprite `sprite/data`: needs at least one task"]);

    let sprite = rules.sprites.iter().find(|s| s.id == "sprite/data");
    let sprite = sprite.unwrap();
    let level = two.sprite_level(&rules);
    assert_eq!(level, 4);
    let values = MatrixAttribute::ALL.map(|a| sprite.attribute(a, level));
    assert_eq!(values, [3, 4, 8, 5]);
    let Initiative { base, dice } = sprite.initiative(level);
    assert_eq!((base, dice), (12, 4));
    assert_eq!((Sprite::monitor(4), Sprite::monitor(5)), (10, 11));
}

#[test]
fn creation_free_skills() {
    let rules = rules();
    let character = |magic: &str, attributes: &str, edits: &[(&str, &str)]| {
        let mut text =
            magical(PRIORITY, magic, attributes).replacen("magic = \"E\"", "magic = \"B\"", 1);
        for (from, to) in edits {
            assert!(text.contains(from), "no `{from}` in the fixture");
            text = text.replacen(from, to, 1);
        }
        Character::from_toml(&text).unwrap()
    };
    let free = |c: Character| {
        let report = c.creation_report(&rules);
        let lines = report
            .errors
            .texts()
            .into_iter()
            .chain(report.warnings.texts());
        lines
            .filter(|l| l.contains("free skill"))
            .collect::<Vec<_>>()
    };
    let adept = |skills: &str| format!("type = \"magic-type/adept\"\nfree-skills = {skills}");
    let six = "magic = 6\n";
    assert_eq!(
        free(character(&adept("[\"skill/pistols\"]"), six, &[])),
        Vec::<String>::new()
    );
    assert_eq!(
        free(character(&adept("[]"), six, &[])),
        ["magic type `magic-type/adept`: 0 of 1 free skills chosen"]
    );
    assert_eq!(
        free(character(
            &adept("[\"skill/pistols\", \"skill/perception\"]"),
            six,
            &[]
        )),
        ["magic type `magic-type/adept`: 2 free skills, at most 1"]
    );
    // Ranks 5-6 above the free 4 with Karma: 2 x (5 + 6).
    let karma = character(
        &adept("[\"skill/pistols\"]"),
        six,
        &[("rating = 6\npoints = 6", "rating = 6")],
    )
    .karma(&rules);
    assert_eq!(karma.active_skills, 22);

    let magician = "type = \"magic-type/magician\"\nfree-skills = [\"skill/pistols\"]";
    assert_eq!(
        free(character(magician, "magic = 4\n", &[])),
        [
            "free skill `skill/pistols`: not allowed for magic type `magic-type/magician`",
            "magic type `magic-type/magician`: 1 of 2 free skills chosen",
        ]
    );
    let techno =
        "type = \"magic-type/technomancer\"\nfree-skills = [\"skill/hacking\", \"skill/pistols\"]";
    let hacking =
        "[[skill]]\nid = \"skill/hacking\"\nrating = 4\n\n[[skill]]\nid = \"skill/pistols\"";
    assert_eq!(
        free(character(
            techno,
            "resonance = 4\n",
            &[("[[skill]]\nid = \"skill/pistols\"", hacking)]
        )),
        [
            "free skill `skill/pistols`: not allowed for magic type `magic-type/technomancer`",
            "magic type `magic-type/technomancer`: 2 of 3 free skills chosen",
        ]
    );

    // Aspected at B: the aspect group at 4; group points count above it.
    let aspected = "type = \"magic-type/aspected-magician\"\naspect = \"skill-group/sorcery\"";
    let c = character(aspected, "magic = 5\n", &[]);
    assert_eq!(
        c.skill_rating(&rules, &SkillId::new("skill/spellcasting"), None),
        4
    );
    let group_points = |c: Character| {
        let pools = c.pools(&rules);
        pools
            .into_iter()
            .find(|p| p.name == "skill group points")
            .unwrap()
            .used
    };
    assert_eq!(group_points(c), 5);
    let sorcery = (
        "\"skill-group/stealth\" = 3",
        "\"skill-group/stealth\" = 3\n\"skill-group/sorcery\" = 5",
    );
    assert_eq!(
        group_points(character(aspected, "magic = 5\n", &[sorcery])),
        6
    );
    let below = (
        "\"skill-group/stealth\" = 3",
        "\"skill-group/stealth\" = 3\n\"skill-group/sorcery\" = 2",
    );
    assert_eq!(
        character(aspected, "magic = 5\n", &[below])
            .check(&rules)
            .texts(),
        ["skill group `skill-group/sorcery`: below its free rating 4"]
    );
    let raised = (
        "[[skill]]\nid = \"skill/pistols\"",
        "[[skill]]\nid = \"skill/spellcasting\"\nrating = 5\npoints = 1\n\n[[skill]]\nid = \"skill/pistols\"",
    );
    let report = character(aspected, "magic = 5\n", &[raised]).creation_report(&rules);
    assert!(
        report.errors.texts().contains(
            &"skill `skill/spellcasting`: points can't raise the bought group `skill-group/sorcery`".to_owned()
        ),
        "{report:#?}"
    );
}

#[test]
fn free_skill_allowed_filters() {
    let rules = rules();
    let allowed = |magic: &str, attributes: &str, extra: &str, ids: &[&str]| {
        let text =
            magical(PRIORITY, magic, attributes).replacen("magic = \"E\"", "magic = \"B\"", 1)
                + extra;
        let c = Character::from_toml(&text).unwrap();
        ids.iter()
            .map(|&id| c.free_skill_allowed(&rules, &id.into()))
            .collect::<Vec<_>>()
    };
    let ids = [
        "skill/pistols",
        "skill/spellcasting",
        "skill/summoning",
        "nonexistent",
    ];
    // Any active skill, but adepts can't take Spellcasting.
    assert_eq!(
        allowed("type = \"magic-type/adept\"", "magic = 6\n", "", &ids),
        [true, false, false, false]
    );
    // Full: one of one chosen.
    let adept = "type = \"magic-type/adept\"\nfree-skills = [\"skill/pistols\"]";
    assert_eq!(
        allowed(adept, "magic = 6\n", "", &ids),
        [false, false, false, false]
    );
    // Magical only, and not chosen twice.
    let magician = "type = \"magic-type/magician\"\nfree-skills = [\"skill/spellcasting\"]";
    let spellcasting = "\n[[skill]]\nid = \"skill/spellcasting\"\nrating = 4\n\n";
    assert_eq!(
        allowed(magician, "magic = 4\n", spellcasting, &ids),
        [false, false, true, false]
    );
    // Aspected magicians get a group, not skills.
    let aspected = "type = \"magic-type/aspected-magician\"\naspect = \"skill-group/sorcery\"";
    assert_eq!(
        allowed(aspected, "magic = 5\n", "", &ids),
        [false, false, false, false]
    );
}

#[test]
fn creation_technomancer_point_buy() {
    let rules = rules();
    let techno = |resonance: &str| {
        let text = magical(
            BRICK,
            "type = \"magic-type/technomancer\"",
            &format!("resonance = {resonance}\n"),
        );
        let mut c = Character::from_toml(&text).unwrap();
        c.rules.books.push(RUN_FASTER.into());
        c
    };
    let character = techno("3");
    assert_eq!(character.check(&rules).texts(), Vec::<String>::new());
    let karma = character.karma(&rules);
    // Resonance 1 -> 3: 5 x (2 + 3).
    assert_eq!((karma.magic_type, karma.attributes), (15, 75 + 25));
    assert_eq!(
        both(character.creation_report(&rules)),
        [
            vec![],
            vec![
                "free knowledge points: 4 unspent".to_owned(),
                "Karma: 475 unspent, lost after creation".to_owned(),
            ],
        ]
    );
    assert_eq!(
        techno("7").creation_report(&rules).errors.texts(),
        ["Resonance: above maximum 6"]
    );
    assert_eq!(
        techno("0").creation_report(&rules).errors.texts(),
        ["Resonance: below starting rating 1"]
    );
}

#[test]
fn creation_sum_to_ten() {
    let rules = rules();
    let report = |from: &str, to: &str| {
        let text = PRIORITY
            .replacen("method = \"priority\"", "method = \"sum-to-ten\"", 1)
            .replacen(
                "[attributes]",
                "[rules]\nbooks = [\"book/rf\"]\n\n[attributes]",
                1,
            )
            .replacen(from, to, 1);
        Character::from_toml(&text).unwrap().creation_report(&rules)
    };
    // C A E B D = 2 + 4 + 0 + 3 + 1.
    assert_eq!(report("", ""), CreationReport::default());
    assert_eq!(
        report("resources = \"D\"", "resources = \"C\"")
            .errors
            .texts(),
        ["Sum to Ten: 11 points spent, 10 available"]
    );
    // Letters repeat freely: C A E B E = 9.
    let repeated = report("resources = \"D\"", "resources = \"E\"");
    assert_eq!(
        both(repeated),
        [
            vec!["gear: 10,000 nuyen spent, 6,000 available".to_owned()],
            vec!["Sum to Ten: 1 points unspent".to_owned()],
        ]
    );
}

#[test]
fn creation_priority_pools() {
    let rules = rules();
    let report = |edits: &[(&str, &str)]| priority_report(&rules, edits);
    let errors = |edits: &[(&str, &str)]| report(edits).errors.texts();
    let unarmed = "id = \"skill/unarmed-combat\"\nrating = 5\npoints = 5";
    let unarmed_4 = "id = \"skill/unarmed-combat\"\nrating = 4\npoints = 4";
    let gangs = "rating = 4\npoints = 4";

    // Elf at metatype C: 3 special attribute points.
    assert_eq!(
        both(report(&[
            ("charisma = 4\nedge = 4", "charisma = 4\nedge = 2"),
            ("edge = 3\n", "edge = 1\n"),
        ])),
        [
            vec![],
            vec!["special attribute points: 2 unspent".to_owned()],
        ]
    );
    assert_eq!(
        errors(&[
            ("charisma = 4\nedge = 4", "charisma = 4\nedge = 5"),
            ("edge = 3\n", "edge = 4\n"),
        ]),
        ["special attribute points: 4 spent, 3 available"]
    );
    assert_eq!(
        errors(&[
            ("charisma = 4\nedge = 4", "charisma = 3\nedge = 4"),
            ("charisma = 1\n", ""),
        ]),
        ["attribute points: 23 spent, 24 available"]
    );
    assert_eq!(
        errors(&[(unarmed, unarmed_4)]),
        ["skill points: 35 spent, 36 available"]
    );
    assert_eq!(
        errors(&[("\"skill-group/stealth\" = 3", "\"skill-group/stealth\" = 2")]),
        ["skill group points: 4 spent, 5 available"]
    );

    // Free knowledge points (INT 5 + LOG 3) x 2 = 16; more come from skill points.
    assert_eq!(
        report(&[(gangs, "rating = 5\npoints = 5"), (unarmed, unarmed_4)]),
        CreationReport::default()
    );
    assert_eq!(
        errors(&[(gangs, "rating = 5\npoints = 5")]),
        ["skill points: 37 spent, 36 available"]
    );
    assert_eq!(
        report(&[(
            "rating = 6\npoints = 6\n\n[[contact]]",
            "rating = 5\npoints = 5\n\n[[contact]]"
        )])
        .warnings
        .texts(),
        ["free knowledge points: 1 unspent"]
    );

    // Core p.88-89: a bought group is not broken with points.
    let gymnastics = |pick: &str| {
        errors(&[
            (unarmed, unarmed_4),
            (
                "[[knowledge]]",
                &format!("[[skill]]\nid = \"skill/gymnastics\"\n{pick}\n\n[[knowledge]]"),
            ),
        ])
    };
    let broken =
        ["skill `skill/gymnastics`: points can't raise the bought group `skill-group/athletics`"];
    assert_eq!(gymnastics("rating = 3\npoints = 1"), broken);
    assert_eq!(
        gymnastics("rating = 2\ncustom-specializations = [\"Parkour\"]\nspecialization-points = 1"),
        broken
    );
}

#[test]
fn creation_priority_karma() {
    let rules = rules();
    let report = |edits: &[(&str, &str)]| priority_report(&rules, edits);
    let street = "level = \"street\"\n";
    let exceptional = "id = \"quality/exceptional-attribute\"\nattribute = \"agility\"";
    let contact = "[[quality]]\nid = \"quality/allergy\"";
    let second_contact = "[[contact]]\nname = \"Fence\"\nconnection = 4\nloyalty = 3\n\n[[quality]]\nid = \"quality/allergy\"";

    // Street 13 Karma, spent 7 + 14 - 10 = 11 (contacts 6 within CHA 4 x 3): 2 carry over.
    assert_eq!(report(&[]), CreationReport::default());
    // Standard 25: 14 left.
    assert_eq!(
        report(&[(street, "")]).warnings.texts(),
        [
            "Karma: 14 unspent, only 7 carry over",
            "gear: 40,000 nuyen unspent, only 5,000 carry over"
        ]
    );
    // First Aid 5 -> 6 for 12 Karma.
    assert_eq!(
        report(&[(
            "id = \"skill/first-aid\"\nrating = 5",
            "id = \"skill/first-aid\"\nrating = 6"
        )])
        .errors
        .texts(),
        ["Karma: 23 spent, 13 available"]
    );
    // Contacts 13: 1 Karma beyond CHA 4 x 3 at street, none beyond x 6 at prime.
    assert_eq!(
        report(&[(contact, second_contact)]),
        CreationReport::default()
    );
    assert_eq!(
        report(&[(contact, second_contact), (street, "level = \"prime\"\n")])
            .warnings
            .texts(),
        [
            "Karma: 24 unspent, only 7 carry over",
            "gear: 140,000 nuyen unspent, only 5,000 carry over"
        ]
    );

    // Street pool: 13 + 25 negative - positive <= 26.
    let allergy = ("severity = \"mild\"", "severity = \"extreme\"");
    assert_eq!(
        report(&[allergy, (exceptional, "id = \"quality/first-impression\"")])
            .errors
            .texts(),
        ["Karma pool: 27, at most 26 (starting + negative - positive qualities)"]
    );
    assert_eq!(
        report(&[
            allergy,
            (
                exceptional,
                "id = \"quality/human-looking\"\n\n[[quality]]\nid = \"quality/double-jointed\""
            ),
        ])
        .errors
        .texts(),
        Vec::<String>::new()
    );
}

#[test]
fn pools_totals() {
    let rules = rules();
    let pools = |text: &str| -> Vec<_> {
        Character::from_toml(text)
            .unwrap()
            .pools(&rules)
            .into_iter()
            .map(|p| (p.name, p.used, p.available))
            .collect()
    };
    assert_eq!(pools(BRICK), [("free knowledge points", 0, 4)]);
    // Elf at C, attributes A, skills B (Core p.65); (INT 5 + LOG 3) x 2 free.
    assert_eq!(
        pools(PRIORITY),
        [
            ("special attribute points", 3, 3),
            ("attribute points", 24, 24),
            ("skill points", 36, 36),
            ("skill group points", 5, 5),
            ("free knowledge points", 16, 16),
        ]
    );
}

#[test]
fn tradition_by_magic_type() {
    let rules = rules();
    let report = |magic: &str| {
        let text = magical(PRIORITY, magic, "magic = 1\n");
        let report = Character::from_toml(&text).unwrap().creation_report(&rules);
        let lines = report
            .errors
            .texts()
            .into_iter()
            .chain(report.warnings.texts());
        lines
            .filter(|l| l.contains("tradition"))
            .collect::<Vec<_>>()
    };
    for (kind, aspect) in [
        ("magic-type/magician", ""),
        ("magic-type/mystic-adept", ""),
        (
            "magic-type/aspected-magician",
            "aspect = \"skill-group/sorcery\"\n",
        ),
    ] {
        let magic = format!("type = \"{kind}\"\n{aspect}");
        assert_eq!(report(&magic), [format!("`{kind}`: needs a tradition")]);
        assert!(report(&format!("{magic}tradition = \"tradition/shamanic\"")).is_empty());
    }
    assert!(report("type = \"magic-type/adept\"").is_empty());
    assert!(report("type = \"magic-type/adept\"\ntradition = \"tradition/hermetic\"").is_empty());
    assert_eq!(
        report("type = \"magic-type/technomancer\"\ntradition = \"tradition/hermetic\""),
        ["tradition `tradition/hermetic`: not used by `magic-type/technomancer`"]
    );
}

/// The real rules plus mastery quality `m` with these fields.
fn rules_with_mastery(fields: &str) -> Rules {
    let mut rules = rules();
    let text = format!("id = \"m\"\nkind = \"positive\"\n{fields}");
    rules.qualities.push(toml::from_str(&text).unwrap());
    rules
}

#[test]
fn mastery_requirements() {
    let met = |requires: &str, rating: u8, character: &str| {
        let fields = format!(
            "ratings = [5, 10, 15]\nrequires = {requires}\nmastery = {{ traditions = [\"tradition/sioux\"] }}"
        );
        let text = format!(
            "name = \"A\"\nmetatype = \"metatype/human\"\ncreation.method = \"point-buy\"\n{character}"
        );
        let rules = rules_with_mastery(&fields);
        let c = Character::from_toml(&text).unwrap();
        let pick = QualityPick {
            rating: Some(rating),
            ..Default::default()
        };
        c.meets_quality(&rules, rules.qualities.last().unwrap(), &pick)
    };
    let arcana = |rating: u8, rest: &str| {
        format!("{rest}\n[[skill]]\nid = \"skill/arcana\"\nrating = {rating}\n")
    };
    let special = "specializations = [\"spell-design\"]";
    let sioux = "magic = { type = \"magic-type/magician\", tradition = \"tradition/sioux\" }";
    let hermetic = "magic = { type = \"magic-type/magician\", tradition = \"tradition/hermetic\" }";

    // One minimum per level, the last for the levels after it.
    let rated = "{ skill-rating = { id = \"skill/arcana\", min = [4, 6] } }";
    assert!(met(rated, 1, &arcana(4, "")));
    assert!(!met(rated, 1, &arcana(3, "")));
    assert!(!met(rated, 2, &arcana(5, "")));
    assert!(met(rated, 3, &arcana(6, "")));
    // The tradition lowers it by 2, at every level.
    assert!(met(rated, 1, &arcana(2, sioux)));
    assert!(met(rated, 2, &arcana(4, sioux)));
    assert!(!met(rated, 2, &arcana(3, sioux)));
    assert!(!met(rated, 1, &arcana(3, hermetic)));
    // 2 ranks more stand in for the specialization.
    let needs = format!("{{ skill-rating = {{ id = \"skill/arcana\", min = [4], {special} }} }}");
    assert!(!met(&needs, 1, &arcana(5, "")));
    assert!(met(&needs, 1, &arcana(6, "")));
    assert!(met(&needs, 1, &format!("{}{special}", arcana(4, ""))));
    let other = "specializations = [\"focus-design\"]";
    assert!(!met(&needs, 1, &format!("{}{other}", arcana(4, ""))));

    let knows = |name: &str, rating: u8| {
        format!("[[knowledge]]\nname = {name}\nkind = \"academic\"\nrating = {rating}\n")
    };
    let zoology = "{ knowledge-rating = { id = \"knowledge-skill/zoology\", min = [2] } }";
    assert!(met(zoology, 1, &knows("\"knowledge-skill/zoology\"", 2)));
    // Own text is never looked up.
    assert!(!met(zoology, 1, &knows("{ custom = \"Zoology\" }", 2)));
    assert!(!met(zoology, 1, &knows("\"knowledge-skill/zoology\"", 1)));
    assert!(!met(zoology, 1, &knows("{ custom = \"Botany\" }", 6)));
    assert!(met(zoology, 1, sioux));
    let academic = "{ academic-skills = { count = 2, min = 4 } }";
    assert!(!met(academic, 1, &knows("{ custom = \"Botany\" }", 6)));
    let two = format!(
        "{}{}",
        knows("{ custom = \"Botany\" }", 6),
        knows("\"knowledge-skill/zoology\"", 4)
    );
    assert!(met(academic, 1, &two));

    let spells = "magic = { type = \"magic-type/magician\", spell = [{ id = \"spell/fireball\" }, { id = \"spell/heal\" }, { id = \"spell/punch\" }] }";
    let combat = |n: u8| format!("{{ spells-of = {{ category = \"combat\", count = {n} }} }}");
    assert!(met(&combat(2), 1, spells));
    assert!(!met(&combat(3), 1, spells));
    let among = |n: u8| {
        format!(
            "{{ spells-among = {{ ids = [\"spell/heal\", \"spell/fireball\"], count = {n} }} }}"
        )
    };
    assert!(met(&among(2), 1, spells));
    assert!(!met(&among(3), 1, spells));

    assert!(met("{ rating-max = 1 }", 1, ""));
    assert!(!met("{ rating-max = 1 }", 2, ""));
    assert!(!met("\"unavailable\"", 1, ""));

    let bad_rep = "[[quality]]\nid = \"quality/bad-rep\"\n";
    assert!(met("{ notoriety-max = 1 }", 1, ""));
    assert!(met("{ notoriety-max = 3 }", 1, bad_rep));
    assert!(!met("{ notoriety-max = 2 }", 1, bad_rep));
    // Picked or from the tradition.
    let pacifist = "{ quality = \"quality/pacifist\" }";
    let vigilia = "magic = { type = \"magic-type/adept\", tradition = \"tradition/christian-theurgy-vigilia\" }";
    assert!(met(pacifist, 1, vigilia));
    assert!(met(
        pacifist,
        1,
        "[[quality]]\nid = \"quality/pacifist\"\nrating = 1\n"
    ));
    assert!(!met(pacifist, 1, sioux));
}

#[test]
fn spells_swapped_for_mastery_karma() {
    let rules = rules_with_mastery("karma = 12\nmastery = {}");
    // Magician at B: 7 free spells, at most 8.
    let character = |swapped: u8, quality: &str| {
        let magic = format!(
            "type = \"magic-type/magician\"\nswapped-spells = {swapped}\nspell = [{{ id = \"spell/heal\" }}, {{ id = \"spell/punch\" }}]"
        );
        let text =
            magical(PRIORITY, &magic, "magic = 4\n").replacen("magic = \"E\"", "magic = \"B\"", 1);
        let c = Character::from_toml(&format!("{text}{quality}")).unwrap();
        assert_eq!(Character::from_toml(&c.to_toml().unwrap()).unwrap(), c);
        c
    };
    let swap = |c: &Character| {
        let report = c.creation_report(&rules);
        let mut lines = report
            .errors
            .texts()
            .into_iter()
            .chain(report.warnings.texts());
        (
            c.karma(&rules).swapped_spells,
            lines.find(|l| l.contains("swapped")),
        )
    };
    let mastery = "\n[[quality]]\nid = \"m\"\n";
    let base = character(0, mastery);
    let two = character(2, mastery);
    assert_eq!(two.formula_limits(&rules), (5, 8));
    assert_eq!(swap(&two), (10, None));
    let spent = |c: &Character| c.karma_budget(&rules).0;
    assert_eq!(spent(&base) - spent(&two), 10);
    // The full price still counts toward the quality cap.
    assert_eq!(two.karma(&rules).positive_qualities, 14 + 12);
    // Karma past the mastery qualities is lost, all of it without one.
    let lost = |n: u8| Some(format!("swapped spells: {n} Karma lost"));
    assert_eq!(swap(&character(3, mastery)), (12, lost(3)));
    assert_eq!(swap(&character(1, "")), (0, lost(5)));
    // Six swapped leave one free: the second spell costs Karma.
    assert_eq!(character(6, mastery).karma(&rules).spells, 5);
    let over = Some("swapped spells: 8, at most 7".to_owned());
    assert_eq!(swap(&character(8, mastery)).1, over);
}

#[test]
fn mastery_qualities() {
    let rules = rules();
    let character = |rest: &str| {
        let text = format!(
            "name = \"A\"\nmetatype = \"metatype/human\"\ncreation.method = \"point-buy\"\n{rest}"
        );
        Character::from_toml(&text).unwrap()
    };
    let unmet = |rest: &str| -> Vec<String> {
        let errors = character(rest).creation_report(&rules).errors.texts();
        let unmet = |e: &String| e.contains("requirements not met");
        errors.into_iter().filter(unmet).collect()
    };
    let quality = |id: &str, rating: u8| format!("[[quality]]\nid = \"{id}\"\nrating = {rating}\n");
    let skill = |id: &str, rating: u8| format!("[[skill]]\nid = \"{id}\"\nrating = {rating}\n");
    let missing = |id: &str| [format!("quality `{id}`: requirements not met")];
    let adept = |power: &str| {
        format!("magic = {{ type = \"magic-type/adept\", power = [{{ id = \"{power}\" }}] }}\n")
    };

    // Half price for aspected magicians; Binding is given up.
    let breaker = "[[quality]]\nid = \"quality/chain-breaker\"\n";
    let magician = character(&format!(
        "magic = {{ type = \"magic-type/magician\" }}\n{breaker}"
    ));
    assert_eq!(magician.karma(&rules).positive_qualities, 10);
    assert!(!magician.skill_id_available(&rules, &SkillId::new("skill/binding")));
    let aspected =
        "magic = { type = \"magic-type/aspected-magician\", aspect = \"skill-group/conjuring\" }\n";
    let aspected = character(&format!("{aspected}{breaker}"));
    assert_eq!(aspected.karma(&rules).positive_qualities, 5);
    let sorcerer =
        "magic = { type = \"magic-type/aspected-magician\", aspect = \"skill-group/sorcery\" }\n";
    assert_eq!(
        unmet(&format!("{sorcerer}{breaker}")),
        missing("quality/chain-breaker")
    );

    // Adepts take one level of Death Dealer.
    let strike = adept("adept-power/critical-strike");
    assert!(unmet(&format!("{strike}{}", quality("quality/death-dealer", 1))).is_empty());
    let two = format!("{strike}{}", quality("quality/death-dealer", 2));
    assert_eq!(unmet(&two), missing("quality/death-dealer"));

    // Killing Hands alone does for one level of Spirit Hunter.
    let hands = adept("adept-power/killing-hands");
    assert!(unmet(&format!("{hands}{}", quality("quality/spirit-hunter", 1))).is_empty());
    let hunter = |rating| {
        let combat = skill("skill/astral-combat", rating);
        unmet(&format!(
            "{hands}{}{combat}",
            quality("quality/spirit-hunter", 2)
        ))
    };
    assert_eq!(hunter(5), missing("quality/spirit-hunter"));
    assert!(hunter(6).is_empty());

    // A third level of Special Modifications takes Prototype Materials.
    let modified = |rating| quality("quality/special-modifications", rating);
    assert!(unmet(&modified(2)).is_empty());
    assert_eq!(
        unmet(&modified(3)),
        missing("quality/special-modifications")
    );
    let prototype = "[[quality]]\nid = \"quality/prototype-materials\"\n";
    assert!(unmet(&format!("{}{prototype}", modified(3))).is_empty());
    for kind in ["magic-type/adept", "magic-type/technomancer"] {
        let magic = format!("magic = {{ type = \"{kind}\" }}\n");
        assert_eq!(
            unmet(&format!("{magic}{}", modified(1))),
            missing("quality/special-modifications")
        );
    }

    // A Way's own mentor counts.
    let follower = "[[quality]]\nid = \"quality/chosen-follower\"\n";
    let adept = "magic = { type = \"magic-type/adept\" }\n";
    assert_eq!(
        unmet(&format!("{adept}{follower}")),
        missing("quality/chosen-follower")
    );
    let way = "[[quality]]\nid = \"quality/beasts-way\"\nmentor = \"mentor/cat\"\n";
    assert!(unmet(&format!("{adept}{follower}{way}")).is_empty());

    // Five spells of one element, not of several.
    let master = |spells: &[&str]| {
        let spells: Vec<_> = spells
            .iter()
            .map(|s| format!("{{ id = \"{s}\" }}"))
            .collect();
        let magic = format!(
            "magic = {{ type = \"magic-type/magician\", spell = [{}] }}",
            spells.join(", ")
        );
        unmet(&format!(
            "{magic}\n[[quality]]\nid = \"quality/elemental-master\"\n"
        ))
    };
    let fire = [
        "spell/fireball",
        "spell/flamethrower",
        "spell/ignite",
        "spell/napalm",
        "spell/firewater",
    ];
    assert!(master(&fire).is_empty());
    let mixed = [
        "spell/fireball",
        "spell/flamethrower",
        "spell/ignite",
        "spell/napalm",
        "spell/ice-sheet",
    ];
    assert_eq!(master(&mixed), missing("quality/elemental-master"));

    // VK p.50: only with Alchemical Armorer.
    let spell =
        "magic = { type = \"magic-type/magician\", spell = [{ id = \"spell/alter-ballistics\" }] }";
    assert_eq!(
        unmet(spell),
        ["spell `spell/alter-ballistics`: requirements not met"]
    );
}

#[test]
fn dedicated_spellslinger_discount() {
    let rules = rules();
    // Point buy has no free formulae.
    let karma = |rituals: &str| {
        let text = format!(
            r#"name = "A"
            metatype = "metatype/human"
            creation.method = "point-buy"
            magic = {{ type = "magic-type/magician", spell = [{{ id = "spell/heal" }}, {{ id = "spell/punch" }}], ritual = [{rituals}] }}
            [[quality]]
            id = "quality/dedicated-spellslinger""#
        );
        Character::from_toml(&text).unwrap().karma(&rules).spells
    };
    assert_eq!(karma(""), 8);
    assert_eq!(karma("{ id = \"ritual/ward\" }"), 13);
}

/// Brick with `magic`, `attributes` below Edge and `qualities` from Howling Shadows.
fn drake(magic: &str, attributes: &str, qualities: &str) -> Character {
    let text = if magic.is_empty() {
        BRICK.replace("edge = 2\n", &format!("edge = 2\n{attributes}"))
    } else {
        magical(BRICK, magic, attributes)
    };
    Character::from_toml(&format!(
        "{text}\n{qualities}\n[rules]\nbooks = [\"book/hs\", \"book/rf\"]\n"
    ))
    .unwrap()
}

const WESTERN: &str = "[[quality]]\nid = \"quality/drake\"\ndrake-type = \"drake-type/western\"\n";

#[test]
fn drake_karma_and_magic() {
    let rules = rules();
    // 75 Karma do not count against the cap of 25: Brick has 14 besides.
    let mundane = drake("", "magic = 1\n", WESTERN);
    assert_eq!(mundane.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(
        mundane.creation_report(&rules).errors.texts(),
        Vec::<String>::new()
    );
    let brick = Character::from_toml(BRICK).unwrap();
    let spent = |c: &Character| c.karma_budget(&rules).0;
    assert_eq!(spent(&mundane) - spent(&brick), 75);
    let lucky = "[[quality]]\nid = \"quality/lucky\"\n";
    assert_eq!(
        drake("", "magic = 1\n", &format!("{WESTERN}{lucky}"))
            .creation_report(&rules)
            .errors
            .texts(),
        ["positive qualities: 26 Karma, at most 25"]
    );

    let owing = drake("", "magic = 1\n", &format!("{WESTERN}owed = 50\n"));
    assert_eq!(owing.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(spent(&owing) - spent(&brick), 25);
    let warnings = owing.creation_report(&rules).warnings.texts();
    assert!(
        warnings.contains(&"drake: 50 Karma owed, no dracoform before it is paid".to_owned()),
        "{warnings:?}"
    );

    // Magic starts at 1, further ranks cost as usual; a magician keeps their own.
    assert_eq!(mundane.magic_start(&rules), Some((Attribute::Magic, 1)));
    assert_eq!(brick.magic_start(&rules), None);
    let strong = drake("", "magic = 3\n", WESTERN);
    assert_eq!(strong.attribute_karma(&rules, Attribute::Magic), 25);
    let mage = drake(
        "type = \"magic-type/magician\"\ntradition = \"tradition/hermetic\"",
        "magic = 4\n",
        WESTERN,
    );
    assert_eq!(mage.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(
        mage.creation_report(&rules).errors.texts(),
        Vec::<String>::new()
    );

    // Converting pays the ranks with special attribute points.
    let mut converted = drake("", "magic = 3\n", WESTERN);
    converted.convert_from_point_buy(&rules, true);
    assert_eq!(converted.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(converted.attribute_points.get(&Attribute::Magic), Some(&2));
}

#[test]
fn drake_picks() {
    let rules = rules();
    let check =
        |attributes: &str, qualities: &str| drake("", attributes, qualities).check(&rules).texts();
    let bare = "[[quality]]\nid = \"quality/drake\"\n";
    let magic = "magic = 1\n";
    assert_eq!(check("", WESTERN), ["Magic: missing"]);
    assert_eq!(check(magic, ""), ["Magic: needs a magic type"]);
    assert_eq!(
        check(magic, bare),
        ["quality `quality/drake`: needs a drake type"]
    );
    assert_eq!(
        check(magic, &format!("{bare}drake-type = \"nope\"\nowed = 76\n")),
        [
            "quality `quality/drake`: unknown drake type `nope`",
            "quality `quality/drake`: owes 76 Karma, at most 75"
        ]
    );
    let lucky = "[[quality]]\nid = \"quality/lucky\"\ndrake-type = \"drake-type/sea\"\nowed = 1\n";
    assert_eq!(
        check("", lucky),
        [
            "quality `quality/lucky`: takes no drake type",
            "quality `quality/lucky`: owes 1 Karma, at most 0"
        ]
    );
}

#[test]
fn drake_exclusions() {
    let rules = rules();
    let unmet = |magic: &str, attributes: &str, qualities: &str| -> Vec<String> {
        let report = drake(magic, attributes, qualities).creation_report(&rules);
        let errors = report.errors.texts().into_iter();
        errors
            .filter(|e| e.contains("requirements not met"))
            .collect()
    };
    let missing = |id: &str| format!("quality `{id}`: requirements not met");
    let other = |id: &str| format!("[[quality]]\nid = \"{id}\"\n");
    let latent = other("quality/latent-dracomorphosis");
    let techno = "type = \"magic-type/technomancer\"";
    let resonance = "resonance = 1\n";
    let with_drake = |id: &str| unmet("", "magic = 1\n", &format!("{WESTERN}{}", other(id)));

    assert_eq!(
        unmet(techno, resonance, WESTERN),
        [missing("quality/drake")]
    );
    assert_eq!(
        with_drake("quality/latent-dracomorphosis"),
        [
            missing("quality/drake"),
            missing("quality/latent-dracomorphosis")
        ]
    );
    // Wanted comes with the drake; Magic alone is neither mundane nor Awakened.
    for id in [
        "quality/wanted",
        "quality/magic-resistance",
        "quality/prototype-materials",
        "quality/astral-chameleon",
    ] {
        assert_eq!(with_drake(id).len(), 1, "{id}");
    }

    // A latent drake is still mundane, or a technomancer with a warning.
    assert!(
        unmet(
            "",
            "",
            &format!("{latent}{}", other("quality/prototype-materials"))
        )
        .is_empty()
    );
    assert!(unmet(techno, resonance, &latent).is_empty());
    let warns = |magic: &str, attributes: &str| {
        let report = drake(magic, attributes, &latent).creation_report(&rules);
        report
            .warnings
            .texts()
            .iter()
            .any(|w| w.contains("Resonance"))
    };
    assert!(warns(techno, resonance));
    assert!(!warns("", ""));
}

#[test]
fn dracoform_values() {
    let rules = rules();
    let powers = "element = \"element/acid\"\ndrake-powers = { \"drake-power/heavy-scales\" = 1, \"drake-power/improved-natural-armor\" = 2, \"drake-power/resistance-to-toxins-and-pathogens\" = 1, \"drake-power/flight\" = 1 }\n";
    let human = drake("", "magic = 2\n", &format!("{WESTERN}{powers}"));
    assert_eq!(human.check(&rules).texts(), Vec::<String>::new());
    let form = human.dracoform(&rules).unwrap();
    let rating = |c: &Character, a| c.attribute(&rules, a);
    for (a, by) in [
        (Attribute::Body, 2),
        (Attribute::Strength, 2),
        (Attribute::Charisma, 1),
        (Attribute::Agility, 0),
    ] {
        assert_eq!(rating(&form, a), rating(&human, a) + by, "{a:?}");
    }
    let (before, after) = (human.derived(&rules), form.derived(&rules));
    assert_eq!(before.hardened_armor, 0);
    // 2 + 2 Heavy Scales + 2 x 1; mystic without the scales.
    assert_eq!((after.hardened_armor, after.hardened_mystic_armor), (6, 4));
    assert_eq!(after.armor, before.armor + 6);
    let resist = |c: &Character, t| {
        let pool = c.test_pool(&rules, t);
        pool.base() + pool.modifier()
    };
    let gain = |t| resist(&form, t) - resist(&human, t);
    assert_eq!(gain(Test::DamageResistance), 8);
    assert_eq!(gain(Test::ToxinResistance), 3);
    let str = rating(&form, Attribute::Strength);
    let attack = |power, damage, ap| Attack {
        power,
        damage,
        ap,
        reach: 0,
    };
    assert_eq!(
        form.drake_attacks(&rules),
        [
            attack("drake-power/elemental-attack", 4, -2),
            attack("drake-power/horns", str + 2, -1)
        ]
    );
    assert!(human.skill_id_available(&rules, &SkillId::new("skill/flight")));
    assert_eq!(form.shift_turns(&rules), Some(4));
    let master = powers.replace("drake-power/flight", "drake-power/dracoform-mastery");
    let master = drake("", "magic = 2\n", &format!("{WESTERN}{master}"));
    assert_eq!(master.shift_turns(&rules), None);
    assert_eq!(
        human.creation_report(&rules).errors.texts(),
        ["drake powers: only bought in play"]
    );

    // The bonus comes on top of the +4 an adept's powers may add.
    let adept = "type = \"magic-type/adept\"\npower = [{ id = \"adept-power/improved-physical-attribute\", attribute = \"body\", level = 6 }]";
    let adept = drake(adept, "magic = 6\n", WESTERN);
    let body = |c: &Character| rating(c, Attribute::Body);
    assert_eq!(body(&adept), adept.natural(&rules, Attribute::Body) + 4);
    assert_eq!(
        body(&adept.dracoform(&rules).unwrap()),
        adept.natural(&rules, Attribute::Body) + 6
    );

    let sea = drake(
        "",
        "magic = 1\n",
        &WESTERN.replace("drake-type/western", "drake-type/sea"),
    );
    let wet = sea.dracoform(&rules).unwrap();
    let swim = |c: &Character| skill_dice(c, &rules, "skill/swimming").modifier();
    assert_eq!(swim(&wet) - swim(&sea), 4);

    let owing = drake("", "magic = 1\n", &format!("{WESTERN}owed = 1\n"));
    assert!(owing.dracoform(&rules).is_none());
    assert!(
        Character::from_toml(BRICK)
            .unwrap()
            .dracoform(&rules)
            .is_none()
    );
}

#[test]
fn drake_element_and_powers() {
    let rules = rules();
    let with = |fields: &str| drake("", "magic = 1\n", &format!("{WESTERN}{fields}\n"));
    // Another element costs 15 Karma, exempt from the cap like the quality.
    let karma = |fields: &str| with(fields).karma(&rules).drake;
    assert_eq!(karma("element = \"element/cold\"") - karma(""), 15);
    assert_eq!(karma("element = \"element/fire\""), karma(""));
    let cold = with("element = \"element/cold\"").creation_report(&rules);
    assert_eq!(cold.errors.texts(), Vec::<String>::new());

    for (fields, problem) in [
        ("element = \"nope\"", "unknown element `nope`"),
        ("drake-powers = { nope = 1 }", "unknown drake power `nope`"),
        (
            "drake-powers = { \"drake-power/venom\" = 2 }",
            "drake power `drake-power/venom` 2 times, from 1 to 1",
        ),
        (
            "drake-powers = { \"drake-power/improved-natural-armor\" = 2 }",
            "drake power `drake-power/improved-natural-armor` 2 times, from 1 to 1",
        ),
        (
            "drake-powers = { \"drake-power/horns\" = 1 }",
            "the drake type has `drake-power/horns` already",
        ),
        (
            "drake-powers = { \"drake-power/magical-flight\" = 1 }",
            "`drake-power/magical-flight` is not for this drake type",
        ),
        (
            "drake-powers = { \"drake-power/underwater-adaptation\" = 1 }",
            "`drake-power/underwater-adaptation` is not for this drake type",
        ),
    ] {
        assert_eq!(
            with(fields).check(&rules).texts(),
            [format!("quality `quality/drake`: {problem}")]
        );
    }
    let lucky = drake(
        "",
        "",
        "[[quality]]\nid = \"quality/lucky\"\nelement = \"element/cold\"\n",
    );
    assert_eq!(
        lucky.check(&rules).texts(),
        ["quality `quality/lucky`: takes no element or drake powers"]
    );
    assert!(!with("").skill_id_available(&rules, &SkillId::new("skill/flight")));
}

#[test]
fn a_metavariant_counts_as_its_metatype() {
    let rules = rules();
    let poser = "name = \"A\"\nmetatype = \"metatype/nartaki\"\ncreation.method = \"point-buy\"\nrules.books = [\"book/rf\"]\n[[quality]]\nid = \"quality/elf-poser\"";
    let mut c = Character::from_toml(poser).unwrap();
    let unmet = "quality `quality/elf-poser`: requirements not met".to_owned();
    assert!(!c.creation_report(&rules).errors.texts().contains(&unmet));
    c.metatype = "metatype/dryad".into();
    assert!(c.creation_report(&rules).errors.texts().contains(&unmet));
}

#[test]
fn masteries_require_their_choices() {
    let rules = rules();
    let character = |magic: &str, summoning: u8, quality: &str| {
        let text = format!(
            "name = \"A\"\nmetatype = \"metatype/human\"\ncreation.method = \"point-buy\"\n\
             rules.books = [\"book/sg\"]\n\
             magic = {{ type = \"magic-type/{magic}\", tradition = \"tradition/hermetic\" }}\n\
             [[skill]]\nid = \"skill/summoning\"\nrating = {summoning}\n\
             [[quality]]\nid = \"quality/{quality}\n"
        );
        Character::from_toml(&text).unwrap()
    };
    let problem = |c: &Character| c.choices_problem(&rules, &c.qualities[0], Some(0));
    let told = |magic: &str, summoning: u8, quality: &str| {
        let c = character(magic, summoning, quality);
        assert_eq!(c.qualities[0].unknown_choice(&rules), None, "{quality}");
        problem(&c).unwrap_or_default()
    };
    let mage = |quality: &str| told("magician", 1, quality);

    let bomb = "alchemical-bomb-maker\"\n";
    assert_eq!(mage(bomb), "Trigger missing");
    assert_eq!(mage(&format!("{bomb}choices = [\"time\"]")), "");
    let report = character("magician", 1, bomb).creation_report(&rules);
    let missing = "quality `quality/alchemical-bomb-maker`: Trigger missing";
    assert!(report.errors.texts().iter().any(|e| e == missing));

    // One per level, the same type again; close combat mages improve another thing each time.
    let illusionist = "illusionist\"\nrating = 2\n";
    let one = format!("{illusionist}choices = [\"mana\"]");
    assert_eq!(mage(&one), "Spell type: 1 of 2 chosen");
    assert_eq!(
        mage(&format!("{illusionist}choices = [\"mana\", \"mana\"]")),
        ""
    );
    let shaper = "close-combat-mage\"\nrating = 2\nchoices = [\"radius\", \"radius\"]";
    assert_eq!(mage(shaper), "Benefit: Radius can't be chosen");

    // Only types that the tradition doesn't have.
    let breaker = "chain-breaker\"\nchoices = [\"spirit/plant\", \"spirit/fire\"]";
    let fire = "Further spirit type: Spirits of Fire can't be chosen";
    assert_eq!(mage(breaker), fire);
    let breaker = breaker.replace("fire", "task");
    assert_eq!(mage(&breaker), "");
    let c = character("magician", 1, &breaker);
    assert_eq!(c.further_spirits(&rules), ["spirit/plant", "spirit/task"]);

    // Only from the allowed books, and no more is asked for than those have.
    let mut c = character("magician", 1, "chain-breaker\"");
    c.rules.books.clear();
    assert_eq!(
        c.choice_options(&rules, &c.qualities[0], Some(0), 0),
        ["spirit/beasts"]
    );
    c.qualities[0].choices = vec!["spirit/beasts".into()];
    assert_eq!(problem(&c), None);
    c.qualities[0].choices = vec!["spirit/plant".into()];
    let plant = "Further spirit type: Plant Spirits can't be chosen";
    assert_eq!(problem(&c).unwrap(), plant);

    // One for every two full ranks; more than that can't be summoned.
    let conjurer = "dedicated-conjurer\"\nchoices = [\"spirit/plant\", \"spirit/task\"]";
    let summoning = |rating| told("magician", rating, conjurer);
    assert_eq!(summoning(5), "");
    assert_eq!(summoning(6), "Further spirit type: 2 of 3 chosen");
    assert_eq!(summoning(3), "Further spirit type: 2 chosen, at most 1");
    let c = character("magician", 3, conjurer);
    assert_eq!(c.further_spirits(&rules), ["spirit/plant"]);

    // Never shedim and other restricted spirits, so new types in the data must not turn up here
    // unless every tradition may have them; whoever can summon all others has nothing to choose.
    let shedim = "chain-breaker\"\nchoices = [\"spirit/shedim\", \"spirit/corpse\"]";
    let barred = "Further spirit type: Shedim can't be chosen";
    assert_eq!(mage(shedim), barred);
    let c = character("magician", 12, "dedicated-conjurer\"");
    let new = ["beasts", "guardian", "guidance", "plant", "task"].map(|s| format!("spirit/{s}"));
    assert_eq!(c.choice_options(&rules, &c.qualities[0], Some(0), 0), new);
    assert_eq!(problem(&c).unwrap(), "Further spirit type: 0 of 5 chosen");
    let mut c = c;
    c.qualities[0].choices = new.into();
    assert_eq!(problem(&c), None);
    c.qualities[0].choices.clear();
    c.magic.as_mut().unwrap().tradition = Some("tradition/draconic".into());
    assert_eq!(problem(&c), None);

    // Only mystic adepts choose a side, and have to meet what it takes.
    let dealer = "death-dealer\"\nrating = 1\n";
    assert_eq!(mage(dealer), "");
    assert_eq!(told("mystic-adept", 1, dealer), "Applies as missing");
    let mut c = character("mystic-adept", 1, &format!("{dealer}choices = [\"adept\"]"));
    assert_eq!(problem(&c).unwrap(), "Applies as: Adept can't be chosen");
    c.magic.as_mut().unwrap().powers = vec![PowerPick {
        id: "adept-power/critical-strike".into(),
        ..Default::default()
    }];
    assert_eq!(problem(&c), None);
    c.qualities[0].rating = Some(2);
    assert_eq!(problem(&c).unwrap(), "Applies as: Adept can't be chosen");

    let unknown = character(
        "magician",
        1,
        "chain-breaker\"\nchoices = [\"spirit/none\"]",
    );
    let unknown = unknown.check(&rules).texts();
    let error = "quality `quality/chain-breaker`: unknown choice `spirit/none`";
    assert!(unknown.iter().any(|e| e == error));
}

#[test]
fn qualities_change_what_karma_is_worth_in_nuyen() {
    let rules = rules();
    let of = |base: &str, quality: &str| {
        let c = with(base, "", quality);
        let before = Character::from_toml(base).unwrap().nuyen(&rules);
        (c.gear_karma_max(&rules), c.nuyen(&rules) - before)
    };
    let debt = "quality/in-debt\"\nrating = 15\ndetail = \"";
    assert_eq!(of(PRIORITY, "quality/lucky"), (5, 0));
    assert_eq!(of(PRIORITY, "quality/born-rich"), (40, 0));
    // No less than what point-buy allows anyway.
    assert_eq!(of(BRICK, "quality/born-rich"), (225, 0));
    assert_eq!(of(PRIORITY, debt), (0, 75_000));
}

#[test]
fn friends_in_high_places_have_karma_of_their_own() {
    let rules = rules();
    let contact = |connection: u8, loyalty: u8| {
        format!("\n[[contact]]\nconnection = {connection}\nloyalty = {loyalty}\n")
    };
    let friends = "quality/friends-in-high-places";
    let of = |contacts: &str, quality: &str| {
        let c = with(PRIORITY, contacts, quality);
        let errors = c.creation_report(&rules).errors.texts();
        let errors: Vec<_> = errors
            .into_iter()
            .filter(|e| e.contains("contact"))
            .collect();
        (c.karma(&rules).contacts, errors)
    };
    let usual = of("", friends).0;
    // Charisma 4 pays for 16, whatever the others cost.
    let fits = contact(8, 1) + &contact(3, 2);
    assert_eq!(of(&fits, friends), (usual + 5, vec![]));
    let high = contact(8, 1);
    let (karma, errors) = of(&high, "quality/lucky");
    assert_eq!((karma, errors.len()), (usual + 9, 1));
    let (karma, errors) = of(&contact(12, 5), friends);
    assert_eq!(karma, usual);
    assert_eq!(
        errors,
        ["influential contact points: 17 spent, 16 available"]
    );
    // One below 8 stays within the usual 7 Karma.
    assert_eq!(of(&contact(7, 1), friends).1.len(), 1);
    assert!(of(&contact(8, 7), friends).1[0].ends_with("Loyalty 7, at most 6"));
}

#[test]
fn organizations_cost_like_qualities_and_ties_cost_more() {
    let rules = rules();
    let bare = &PRIORITY[..PRIORITY.find("[[contact]]").unwrap_or(PRIORITY.len())];
    let mut c: Character = toml::from_str(bare).unwrap();
    let positive = c.karma(&rules).positive_qualities;
    let listed = |id: &str, connection, loyalty| Contact {
        connection,
        loyalty,
        organization: Some(Picked::listed(format!("organization/{id}"))),
        ..Contact::default()
    };
    let errors = |c: &Character| {
        let report = c.creation_report(&rules);
        let all = report.errors.iter().chain(&report.warnings);
        let all = all.map(|p| p.text.clone());
        all.filter(|e| e.contains("contact")).collect::<Vec<_>>()
    };

    c.contacts = vec![listed("street-gang", 1, 1)];
    let karma = c.karma(&rules);
    assert_eq!(
        (karma.positive_qualities, karma.contacts),
        (positive + 5, 0)
    );
    assert!(errors(&c).is_empty(), "{:?}", errors(&c));
    for on in [true, false] {
        c.rules.allow_book("book/rf", on);
        let problem = "organization `organization/street-gang`: not in the allowed books";
        let report = c.check(&rules);
        assert_eq!(report.iter().any(|e| e.text == problem), !on);
    }
    c.contacts = vec![listed("street-gang", 2, 1)];
    assert!(errors(&c)[0].ends_with("Connection 2, at most 1"));
    c.contacts = vec![listed("humanis-policlub", 1, 1)];
    assert!(errors(&c)[0].ends_with("Connection 1, at least 2"));
    c.qualities.clear();
    c.contacts = vec![listed("lone-star-or-god", 3, 1)];
    assert!(errors(&c)[0].ends_with("requirements not met"));

    // The syndicate is free, its bonus open.
    c.contacts.clear();
    c.qualities = vec![QualityPick {
        id: "quality/made-man".into(),
        detail: Some(Picked::custom("Yakuza")),
        ..toml::from_str("id = \"quality/made-man\"").unwrap()
    }];
    assert_eq!(errors(&c), ["free contact Crime Syndicate: 0 instead of 1"]);
    c.contacts = vec![listed("crime-syndicate", 4, 3)];
    assert!(errors(&c).is_empty(), "{:?}", errors(&c));
    assert_eq!(c.karma(&rules).positive_qualities, 5);

    let tied = |family, blackmail| Contact {
        connection: 2,
        loyalty: 3,
        family,
        blackmail,
        ..Contact::default()
    };
    let costs = [(false, false), (true, false), (false, true), (true, true)];
    let costs = costs.map(|(family, blackmail)| tied(family, blackmail).karma(&rules));
    assert_eq!(costs, [5, 6, 7, 8]);
    c.contacts.push(tied(true, true));
    assert!(errors(&c)[0].ends_with("more than 7 Karma"));
}

#[test]
fn some_qualities_need_a_contact() {
    let rules = rules();
    let bare = &PRIORITY[..PRIORITY.find("[[contact]]").unwrap_or(PRIORITY.len())];
    let unmet = |quality: &str, connection: u8| {
        let mut c = with(bare, "", quality);
        c.contacts = vec![Contact {
            connection,
            loyalty: 1,
            ..Contact::default()
        }];
        let errors = c.creation_report(&rules).errors.texts();
        errors.contains(&format!("quality `{quality}`: requirements not met"))
    };
    assert!(unmet("quality/sensei", 2));
    assert!(!unmet("quality/sensei", 3));
    assert!(!unmet("quality/black-market-pipeline", 1));
}
