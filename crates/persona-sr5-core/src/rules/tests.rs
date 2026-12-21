use super::*;
use crate::character::Level;
use std::path::Path;

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");

fn data() -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    read_tree(Path::new(DATA), "", &mut files).unwrap();
    files
}

fn append(files: &mut BTreeMap<String, String>, file: &str, text: &str) {
    files.get_mut(file).unwrap().push_str(text);
}

/// Loads `files` and asserts it fails with an error at `file`/`id` containing `message`.
#[track_caller]
fn assert_error(files: BTreeMap<String, String>, file: &str, id: Option<&str>, message: &str) {
    let errors = Rules::from_files(files).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.file == file && e.id.as_deref() == id && e.message.contains(message)),
        "no `{message}` at {file} {id:?} in {errors:#?}"
    );
}

#[track_caller]
fn find<'a, T: HasId>(entries: &'a [T], id: &str) -> &'a T {
    entries
        .iter()
        .find(|e| e.id() == id)
        .unwrap_or_else(|| panic!("no `{id}`"))
}

#[test]
fn data_loads() {
    let rules = Rules::load(Path::new(DATA)).unwrap_or_else(|e| panic!("{e:#?}"));
    assert!(rules.missing_text("de").is_empty());

    let elf = find(&rules.metatypes, "elf");
    assert_eq!(
        (elf.attributes.charisma.min, elf.attributes.charisma.max),
        (3, 8)
    );
    assert!(matches!(&elf.effects[0], Effect::Grant { quality } if quality == "low-light-vision"));
    assert!(!elf.unmodelled);
    let troll = find(&rules.metatypes, "troll");
    assert_eq!(
        (troll.attributes.body.min, troll.attributes.body.max),
        (5, 10)
    );
    assert!(troll.unmodelled);
    assert!(find(&rules.qualities, "weak-immune-system").unmodelled);

    let skill = find(&rules.skills, "aeronautics-mechanic");
    assert_eq!(skill.attribute, Attribute::Logic);
    assert_eq!(skill.group.as_deref(), Some("engineering"));

    let exceptional = find(&rules.qualities, "exceptional-attribute");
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
    let lucky = find(&rules.qualities, "lucky");
    assert!(matches!(
        lucky.effects[0],
        Effect::Modify {
            stat: Stat::AttributeMax(AttributeRef::Fixed(Attribute::Edge)),
            by: Amount::Flat(1)
        }
    ));
    assert!(matches!(&lucky.requires, Some(Requirement::Not(_))));

    let aero = &rules.texts["en"]["skills"]["aeronautics-mechanic"];
    assert_eq!(aero.specializations["lta"], "LTA (blimp)");

    let point_buy = &rules.point_buy;
    assert_eq!(point_buy.starting_karma, 800);
    assert_eq!(point_buy.gear_karma_max, 225);
    assert_eq!(
        ["human", "elf", "dwarf", "ork", "troll"].map(|id| point_buy.metatype_karma[id]),
        [0, 40, 50, 50, 90]
    );
    let technomancer = find(&rules.magic_types, "technomancer");
    assert_eq!(technomancer.attribute, Attribute::Resonance);
    assert_eq!(point_buy.magic_type_karma["mystic-adept"], 35);
    assert_eq!(point_buy.magic_type_rating, 1);
    let aspects = &find(&rules.magic_types, "aspected-magician").aspects;
    assert_eq!(aspects, &["sorcery", "conjuring", "enchanting"]);
    assert_eq!(rules.creation.magic_max, 6);
    let aspected = &rules.texts["de"]["magic-types"]["aspected-magician"];
    assert_eq!(aspected.name, "Aspektzauberer");
    assert_eq!(rules.creation.active_skill_max, 6);
    assert_eq!(
        rules.creation.level[&Level::Prime].contact_karma_per_charisma,
        6
    );
    let c = &rules.priority[&Priority::C];
    assert_eq!((c.sum_to_ten_cost, c.skill_points), (2, 28));
    assert_eq!(c.special_attribute_points["elf"], 3);
    assert!(!c.special_attribute_points.contains_key("troll"));
    let technomancer = |letter| {
        let t = &rules.priority[&letter].magic["technomancer"];
        let skills = t.free_skills.as_ref().unwrap();
        (t.rating, skills.count, skills.rating, t.complex_forms)
    };
    assert_eq!(technomancer(Priority::A), (6, 3, 5, 7));
    assert_eq!(technomancer(Priority::B), (4, 3, 4, 4));
    assert_eq!(technomancer(Priority::C), (3, 3, 2, 3));
    let adept = &rules.priority[&Priority::B].magic["adept"];
    let free = adept.free_skills.as_ref().unwrap();
    assert_eq!((adept.rating, free.count, free.rating), (6, 1, 4));
    assert!(free.category.is_none() && free.groups.is_empty());
    let d = &rules.priority[&Priority::D].magic;
    assert_eq!(d["adept"].rating, 2);
    assert!(d["adept"].free_skills.is_none());
    assert!(!d.contains_key("magician"));
    assert!(rules.priority[&Priority::E].magic.is_empty());
    assert_eq!(rules.creation.contact_karma_max, 7);

    let action = find(&rules.matrix_actions, "matrix-perception");
    let test = action.test.as_ref().unwrap();
    assert_eq!(
        (&*test.skill, test.attribute, test.limit),
        (
            "computer",
            Attribute::Intuition,
            MatrixAttribute::DataProcessing
        )
    );
    assert!(find(&rules.matrix_actions, "grid-hop").test.is_none());
    let de = &rules.texts["de"]["matrix-actions"]["control-device"];
    assert_eq!(de.name, "Gerät steuern");

    let increase = find(&rules.spells, "increase-attribute");
    assert_eq!(
        (increase.category, increase.version),
        (SpellCategory::Health, Some(SpellVersion::Attribute))
    );
    assert_eq!(find(&rules.spells, "fireball").version, None);
    assert_eq!(
        rules.texts["de"]["rituals"]["watcher"].source.page,
        Some(297)
    );

    let reflexes = find(&rules.adept_powers, "improved-reflexes");
    assert_eq!(reflexes.levels, [1.5, 2.5, 3.5]);
    let ability = find(&rules.adept_powers, "improved-ability");
    assert_eq!(
        (ability.per_level, ability.choice),
        (Some(0.5), Some(PowerChoice::Skill))
    );
    assert_eq!(
        find(&rules.adept_powers, "astral-perception").cost,
        Some(1.0)
    );
    let de = &rules.texts["de"]["adept-powers"]["improved-ability"];
    assert_eq!(de.source.page, Some(311));
}

