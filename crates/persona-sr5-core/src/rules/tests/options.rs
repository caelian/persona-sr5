use super::*;

const FILE: &str = "options/test.toml";

/// Uneducated has two `cost` effects; the path reaches both.
const OPTION: &str = r#"
[[choice]]
id = "karma-only"

[[choice.patch]]
file = "qualities.toml"
id = "quality/uneducated"
set = { "effects.cost.skill-points" = false }
"#;

const TEXT: &str = r#"
["option/test"]
name = "Test"
source = { book = "book/sr5" }
choices = { karma-only = "Karma only" }
"#;

fn with_option(option: &str) -> BTreeMap<String, String> {
    let mut files = data();
    // The fixture patches what a real option patches.
    files.retain(|file, _| !file.starts_with("options/") && !file.ends_with("/options.toml"));
    files.insert(FILE.into(), option.into());
    files.insert("lang/en/options.toml".into(), TEXT.into());
    files
}

fn choose(option: &str, choice: &str) -> BTreeMap<String, String> {
    BTreeMap::from([(option.to_owned(), choice.to_owned())])
}

fn skill_points(rules: &Rules) -> Vec<bool> {
    let uneducated = find(&rules.qualities, "quality/uneducated");
    uneducated
        .effects
        .iter()
        .filter_map(|e| match e {
            Effect::Cost { skill_points, .. } => Some(*skill_points),
            _ => None,
        })
        .collect()
}

#[test]
fn every_choice_loads() {
    let rules = shipped_rules();
    for option in &rules.options {
        for choice in &option.choices {
            let choices = choose(&option.id, &choice.id);
            if let Err(e) = rules.with_choices(&choices) {
                panic!("{choices:?}: {e:#?}");
            }
        }
    }
}

#[test]
fn choice_patches_every_matching_element() {
    let rules = Rules::from_files(with_option(OPTION)).unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!(skill_points(&rules), [true, true]);

    let patched = rules
        .with_choices(&choose("option/test", "karma-only"))
        .unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!(skill_points(&patched), [false, false]);
    assert_eq!(patched.options.len(), 1);
    let raw = patched
        .with_choices(&choose("option/test", RAW))
        .unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!(skill_points(&raw), [true, true]);

    let errors = rules
        .with_choices(&choose("option/test", "nope"))
        .unwrap_err();
    assert!(errors[0].message.contains("unknown choice `nope`"));
    let errors = rules.with_choices(&choose("nope", RAW)).unwrap_err();
    assert!(errors[0].message.contains("unknown option"));
}

#[test]
fn path_matching_nothing() {
    let option = OPTION.replace("skill-points", "skill_points");
    let message = "`effects.cost.skill_points` matches nothing";
    assert_error(with_option(&option), FILE, Some("karma-only"), message);
}

#[test]
fn unknown_entry() {
    let option = OPTION.replace("\"quality/uneducated\"", "\"nope\"");
    let message = "no entry `nope` in qualities.toml";
    assert_error(with_option(&option), FILE, Some("karma-only"), message);
}

#[test]
fn raw_choice_id_reserved() {
    let option = OPTION.replace("karma-only", RAW);
    assert_error(with_option(&option), FILE, Some(RAW), "reserved");
}

#[test]
fn a_default_is_what_the_data_says() {
    let ids = |option: &RuleOption| option.ids().map(str::to_owned).collect::<Vec<_>>();
    let rules = Rules::from_files(with_option(OPTION)).unwrap();
    assert_eq!(ids(&rules.options[0]), [RAW, "karma-only"]);
    let option = OPTION.replace("karma-only", RAW);
    let option = format!("default = \"karma-only\"\n{option}");
    let rules = Arc::new(Rules::from_files(with_option(&option)).unwrap());
    assert_eq!(ids(&rules.options[0]), ["karma-only", RAW]);
    let usual = rules.playing(&choose("option/test", "karma-only")).unwrap();
    assert!(Arc::ptr_eq(&usual, &rules));
    let raw = rules.playing(&choose("option/test", RAW)).unwrap();
    assert_eq!(skill_points(&raw), [false, false]);

    let option = format!("default = \"other\"\n{OPTION}");
    assert_error(with_option(&option), FILE, None, "no choice `raw`");
}

