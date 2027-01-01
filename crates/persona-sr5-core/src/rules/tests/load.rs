use super::*;
use crate::language::Language;

#[test]
fn data_loads() {
    let rules = Rules::load(Path::new(DATA)).unwrap_or_else(|e| panic!("{e:#?}"));
    assert!(rules.missing_text("de").is_empty());

    let elf = find(&rules.metatypes, "metatype/elf");
    assert_eq!(
        (elf.attributes.charisma.min, elf.attributes.charisma.max),
        (3, 8)
    );
    assert!(
        matches!(&elf.effects[0], Effect::Grant { quality, .. } if **quality == *"quality/low-light-vision")
    );
    assert!(!elf.unmodelled);
    let troll = find(&rules.metatypes, "metatype/troll");
    assert_eq!(
        (troll.attributes.body.min, troll.attributes.body.max),
        (5, 10)
    );
    assert!(!troll.unmodelled);
    assert!(find(&rules.qualities, "quality/home-ground").unmodelled);

    let skill = find(&rules.skills, "skill/aeronautics-mechanic");
    assert_eq!(skill.attribute, Attribute::Logic);
    assert_eq!(skill.group.as_deref(), Some("skill-group/engineering"));

    let exceptional = find(&rules.qualities, "quality/exceptional-attribute");
    let Effect::Choose { attribute, then } = &exceptional.effects[0] else {
        panic!("expected choose");
    };
    assert!(!attribute.contains(&Attribute::Edge));
    assert!(matches!(
        then[0],
        Effect::Modify {
            stat: Stat::AttributeMax(AttributeRef::Chosen),
            by: Amount::Flat(1)
        }
    ));
    let lucky = find(&rules.qualities, "quality/lucky");
    assert!(matches!(
        lucky.effects[0],
        Effect::Modify {
            stat: Stat::AttributeMax(AttributeRef::Fixed(Attribute::Edge)),
            by: Amount::Flat(1)
        }
    ));
    assert!(matches!(&lucky.requires, Some(Requirement::Not(_))));

    let aero = &rules.texts["en"][&Category::Skills]["skill/aeronautics-mechanic"];
    assert_eq!(aero.specializations["lta"], "LTA (blimp)");

    let point_buy = &rules.point_buy;
    assert_eq!(point_buy.starting_karma, 800);
    assert_eq!(point_buy.gear_karma_max, 225);
    assert_eq!(
        [
            "metatype/human",
            "metatype/elf",
            "metatype/dwarf",
            "metatype/ork",
            "metatype/troll"
        ]
        .map(|id| point_buy.metatype_karma[id]),
        [0, 40, 50, 50, 90]
    );
    let technomancer = find(&rules.magic_types, "magic-type/technomancer");
    assert_eq!(technomancer.attribute, Attribute::Resonance);
    assert_eq!(point_buy.magic_type_karma["magic-type/mystic-adept"], 35);
    assert_eq!(point_buy.magic_type_rating, 1);
    let aspects = &find(&rules.magic_types, "magic-type/aspected-magician").aspects;
    assert_eq!(
        aspects,
        &[
            "skill-group/sorcery",
            "skill-group/conjuring",
            "skill-group/enchanting"
        ]
    );
    assert_eq!(rules.creation.magic_max, 6);
    let aspected = &rules.texts["de"][&Category::MagicTypes]["magic-type/aspected-magician"];
    assert_eq!(aspected.name, "Aspektzauberer");
    assert_eq!(rules.creation.active_skill_max, 6);
    assert_eq!(
        rules.creation.level[&Level::Prime].contact_karma_per_charisma,
        6
    );
    let c = &rules.priority[&Priority::C];
    assert_eq!((c.sum_to_ten_cost, c.skill_points), (2, 28));
    assert_eq!(c.special_attribute_points["metatype/elf"], 3);
    assert!(!c.special_attribute_points.contains_key("metatype/troll"));
    let technomancer = |letter| {
        let t = &rules.priority[&letter].magic["magic-type/technomancer"];
        let skills = t.free_skills.as_ref().unwrap();
        (t.rating, skills.count, skills.rating, t.complex_forms)
    };
    assert_eq!(technomancer(Priority::A), (6, 3, 5, 7));
    assert_eq!(technomancer(Priority::B), (4, 3, 4, 4));
    assert_eq!(technomancer(Priority::C), (3, 3, 2, 3));
    let adept = &rules.priority[&Priority::B].magic["magic-type/adept"];
    let free = adept.free_skills.as_ref().unwrap();
    assert_eq!((adept.rating, free.count, free.rating), (6, 1, 4));
    assert!(free.category.is_none() && free.groups.is_empty());
    let d = &rules.priority[&Priority::D].magic;
    assert_eq!(d["magic-type/adept"].rating, 2);
    assert!(d["magic-type/adept"].free_skills.is_none());
    assert!(!d.contains_key("magic-type/magician"));
    assert!(rules.priority[&Priority::E].magic.is_empty());
    assert_eq!(rules.creation.contact_karma_max, 7);

    let action = find(&rules.matrix_actions, "matrix-action/matrix-perception");
    let test = action.test.as_ref().unwrap();
    assert_eq!(
        (&*test.skill, test.attribute, test.limit),
        (
            "skill/computer",
            Attribute::Intuition,
            MatrixAttribute::DataProcessing
        )
    );
    assert!(
        find(&rules.matrix_actions, "matrix-action/grid-hop")
            .test
            .is_none()
    );
    let de = &rules.texts["de"][&Category::MatrixActions]["matrix-action/control-device"];
    assert_eq!(de.name, "Gerät steuern");

    let kill = find(
        &rules.resonance_actions,
        "resonance-action/kill-complex-form",
    );
    let test = kill.test.as_ref().unwrap();
    assert_eq!(
        (&*test.skill, test.limit),
        ("skill/software", Some(Limit::Mental))
    );

    let increase = find(&rules.spells, "spell/increase-attribute");
    assert_eq!(
        (increase.category, increase.version),
        (SpellCategory::Health, Some(SpellVersion::Attribute))
    );
    let fireball = find(&rules.spells, "spell/fireball");
    assert_eq!(fireball.version, None);
    assert_eq!(
        (fireball.kind, fireball.range, fireball.damage),
        (
            SpellType::Physical,
            SpellRange::LineOfSightArea,
            Some(SpellDamage::Physical)
        )
    );
    assert_eq!(
        (fireball.duration, fireball.drain),
        (SpellDuration::Instant, -1)
    );
    assert_eq!(fireball.keywords, ["indirect", "elemental"]);
    assert_eq!(
        rules.texts["de"][&Category::Rituals]["ritual/watcher"]
            .source
            .as_ref()
            .and_then(|s| s.page),
        Some(297)
    );
    assert!(
        find(
            &rules.complex_forms,
            "complex-form/infusion-of-matrix-attribute"
        )
        .per_matrix_attribute
    );
    let editor = find(&rules.complex_forms, "complex-form/editor");
    assert!(!editor.per_matrix_attribute);
    assert_eq!(
        (editor.target, editor.duration, editor.fading),
        (FormTarget::File, SpellDuration::Permanent, -1)
    );
    let de = &rules.texts["de"][&Category::ComplexForms]["complex-form/resonance-veil"];
    assert_eq!(
        (&*de.name, de.source.as_ref().unwrap().page),
        ("Resonanzillusion", Some(251))
    );
    assert_eq!(
        (
            point_buy.complex_form,
            rules.creation.complex_forms_per_resonance
        ),
        (4, 2)
    );

    let reflexes = find(&rules.adept_powers, "adept-power/improved-reflexes");
    assert_eq!(reflexes.levels, [1.5, 2.5, 3.5]);
    let ability = find(&rules.adept_powers, "adept-power/improved-ability");
    assert_eq!(
        (ability.per_level, ability.choice),
        (Some(0.5), Some(PowerChoice::Skill))
    );
    assert_eq!(
        find(&rules.adept_powers, "adept-power/astral-perception").cost,
        Some(1.0)
    );
    let de = &rules.texts["de"][&Category::AdeptPowers]["adept-power/improved-ability"];
    assert_eq!(de.source.as_ref().unwrap().page, Some(311));

    let shamanic = find(&rules.traditions, "tradition/shamanic");
    assert_eq!(shamanic.drain, [Attribute::Willpower, Attribute::Charisma]);
    assert_eq!(shamanic.spirits.as_ref().unwrap().combat, ["spirit/beasts"]);
    let green = find(&rules.traditions, "tradition/green")
        .spirits
        .as_ref()
        .unwrap();
    assert_eq!(green.detection, ["spirit/earth", "spirit/plant"]);
    assert!(
        find(&rules.traditions, "tradition/pariah")
            .spirits
            .is_none()
    );
    assert!(find(&rules.spirits, "spirit/corpse").possession);
    assert_eq!(
        rules.texts["de"][&Category::Spirits]["spirit/water"].name,
        "Wassergeist"
    );
}