#[test]
fn adept_power_needs_one_cost() {
    for (cost, message) in [
        ("", "needs exactly one of `cost`, `per-level`, `levels`"),
        (
            "cost = 2\nper-level = 1\n",
            "needs exactly one of `cost`, `per-level`, `levels`",
        ),
        (
            "cost = 0.3\n",
            "costs are positive multiples of 0.25 Power Points",
        ),
        (
            "levels = [1, 0]\n",
            "costs are positive multiples of 0.25 Power Points",
        ),
    ] {
        let mut files = data();
        append(
            &mut files,
            "adept-powers.toml",
            &format!("[[adept-power]]\nid = \"nah\"\n{cost}"),
        );
        append(
            &mut files,
            "lang/en/adept-powers.toml",
            "[nah]\nname = \"Nah\"\nsource = { book = \"sr5\" }\n",
        );
        assert_error(files, "adept-powers.toml", Some("nah"), message);
    }
}

#[test]
fn adept_power_skills() {
    let cases = [
        (
            "choice = \"skill\"",
            "`skills` goes with a `skill` choice, and only there",
        ),
        (
            "skills = [{ category = \"combat\" }]",
            "`skills` goes with a `skill` choice, and only there",
        ),
        (
            "choice = \"skill\"\nskills = [{ skill = \"no-skill\" }]",
            "`no-skill` not found in skills",
        ),
        (
            "choice = \"skill\"\nskills = [{ group = \"chosen\" }]",
            "a power cannot use the `chosen` group",
        ),
        (
            "choice = \"skill\"\nskills = [{ category = \"combat\" }]\nexcept = [\"no-skill\"]",
            "`no-skill` not found in skills",
        ),
    ];
    for (fields, message) in cases {
        let mut files = data();
        append(
            &mut files,
            "adept-powers.toml",
            &format!("[[adept-power]]\nid = \"nah\"\ncost = 1\n{fields}\n"),
        );
        append(
            &mut files,
            "lang/en/adept-powers.toml",
            "[nah]\nname = \"Nah\"\nsource = { book = \"sr5\" }\n",
        );
        assert_error(files, "adept-powers.toml", Some("nah"), message);
    }
}