#[test]
fn missing_choice_text() {
    let mut files = with_option(OPTION);
    files.insert(
        "lang/en/options.toml".into(),
        TEXT.replace("choices = { karma-only = \"Karma only\" }\n", ""),
    );
    let file = "lang/en/options.toml";
    assert_error(
        files,
        file,
        Some("option/test"),
        "missing choice `karma-only`",
    );
}

#[test]
fn options_setting_the_same_path() {
    let mut files = with_option(OPTION);
    let other = OPTION.replace("\"effects.cost.skill-points\" = false", "effects = []");
    files.insert("options/other.toml".into(), other);
    append(
        &mut files,
        "lang/en/options.toml",
        &TEXT.replace("option/test", "option/other"),
    );
    let message = "sets `effects` in qualities.toml quality/uneducated like option `option/test`";
    assert_error(files, "options/other.toml", None, message);
}

fn with_ruleset(choices: &str) -> BTreeMap<String, String> {
    let mut files = with_option(OPTION);
    files.insert(
        "rulesets/house.toml".into(),
        format!("choices = {{ {choices} }}\n"),
    );
    files.insert(
        "lang/en/rulesets.toml".into(),
        "[\"ruleset/house\"]\nname = \"House\"\nsource = { book = \"book/sr5\" }\n".into(),
    );
    files
}

#[test]
fn ruleset_selects_choices() {
    let rules = Rules::from_files(with_ruleset("\"option/test\" = \"karma-only\""))
        .unwrap_or_else(|e| panic!("{e:#?}"));
    let house = find(&rules.rulesets, "ruleset/house");
    assert_eq!(house.choices, choose("option/test", "karma-only"));
    Rules::from_files(with_ruleset("\"option/test\" = \"raw\""))
        .unwrap_or_else(|e| panic!("{e:#?}"));
}

#[test]
fn ruleset_with_unknown_choice() {
    let file = "rulesets/house.toml";
    let files = with_ruleset("\"option/test\" = \"nope\"");
    assert_error(
        files,
        file,
        Some("ruleset/house"),
        "unknown choice `nope` of option `option/test`",
    );
    let files = with_ruleset("nope = \"raw\"");
    assert_error(files, file, Some("ruleset/house"), "unknown option `nope`");
}

#[test]
fn ruleset_without_text() {
    let mut files = with_ruleset("\"option/test\" = \"raw\"");
    files.remove("lang/en/rulesets.toml");
    assert_error(
        files,
        "lang/en/rulesets.toml",
        Some("ruleset/house"),
        "missing text",
    );
}

#[test]
fn patching_a_ruleset() {
    let mut files = with_ruleset("\"option/test\" = \"raw\"");
    let option = OPTION.replace("\"qualities.toml\"", "\"rulesets/house.toml\"");
    files.insert(FILE.into(), option);
    let message = "patches rule file `rulesets/house.toml`";
    assert_error(files, FILE, Some("karma-only"), message);
}

#[test]
fn the_same_choices_share_a_copy_until_nobody_plays_by_it() {
    let rules = Arc::new(Rules::from_files(with_option(OPTION)).unwrap());
    let raw = rules.playing(&choose("option/test", RAW)).unwrap();
    assert!(Arc::ptr_eq(&raw, &rules));
    let one = rules.playing(&choose("option/test", "karma-only")).unwrap();
    let two = rules.playing(&choose("option/test", "karma-only")).unwrap();
    assert!(Arc::ptr_eq(&one, &two) && !Arc::ptr_eq(&one, &rules));
    assert!(Arc::ptr_eq(&one.files, &rules.files));
    assert_eq!(one.patched.keys().collect::<Vec<_>>(), ["qualities.toml"]);
    let copy = Arc::downgrade(&one);
    drop((one, two));
    assert!(copy.upgrade().is_none());
    assert!(rules.playing(&choose("option/test", "nope")).is_err());
}

#[test]
fn a_panic_while_building_a_copy_does_not_stop_the_next() {
    let rules = Arc::new(Rules::from_files(with_option(OPTION)).unwrap());
    let panicked = std::thread::scope(|s| {
        let building = s.spawn(|| {
            let _copies = rules.copies.lock();
            panic!("while building a copy");
        });
        building.join().is_err()
    });
    assert!(panicked && rules.copies.is_poisoned());
    assert!(rules.playing(&choose("option/test", "karma-only")).is_ok());
}