#[test]
fn tradition_with_unknown_spirit() {
    let mut files = data();
    let file = "traditions.toml";
    let text = files[file].replace("combat = \"spirit/fire\"", "combat = \"nah\"");
    files.insert(file.to_owned(), text);
    assert_error(
        files,
        file,
        Some("tradition/hermetic"),
        "`nah` not found in spirits",
    );
}

#[test]
fn tradition_with_unknown_free_picks() {
    let file = "traditions.toml";
    for (fields, message) in [
        ("free-qualities = [\"nah\"]", "`nah` not found in qualities"),
        (
            "adept = [{ power = [\"nah\"] }]",
            "unknown adept power `nah`",
        ),
    ] {
        let mut files = data();
        let entry = format!(
            "\n[[tradition]]\nid = \"tradition/nah\"\ndrain = [\"willpower\", \"logic\"]\n{fields}\n"
        );
        append(&mut files, file, &entry);
        assert_error(files, file, Some("tradition/nah"), message);
    }
}

#[test]
fn only_suggestions_need_no_source() {
    let mut files = data();
    let rules = Rules::from_files(files.clone()).unwrap();
    assert!(rules.entry_allowed(Category::KnowledgeSkills, "knowledge-skill/law", |_| false));
    let file = "lang/en/traditions.toml";
    let text = files[file].lines();
    let text: Vec<_> = text.filter(|line| !line.starts_with("source")).collect();
    files.insert(file.to_owned(), text.join("\n"));
    assert_error(files, file, Some("tradition/hermetic"), "missing source");
}