#[test]
fn adept_power_effects() {
    let skill = "{ dice = { pool = { skill = \"chosen\" }, by = 1 } }";
    let limit = "{ modify = { stat = { limit = \"chosen\" }, by = 1 } }";
    let cases = [
        (
            format!("choice = \"limit\"\neffects = [{skill}]"),
            "the `chosen` skill needs a `skill` choice",
        ),
        (
            format!("effects = [{limit}]"),
            "the `chosen` limit needs a `limit` choice",
        ),
        (
            "effects = [{ dice = { pool = { matrix-action = \"chosen\" }, by = 1 } }]".into(),
            "a power cannot use the `chosen` group or Matrix action",
        ),
        (
            "effects = [{ grant = { quality = \"ambidextrous\" } }]".into(),
            "a power cannot `grant` or `choose`",
        ),
        (
            "effects = [{ modify = { stat = \"armor\", by = [1, 2] } }]".into(),
            "a value per rating needs `ratings`",
        ),
    ];
    for (fields, message) in cases {
        let mut files = data();
        append(
            &mut files,
            "adept-powers.toml",
            &format!("[[adept-power]]\nid = \"nah\"\ncost = 1\n{fields}\n"),
        );
        append(
            &mut files,
            "lang/en/adept-powers.toml",
            "[nah]\nname = \"Nah\"\nsource = { book = \"sr5\" }\n",
        );
        assert_error(files, "adept-powers.toml", Some("nah"), message);
    }
}

#[test]
fn per_level_only_on_powers() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "effects = [{ modify = { stat = \"armor\", by = { per-level = 1 } } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "a value per level is for adept powers",
    );
}

#[test]
fn matrix_action_with_unknown_skill() {
    let mut files = data();
    append(
        &mut files,
        "matrix-actions.toml",
        "[[matrix-action]]\nid = \"nah\"\n\
         test = { skill = \"nope\", attribute = \"logic\", limit = \"attack\" }\n",
    );
    append(
        &mut files,
        "lang/en/matrix-actions.toml",
        "[nah]\nname = \"Nah\"\nsource = { book = \"sr5\" }\n",
    );
    assert_error(
        files,
        "matrix-actions.toml",
        Some("nah"),
        "`nope` not found in skills",
    );
}

#[test]
fn missing_text_reports_partial_language() {
    let mut files = data();
    files.remove("lang/de/qualities.toml");
    let rules = Rules::from_files(files).unwrap();
    let missing = rules.missing_text("de");
    assert_eq!(missing.len(), rules.qualities.len());
    assert!(missing.iter().all(|e| e.file == "lang/de/qualities.toml"));
}

#[test]
fn text_falls_back_to_english() {
    let mut files = data();
    files.remove("lang/de/qualities.toml");
    let rules = Rules::from_files(files).unwrap();
    let name = |category, id| rules.text("de", category, id).map(|t| t.name.as_str());
    assert_eq!(name("metatypes", "dwarf"), Some("Zwerg"));
    assert_eq!(name("qualities", "ambidextrous"), Some("Ambidextrous"));
    assert_eq!(name("qualities", "no-such-quality"), None);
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
        "[[skill-groups]]\nid = \"engineering\"\n".into(),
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
    files.insert("lang/de/gear.toml".into(), String::new());
    assert_error(files, "lang/de/gear.toml", None, "unknown file");
}

#[test]
fn duplicate_id() {
    let mut files = data();
    append(
        &mut files,
        "skill-groups.toml",
        "\n[[skill-group]]\nid = \"engineering\"\n",
    );
    assert_error(
        files,
        "skill-groups.toml",
        Some("engineering"),
        "duplicate id",
    );
}

#[test]
fn book_language_without_lang_dir() {
    let mut files = data();
    let book = "\n[[book]]\nid = \"x\"\ncode = \"X\"\nname = \"X\"\nlanguage = \"fr\"\n";
    append(&mut files, "books.toml", book);
    assert_error(files, "books.toml", Some("x"), "no lang/fr directory");
}

#[test]
fn english_required() {
    let mut files = data();
    files.retain(|file, _| !file.starts_with("lang/en/"));
    assert_error(files, "lang/en", None, "English texts are required");
}