#[test]
fn tradition_missing_a_category() {
    let mut files = data();
    let file = "traditions.toml";
    let text = files[file].replace("health = \"spirit/man\", ", "");
    files.insert(file.to_owned(), text);
    assert_error(files, file, None, "missing field `health`");
}

#[test]
fn mentor_problems() {
    let file = "mentor-spirits.toml";
    let cases = [
        (
            "test = { when = [\"nah\"] }",
            "`nah` not found in conditions",
        ),
        (
            "all = [{ dice = { pool = { skill = \"chosen\" }, by = 2 } }]",
            "`skill-choice` goes with a `chosen` skill in `all`",
        ),
        (
            "skill-choice = [{ skill = \"skill/con\" }]\nmagician = [{ dice = { pool = { skill = \"chosen\" }, by = 2 } }]",
            "only `all` can use the `chosen` skill",
        ),
        (
            "skill-choice = [{ knowledge = [\"street\"] }]\nall = [{ dice = { pool = { skill = \"chosen\" }, by = 2 } }]",
            "`skill-choice` takes skills, groups or categories",
        ),
        (
            "disadvantage = [{ grant = { quality = \"quality/allergy\", detail = \"pollutants\", parts = { severity = \"mild\" } } }]",
            "`grant` of `quality/allergy` must name one option for each karma part",
        ),
        (
            "disadvantage = [{ grant = { quality = \"quality/allergy\", detail = \"nah\" } }]",
            "`grant` of `quality/allergy` must name one of its `details`",
        ),
        (
            "disadvantage = [{ grant = { quality = \"quality/wanted\" } }]",
            "`grant` of `quality/wanted` must name one of its `details`",
        ),
        (
            "adept = [{ power = [\"nah\"] }]",
            "unknown adept power `nah`",
        ),
        (
            "adept = [{ power = [\"adept-power/killing-hands\"], level = 2 }]",
            "`adept-power/killing-hands` takes no free level",
        ),
        (
            "adept = [{ power = [\"adept-power/combat-sense\"], skills = [{ skill = \"skill/con\" }] }]",
            "`adept-power/combat-sense` takes no such choice",
        ),
        (
            "adept = [{ power = [\"adept-power/improved-ability\"], skills = [{ group = \"nah\" }] }]",
            "`nah` not found in skill-groups",
        ),
        (
            "adept = [{ power = [\"adept-power/mystic-armor\"], points = 0.75 }]",
            "`adept-power/mystic-armor` does not divide 0.75 Power Points",
        ),
        (
            "adept = [{ power = [\"adept-power/mystic-armor\"], points = 1.0, level = 2 }]",
            "a free power takes `level` or `points`",
        ),
        (
            "requires = { tradition = \"nah\" }",
            "`nah` not found in traditions",
        ),
        (
            "magician-choice.nah = []",
            "`magician-choice` needs two alternatives",
        ),
        ("all-choice.nah = []", "`all-choice` needs two alternatives"),
        (
            "all-choice = { a = [], b = [] }\nmagician-choice = { c = [], d = [] }",
            "a pick names one of `all-choice` or `magician-choice`",
        ),
    ];
    for (fields, message) in cases {
        let mut files = data();
        append(
            &mut files,
            file,
            &format!("\n[[mentor]]\nid = \"mentor/nah\"\n{fields}\n"),
        );
        assert_error(files, file, Some("mentor/nah"), message);
    }
}

#[test]
fn way_problems() {
    let file = "qualities.toml";
    let cases = [
        ("powers = [{ id = \"nah\" }]", "unknown adept power `nah`"),
        (
            "powers = [{ id = \"adept-power/skate\", limits = [\"mental\"] }]",
            "`adept-power/skate` takes no such choice",
        ),
        (
            "powers = [{ id = \"adept-power/skate\" }], except = [\"adept-power/skate\"]",
            "`way` takes `powers` or `except`, not both",
        ),
        ("except = [\"nah\"]", "`nah` not found in adept-powers"),
    ];
    for (way, message) in cases {
        let mut files = data();
        let entry = format!(
            "\n[[quality]]\nid = \"quality/nah\"\nkind = \"positive\"\nkarma = 1\nway = {{ {way} }}\n"
        );
        append(&mut files, file, &entry);
        assert_error(files, file, Some("quality/nah"), message);
    }
}

#[test]
fn missing_text_reports_partial_language() {
    let mut files = data();
    files.remove("lang/de/skill-groups.toml");
    let rules = Rules::from_files(files).unwrap();
    let missing = rules.missing_text("de");
    assert_eq!(missing.len(), rules.skill_groups.len());
    assert!(
        missing
            .iter()
            .all(|e| e.file == "lang/de/skill-groups.toml")
    );
}

#[test]
fn text_falls_back_to_english() {
    let mut files = data();
    files.remove("lang/de/skill-groups.toml");
    let rules = Rules::from_files(files).unwrap();
    let text = |category, id| Language::German.during(|| rules.text(category, id));
    let name = |category, id| text(category, id).map(|t| t.name.as_str());
    assert_eq!(name(Category::Metatypes, "metatype/dwarf"), Some("Zwerg"));
    assert_eq!(
        name(Category::SkillGroups, "skill-group/acting"),
        Some("Acting")
    );
    assert_eq!(name(Category::SkillGroups, "no-such-group"), None);
}

#[test]
fn invalid_toml() {
    let mut files = data();
    append(&mut files, "skills.toml", "garbage\n");
    assert_error(files, "skills.toml", None, "expected");
}

#[test]
fn unknown_field() {
    let mut files = data();
    append(&mut files, "skill-groups.toml", "name = \"X\"\n");
    assert_error(files, "skill-groups.toml", None, "unknown field");
}

#[test]
fn wrong_top_level_key() {
    let mut files = data();
    files.insert(
        "skill-groups.toml".into(),
        "[[skill-groups]]\nid = \"skill-group/engineering\"\n".into(),
    );
    assert_error(
        files,
        "skill-groups.toml",
        None,
        "unexpected `[[skill-groups]]`",
    );
}

#[test]
fn missing_file() {
    let mut files = data();
    files.remove("books.toml");
    assert_error(files, "books.toml", None, "missing file");
}

#[test]
fn unknown_file() {
    let mut files = data();
    files.insert("lang/de/gears.toml".into(), String::new());
    assert_error(files, "lang/de/gears.toml", None, "unknown file");
}

#[test]
fn duplicate_id() {
    let mut files = data();
    append(
        &mut files,
        "skill-groups.toml",
        "\n[[skill-group]]\nid = \"skill-group/engineering\"\n",
    );
    assert_error(
        files,
        "skill-groups.toml",
        Some("skill-group/engineering"),
        "duplicate id",
    );
}