#[test]
fn unknown_skill_group() {
    let mut files = data();
    let text = files["skills.toml"].replace("\"engineering\"", "\"nope\"");
    files.insert("skills.toml".into(), text);
    assert_error(
        files,
        "skills.toml",
        Some("aeronautics-mechanic"),
        "`nope` not found in skill-groups",
    );
}

#[test]
fn skill_requires_unknown_ids() {
    for (from, to, id, category) in [
        (
            "type = \"technomancer\"",
            "type = \"nope\"",
            "compiling",
            "magic-types",
        ),
        (
            "aspect = \"sorcery\"",
            "aspect = \"nope\"",
            "counterspelling",
            "skill-groups",
        ),
        (
            "adept-power = \"astral-perception\"",
            "adept-power = \"nope\"",
            "assensing",
            "adept-powers",
        ),
    ] {
        let mut files = data();
        let text = files["skills.toml"].replacen(from, to, 1);
        files.insert("skills.toml".into(), text);
        let message = format!("`nope` not found in {category}");
        assert_error(files, "skills.toml", Some(id), &message);
    }
}

const QUALITY: &str = "\n[[quality]]\nid = \"x\"\nkind = \"positive\"\n";

#[test]
fn grant_unknown_quality() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "effects = [{ grant = { quality = \"nope\" } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "`nope` not found in qualities",
    );
}

#[test]
fn requires_unknown_metatype() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "requires = { not = { metatype = \"nope\" } }\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "`nope` not found in metatypes",
    );
}

#[test]
fn requires_unknown_quality() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "requires = { any = [{ quality = \"nope\" }] }\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "`nope` not found in qualities",
    );
}

#[test]
fn chosen_outside_choose() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    let effects = "effects = [{ modify = { stat = { attribute-max = \"chosen\" }, by = 1 } }]\n";
    append(&mut files, "qualities.toml", effects);
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "`chosen` outside `choose`",
    );
}

#[test]
fn per_rating_amounts() {
    let rules = Rules::from_files(data()).unwrap_or_else(|e| panic!("{e:#?}"));
    assert!(matches!(
        &find(&rules.qualities, "will-to-live").effects[0],
        Effect::Modify { stat: Stat::Overflow, by: Amount::PerRating(by) } if by == &[1, 2, 3]
    ));
    let none = BTreeMap::new();
    assert_eq!(Amount::PerRating(vec![1, 2, 3]).at(Some(2), &none), 2);
    assert_eq!(Amount::PerRating(vec![1, 2, 3]).at(None, &none), 1);

    let by = "effects = [{ modify = { stat = \"reach\", by = [1, 2] } }]\n";
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(&mut files, "qualities.toml", by);
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "a value per rating needs `ratings`",
    );
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(&mut files, "qualities.toml", "ratings = [1, 2, 3]\n");
    append(&mut files, "qualities.toml", by);
    assert_error(files, "qualities.toml", Some("x"), "2 values for 3 ratings");
}

#[test]
fn chosen_skill_only_on_qualities() {
    let rules = Rules::from_files(data()).unwrap_or_else(|e| panic!("{e:#?}"));
    assert!(chooses_skill(&find(&rules.qualities, "aptitude").effects));
    assert!(chooses_skill(
        &find(&rules.qualities, "loss-of-confidence").effects
    ));
    assert!(!chooses_skill(&find(&rules.qualities, "catlike").effects));

    let mut files = data();
    let metatypes = files.get_mut("metatypes.toml").unwrap();
    *metatypes = metatypes.replacen(
        "sprint-per-hit = 2\n",
        "sprint-per-hit = 2\neffects = [{ dice = { pool = { skill = \"chosen\" }, by = 1 } }]\n",
        1,
    );
    assert_error(
        files,
        "metatypes.toml",
        Some("human"),
        "a metatype cannot use the `chosen` skill",
    );

    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "effects = [{ modify = { stat = { skill-max = \"juggling\" }, by = 1 } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "`juggling` not found in skills",
    );

    assert!(chooses_group(
        &find(&rules.qualities, "incompetent").effects
    ));
    assert!(!chooses_group(&find(&rules.qualities, "aptitude").effects));
    let mut files = data();
    let metatypes = files.get_mut("metatypes.toml").unwrap();
    *metatypes = metatypes.replacen(
        "sprint-per-hit = 2\n",
        "sprint-per-hit = 2\neffects = [{ unaware = { group = \"chosen\" } }]\n",
        1,
    );
    assert_error(
        files,
        "metatypes.toml",
        Some("human"),
        "a metatype cannot use the `chosen` group",
    );
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "effects = [{ forbid-skills = { group = \"juggling\" } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "`juggling` not found in skill-groups",
    );

    assert!(chooses_matrix_action(
        &find(&rules.qualities, "codeslinger").effects
    ));
    let mut files = data();
    let metatypes = files.get_mut("metatypes.toml").unwrap();
    *metatypes = metatypes.replacen(
        "sprint-per-hit = 2\n",
        "sprint-per-hit = 2\neffects = [{ dice = { pool = { matrix-action = \"chosen\" }, by = 1 } }]\n",
        1,
    );
    assert_error(
        files,
        "metatypes.toml",
        Some("human"),
        "a metatype cannot use the `chosen` Matrix action",
    );
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "effects = [{ dice = { pool = { matrix-action = \"juggling\" }, by = 1 } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "`juggling` not found in matrix-actions",
    );
}