#[test]
fn book_language_without_lang_dir() {
    let mut files = data();
    let book = "\n[[book]]\nid = \"book/x\"\ncode = \"X\"\nname = \"X\"\nlanguage = \"fr\"\n";
    append(&mut files, "books.toml", book);
    assert_error(files, "books.toml", Some("book/x"), "no lang/fr directory");
}

#[test]
fn book_translation_problems() {
    let book = |id: &str, language: &str, of: &str| {
        format!(
            "\n[[book]]\nid = \"{id}\"\ncode = \"X\"\nname = \"X\"\nlanguage = \"{language}\"\ntranslation-of = \"{of}\"\n"
        )
    };
    for (books, id, message) in [
        (
            book("book/x", "de", "nope"),
            "book/x",
            "translation of unknown book `nope`",
        ),
        (
            book("book/x", "en", "book/sr5"),
            "book/x",
            "translation of `book/sr5` in the same language",
        ),
        (
            book("book/x", "en", "book/sr5-de"),
            "book/x",
            "translation of `book/sr5-de`, itself a translation",
        ),
    ] {
        let mut files = data();
        append(&mut files, "books.toml", &books);
        assert_error(files, "books.toml", Some(id), message);
    }
}

#[test]
fn english_required() {
    let mut files = data();
    files.retain(|file, _| !file.starts_with("lang/en/"));
    assert_error(files, "lang/en", None, "English texts are required");
}

#[test]
fn missing_level() {
    let mut files = data();
    let text = files[CREATION]
        .split("[level.prime]")
        .next()
        .unwrap()
        .to_owned();
    files.insert(CREATION.into(), text);
    assert_error(files, CREATION, None, "no `level.prime`");
}

#[test]
fn text_for_unknown_id() {
    let mut files = data();
    append(
        &mut files,
        "lang/de/skills.toml",
        "\n[nope]\nname = \"X\"\nsource = { book = \"book/sr5-de\" }\n",
    );
    assert_error(
        files,
        "lang/de/skills.toml",
        Some("nope"),
        "`nope` not found in skills",
    );
}

#[test]
fn text_with_unknown_book() {
    let mut files = data();
    let text = files["lang/de/skill-groups.toml"].replace("\"book/sr5-de\"", "\"xyz\"");
    files.insert("lang/de/skill-groups.toml".into(), text);
    assert_error(
        files,
        "lang/de/skill-groups.toml",
        Some("skill-group/engineering"),
        "unknown book `xyz`",
    );
}

#[test]
fn text_with_book_in_other_language() {
    let mut files = data();
    let text = files["lang/de/skill-groups.toml"].replace("\"book/sr5-de\"", "\"book/sr5\"");
    files.insert("lang/de/skill-groups.toml".into(), text);
    assert_error(
        files,
        "lang/de/skill-groups.toml",
        Some("skill-group/engineering"),
        "book `book/sr5` is in `en`",
    );
}

#[test]
fn english_text_may_cite_the_only_edition() {
    let mut files = data();
    let text = files["lang/en/skill-groups.toml"].replace("\"book/sr5\"", "\"book/sr5-de\"");
    files.insert("lang/en/skill-groups.toml".into(), text);
    Rules::from_files(files.clone()).unwrap_or_else(|e| panic!("{e:#?}"));

    files.remove("lang/de/skill-groups.toml");
    assert_error(
        files,
        "lang/en/skill-groups.toml",
        Some("skill-group/engineering"),
        "book `book/sr5-de` is in `de`",
    );
}

#[test]
fn english_incomplete() {
    let mut files = data();
    let text = files["lang/en/skills.toml"].replace("lta = \"LTA (blimp)\"\n", "");
    files.insert("lang/en/skills.toml".into(), text);
    assert_error(
        files,
        "lang/en/skills.toml",
        Some("skill/aeronautics-mechanic"),
        "missing specialization `lta`",
    );

    let mut files = data();
    files.remove("lang/en/qualities.toml");
    assert_error(
        files,
        "lang/en/qualities.toml",
        Some("quality/lucky"),
        "missing text",
    );
}

#[test]
fn ids_start_with_their_kind() {
    let mut files = data();
    append(&mut files, "spirits.toml", "[[spirit]]\nid = \"ghost\"\n");
    assert_error(
        files,
        "spirits.toml",
        Some("ghost"),
        "needs to start with `spirit/`",
    );
}