#[test]
fn per_part_amounts() {
    let rules = Rules::from_files(data()).unwrap_or_else(|e| panic!("{e:#?}"));
    let Effect::Dice { by, .. } = &find(&rules.qualities, "allergy").effects[0] else {
        panic!("not a dice effect");
    };
    let parts = |severity: &str| BTreeMap::from([("severity".to_owned(), severity.to_owned())]);
    assert_eq!(by.at(None, &parts("moderate")), -4);
    assert_eq!(by.at(None, &parts("severe")), 0);
    assert_eq!(by.at(None, &BTreeMap::new()), 0);

    let quality = concat!(
        "karma-parts.size = [{ id = \"small\", karma = 1 }, { id = \"big\", karma = 2 }]\n",
        "karma-parts.colour = [{ id = \"red\", karma = 1 }]\n",
    );
    for (by, message) in [
        (
            "{ size = { huge = 1 } }",
            "karma part `size` has no option `huge`",
        ),
        ("{ weight = { big = 1 } }", "`weight` is not a karma part"),
        (
            "{ size = { big = 1 }, colour = { red = 1 } }",
            "a value per option names exactly one karma part",
        ),
    ] {
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(&mut files, "qualities.toml", quality);
        let effect = format!("effects = [{{ modify = {{ stat = \"reach\", by = {by} }} }}]\n");
        append(&mut files, "qualities.toml", &effect);
        assert_error(files, "qualities.toml", Some("x"), message);
    }
}

#[test]
fn threshold_and_glitch_effects() {
    let rules = Rules::from_files(data()).unwrap_or_else(|e| panic!("{e:#?}"));
    assert!(matches!(
        &find(&rules.qualities, "juryrigger").effects[1],
        Effect::Threshold { pool: PoolTarget::Category(SkillCategory::Technical), by: Amount::Flat(-1), when: Some(w) }
            if w == "juryrigging"
    ));
    assert!(matches!(
        &find(&rules.qualities, "social-stress").effects[0],
        Effect::Glitch { pool: PoolTarget::Skill(SkillRef::Id(s)), by: Amount::Flat(-1), when: None }
            if s == "leadership"
    ));

    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    let effect =
        "effects = [{ glitch = { pool = { skill = \"nope\" }, by = 1, when = \"nah\" } }]\n";
    append(&mut files, "qualities.toml", effect);
    assert_error(
        files.clone(),
        "qualities.toml",
        Some("x"),
        "`nope` not found in skills",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "`nah` not found in conditions",
    );
}

#[test]
fn dice_effects() {
    let dice = concat!(
        "effects = [\n",
        "    { dice = { pool = { skill = \"sneaking\" }, by = 2, when = \"in-rain\" } },\n",
        "    { dice = { pool = { attribute = \"agility\" }, by = 1 } },\n",
        "    { dice = { pool = { test = \"judge-intentions\" }, by = 1 } },\n",
        "    { dice = { when = \"in-rain\", by = 1 } },\n",
        "]\n",
    );
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(&mut files, "qualities.toml", dice);
    assert_error(
        files.clone(),
        "qualities.toml",
        Some("x"),
        "`in-rain` not found in conditions",
    );

    append(
        &mut files,
        "conditions.toml",
        "[[condition]]\nid = \"in-rain\"\n",
    );
    let text = "[in-rain]\nname = \"In rain\"\nsource = { book = \"sr5\", page = 1 }\n";
    append(&mut files, "lang/en/conditions.toml", text);
    let x = "[x]\nname = \"X\"\nsource = { book = \"sr5\", page = 1 }\n";
    append(&mut files, "lang/en/qualities.toml", x);
    let rules = Rules::from_files(files.clone()).unwrap_or_else(|e| panic!("{e:#?}"));
    assert!(matches!(
        &find(&rules.qualities, "x").effects[0],
        Effect::Dice { pool: Some(PoolTarget::Skill(SkillRef::Id(s))), by: Amount::Flat(2), when: Some(w) }
            if s == "sneaking" && w == "in-rain"
    ));
    assert!(matches!(
        &find(&rules.qualities, "x").effects[1],
        Effect::Dice {
            pool: Some(PoolTarget::Attribute(Attribute::Agility)),
            by: Amount::Flat(1),
            when: None
        }
    ));
    assert!(matches!(
        &find(&rules.qualities, "x").effects[2],
        Effect::Dice {
            pool: Some(PoolTarget::Test(Test::JudgeIntentions)),
            ..
        }
    ));

    append(
        &mut files,
        "qualities.toml",
        "\n[[quality]]\nid = \"y\"\nkind = \"positive\"\neffects = [{ dice = { pool = { skill = \"nope\" }, by = 1 } }]\n",
    );
    assert_error(
        files.clone(),
        "qualities.toml",
        Some("y"),
        "`nope` not found in skills",
    );

    append(
        &mut files,
        "qualities.toml",
        "\n[[quality]]\nid = \"z\"\nkind = \"positive\"\neffects = [{ dice = { by = 1 } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("z"),
        "`dice` needs a `pool` or a `when`",
    );
}

#[test]
fn karma_and_ratings() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "karma = 4\nratings = [4, 8]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "sets more than one of `karma`, `ratings`, `karma-parts`",
    );
}

#[test]
fn ratings_and_karma_parts() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "ratings = [4, 8]\nkarma-parts.size = [{ id = \"small\", karma = 2 }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "sets more than one of `karma`, `ratings`, `karma-parts`",
    );
}

#[test]
fn empty_karma_part() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(&mut files, "qualities.toml", "karma-parts.size = []\n");
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "karma part `size` has no options",
    );
}

#[test]
fn duplicate_karma_part_option() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "karma-parts.size = [{ id = \"small\", karma = 2 }, { id = \"small\", karma = 3 }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "karma part `size` lists `small` twice",
    );
}

#[test]
fn empty_choose() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "effects = [{ choose = { attribute = [], then = [] } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("x"),
        "`choose` lists no attributes",
    );
}

#[test]
fn point_buy_for_unknown_metatype() {
    let mut files = data();
    let text = files[POINT_BUY].replace("troll = 90\n", "troll = 90\nnope = 10\n");
    files.insert(POINT_BUY.into(), text);
    assert_error(
        files,
        POINT_BUY,
        Some("nope"),
        "`nope` not found in metatypes",
    );
}

#[test]
fn point_buy_for_unknown_magic_type() {
    let mut files = data();
    append(&mut files, POINT_BUY, "nope = 10\n");
    assert_error(
        files,
        POINT_BUY,
        Some("nope"),
        "`nope` not found in magic-types",
    );
}

#[test]
fn magic_type_without_point_buy_karma() {
    let mut files = data();
    let text = files[POINT_BUY].replace("adept = 20\n", "");
    files.insert(POINT_BUY.into(), text);
    assert_error(files, POINT_BUY, Some("adept"), "no `magic-type-karma`");
}

#[test]
fn magic_type_with_other_attribute() {
    let mut files = data();
    let text = files["magic-types.toml"].replace("\"resonance\"", "\"logic\"");
    files.insert("magic-types.toml".into(), text);
    assert_error(
        files,
        "magic-types.toml",
        Some("technomancer"),
        "not magic or resonance",
    );
}