#[test]
fn spirits_name_known_skills_and_powers() {
    let known = [
        r#""skill/running""#,
        r#""critter-power/fear""#,
        r#""critter-power/guard""#,
    ];
    let categories = ["skills", "critter-powers", "critter-powers"];
    for (wrong, category) in categories.into_iter().enumerate() {
        let mut ids = known;
        ids[wrong] = "\"nope\"";
        let [skill, power, optional] = ids;
        let stats = format!(
            "[[spirit]]\nid = \"spirit/x\"\n[spirit.stats]\nattributes = {{}}\ninitiative = 0\n\
             skills = [{skill}]\npowers = [{power}]\noptional = [{optional}]\n"
        );
        let mut files = data();
        append(&mut files, "spirits.toml", &stats);
        let message = format!("`nope` not found in {category}");
        assert_error(files, "spirits.toml", Some("spirit/x"), &message);
    }
}

#[test]
fn spirits_tell_what_their_senses_and_skill_are() {
    for (power, message) in [
        ("enhanced-senses", "`senses` go with"),
        ("skill", "`skill-of` goes with"),
    ] {
        let stats = format!(
            "[[spirit]]\nid = \"spirit/x\"\n[spirit.stats]\nattributes = {{}}\ninitiative = 0\n\
             skills = []\npowers = [\"critter-power/{power}\"]\noptional = []\n"
        );
        let mut files = data();
        append(&mut files, "spirits.toml", &stats);
        assert_error(files, "spirits.toml", Some("spirit/x"), message);
    }
}

#[test]
fn mastery_problems() {
    let check = |fields: &str, message: &str| {
        let mut files = data();
        append(&mut files, "qualities.toml", &format!("{QUALITY}{fields}"));
        assert_error(files, "qualities.toml", Some("quality/x"), message);
    };
    let skill =
        |rest: &str| format!("requires = {{ skill-rating = {{ id = \"skill/arcana\", {rest} }} }}");
    check(&skill("min = []"), "skill `skill/arcana` needs a `min`");
    check(
        &skill("min = [4], specializations = [\"nope\"]"),
        "skill `skill/arcana` has no specialization `nope`",
    );
    check(
        "requires = { knowledge-rating = { id = \"nope\", min = [1] } }",
        "`nope` not found in knowledge-skills",
    );
    check(
        "requires = { spells-among = { ids = [\"nope\"], count = 1 } }",
        "`nope` not found in spells",
    );
    check(
        "mastery = { traditions = [\"nope\"] }",
        "`nope` not found in traditions",
    );
}

#[test]
fn drake_problems() {
    let cases = [
        (
            "drake-types.toml",
            "drake-type",
            "attributes = {}\npowers = [\"nope\"]",
            "`nope` not found in drake-powers",
        ),
        (
            "drake-powers.toml",
            "drake-power",
            "types = [\"nope\"]",
            "`nope` not found in drake-types",
        ),
        (
            "drake-powers.toml",
            "drake-power",
            "effects = [{ modify = { stat = { skill-max = \"chosen\" }, by = 1 } }]",
            "a drake power cannot use the `chosen` skill",
        ),
        (
            "skills.toml",
            "skill",
            "category = \"physical\"\nattribute = \"agility\"\nlimit = \"physical\"\ndefaultable = true\nrequires = { drake-power = \"nope\" }",
            "`nope` not found in drake-powers",
        ),
    ];
    for (file, table, fields, message) in cases {
        let mut files = data();
        append(
            &mut files,
            file,
            &format!("\n[[{table}]]\nid = \"{table}/nah\"\n{fields}\n"),
        );
        assert_error(files, file, Some(&*format!("{table}/nah")), message);
    }
}

/// Whatever the app leaves out of these is told in words.
#[test]
fn what_magic_leaves_out_is_noted() {
    let rules = Rules::from_files(data()).unwrap();
    let traditions = rules
        .traditions
        .iter()
        .map(|t| (Category::Traditions, &t.id, t.unmodelled));
    let mentors = rules.mentor_spirits.iter();
    let mentors = mentors.map(|m| (Category::MentorSpirits, &m.id, m.unmodelled));
    let powers = rules.adept_powers.iter();
    let powers = powers.map(|p| (Category::AdeptPowers, &p.id, p.unmodelled));
    let metamagics = rules.metamagics.iter().chain(&rules.echoes);
    let metamagics = metamagics.map(|m| (m.category(), &m.id, m.unmodelled));
    let enhancements = rules.enhancements.iter();
    let enhancements = enhancements.map(|e| (Category::Enhancements, &e.id, e.unmodelled));
    let enchantments = rules.enchantments.iter();
    let enchantments = enchantments.map(|e| (Category::Enchantments, &e.id, e.unmodelled));
    let learned = metamagics.chain(enhancements).chain(enchantments);
    for (category, id, unmodelled) in traditions.chain(mentors).chain(powers).chain(learned) {
        let noted = !crate::names::notes(&rules, category, id).is_empty();
        assert!(noted || !unmodelled, "{category} {id}");
    }
    for society in &rules.magical_societies {
        let notes = crate::names::notes(&rules, Category::MagicalSocieties, &society.id);
        // Its areas of expertise, and what is due when that is no amount in nuyen.
        let lines = if society.dues > 0 { 1 } else { 2 };
        assert_eq!(notes.len(), lines, "{}", society.id);
    }
}

/// Core p.258: a common or hacking program, which an agent isn't.
#[test]
fn every_program_has_an_echo() {
    let rules = Rules::from_files(data()).unwrap();
    let programs = rules.gear.iter().filter(|g| g.is_program());
    for program in programs.filter(|g| g.id != "software/agent") {
        let mut echoes = rules.echoes.iter();
        let copied = echoes.any(|e| e.gear.as_ref() == Some(&program.id));
        assert!(copied, "{}: run tools/gen_echoes.py", program.id);
    }
}

#[test]
fn every_keyword_is_explained() {
    let rules = Rules::from_files(data()).unwrap();
    for spell in &rules.spells {
        let applying = rules.spell_rules.iter().filter(|r| r.applies_to(spell));
        let applying: Vec<_> = applying.collect();
        for keyword in &spell.keywords {
            let explained = applying.iter().any(|r| r.explains(keyword));
            assert!(explained, "{}: {keyword}", spell.id);
        }
    }
    for ritual in &rules.rituals {
        for keyword in &ritual.keywords {
            let mut applying = rules.spell_rules.iter();
            let explained = applying.any(|r| r.applies_to_ritual(ritual) && r.explains(keyword));
            assert!(explained, "{}: {keyword}", ritual.id);
        }
    }
    for rule in &rules.spell_rules {
        let used = rules.spells.iter().any(|s| rule.applies_to(s))
            || rules.rituals.iter().any(|r| rule.applies_to_ritual(r));
        assert!(used, "{}", rule.id);
        assert!(!crate::names::notes(&rules, Category::SpellRules, &rule.id).is_empty());
    }
}

/// Line by line, so that no rule is told in one language only.
#[test]
fn notes_match_in_every_language() {
    let rules = Rules::from_files(data()).unwrap();
    for (lang, texts) in &rules.texts {
        for (category, entries) in &rules.texts["en"] {
            for (id, en) in entries {
                let count = |t: &Text| {
                    let chosen = t.choice_notes.iter();
                    let chosen = chosen.map(|(id, notes)| (id.clone(), notes.len()));
                    (t.notes.len(), chosen.collect::<Vec<_>>())
                };
                let other = texts[category].get(id).map(count);
                assert_eq!(other, Some(count(en)), "{lang}: {category} {id}");
            }
        }
    }
}

#[test]
fn metavariants_belong_to_a_metatype() {
    let rules = Rules::from_files(data()).unwrap();
    let variants = |own: &str| {
        let of = |m: &&Metatype| m.variant_of.as_deref() == Some(own);
        rules.metatypes.iter().filter(of).count()
    };
    let own = ["human", "elf", "dwarf", "ork", "troll"];
    assert_eq!(
        own.map(|id| variants(&format!("metatype/{id}"))),
        [1, 4, 4, 4, 4]
    );
    for own in ["metatype/oni", "metatype/x"] {
        let mut files = data();
        let metatypes = files.get_mut("metatypes.toml").unwrap();
        *metatypes = metatypes.replace(
            "variant-of = \"metatype/human\"",
            &format!("variant-of = \"{own}\""),
        );
        let message = "`variant-of` is not a metatype of its own";
        assert_error(files, "metatypes.toml", Some("metatype/nartaki"), message);
    }
}