#[test]
fn magic_type_with_unknown_aspect() {
    let mut files = data();
    let text = files["magic-types.toml"].replace("\"enchanting\"", "\"nope\"");
    files.insert("magic-types.toml".into(), text);
    assert_error(
        files,
        "magic-types.toml",
        Some("aspected-magician"),
        "`nope` not found in skill-groups",
    );
}

#[test]
fn metatype_without_point_buy_karma() {
    let mut files = data();
    let text = files[POINT_BUY].replace("troll = 90\n", "");
    files.insert(POINT_BUY.into(), text);
    assert_error(files, POINT_BUY, Some("troll"), "no `metatype-karma`");
}

#[test]
fn priority_missing_letter() {
    let mut files = data();
    let text = files[PRIORITY].split("[E]").next().unwrap().to_owned();
    files.insert(PRIORITY.into(), text);
    assert_error(files, PRIORITY, None, "no `E`");
}

#[test]
fn priority_for_unknown_metatype() {
    let mut files = data();
    let text = files[PRIORITY].replace("{ human = 1 }", "{ human = 1, nope = 0 }");
    files.insert(PRIORITY.into(), text);
    assert_error(
        files,
        PRIORITY,
        Some("nope"),
        "`nope` not found in metatypes",
    );
}

#[test]
fn metatype_at_no_priority() {
    let mut files = data();
    let text = files[PRIORITY].replace(", troll = 5 }", " }");
    let text = text.replace(", troll = 0 }", " }");
    files.insert(PRIORITY.into(), text);
    assert_error(files, PRIORITY, Some("troll"), "at no priority");
}

#[test]
fn priority_for_unknown_magic_type() {
    let mut files = data();
    append(&mut files, PRIORITY, "\n[E.magic.nope]\nrating = 1\n");
    assert_error(
        files,
        PRIORITY,
        Some("nope"),
        "`nope` not found in magic-types",
    );
}

#[test]
fn priority_free_skills_from_unknown_group() {
    let mut files = data();
    let text = files[PRIORITY].replacen("\"tasking\"", "\"nope\"", 1);
    files.insert(PRIORITY.into(), text);
    assert_error(
        files,
        PRIORITY,
        Some("technomancer"),
        "`nope` not found in skill-groups",
    );
}

#[test]
fn priority_free_skills_with_both_filters() {
    let mut files = data();
    let text = files[PRIORITY].replacen(
        "category = \"magical\"",
        "category = \"magical\", groups = [\"sorcery\"]",
        1,
    );
    files.insert(PRIORITY.into(), text);
    assert_error(
        files,
        PRIORITY,
        Some("magician"),
        "both `category` and `groups`",
    );
}

#[test]
fn magic_type_at_no_priority() {
    let mut files = data();
    let text = files[PRIORITY].replace(".magic.adept]", ".magic.unused]");
    files.insert(PRIORITY.into(), text);
    assert_error(files, PRIORITY, Some("adept"), "at no priority");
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
        "\n[nope]\nname = \"X\"\nsource = { book = \"grw\" }\n",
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
    let text = files["lang/de/skill-groups.toml"].replace("\"grw\"", "\"xyz\"");
    files.insert("lang/de/skill-groups.toml".into(), text);
    assert_error(
        files,
        "lang/de/skill-groups.toml",
        Some("engineering"),
        "unknown book `xyz`",
    );
}

#[test]
fn text_with_book_in_other_language() {
    let mut files = data();
    let text = files["lang/de/skill-groups.toml"].replace("\"grw\"", "\"sr5\"");
    files.insert("lang/de/skill-groups.toml".into(), text);
    assert_error(
        files,
        "lang/de/skill-groups.toml",
        Some("engineering"),
        "book `sr5` is in `en`",
    );
}

#[test]
fn unknown_specialization() {
    let mut files = data();
    let text = files["lang/de/skills.toml"].replace(
        "[aeronautics-mechanic.specializations]\n",
        "[aeronautics-mechanic.specializations]\nnope = \"X\"\n",
    );
    files.insert("lang/de/skills.toml".into(), text);
    assert_error(
        files,
        "lang/de/skills.toml",
        Some("aeronautics-mechanic"),
        "unknown specialization `nope`",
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
        Some("aeronautics-mechanic"),
        "missing specialization `lta`",
    );

    let mut files = data();
    files.remove("lang/en/qualities.toml");
    assert_error(
        files,
        "lang/en/qualities.toml",
        Some("lucky"),
        "missing text",
    );
}
