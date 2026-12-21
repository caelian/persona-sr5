use super::*;

const FILE: &str = "options/test.toml";

/// Uneducated has two `cost` effects; the path reaches both.
const OPTION: &str = r#"
[[choice]]
id = "karma-only"

[[choice.patch]]
file = "qualities.toml"
id = "uneducated"
set = { "effects.cost.skill-points" = false }
"#;

const TEXT: &str = r#"
[test]
name = "Test"
source = { book = "sr5" }
choices = { karma-only = "Karma only" }
"#;

fn with_option(option: &str) -> BTreeMap<String, String> {
    let mut files = data();
    files.insert(FILE.into(), option.into());
    files.insert("lang/en/options.toml".into(), TEXT.into());
    files
}

fn choose(option: &str, choice: &str) -> BTreeMap<String, String> {
    BTreeMap::from([(option.to_owned(), choice.to_owned())])
}

fn skill_points(rules: &Rules) -> Vec<bool> {
    let uneducated = find(&rules.qualities, "uneducated");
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
    let rules = Rules::load(Path::new(DATA)).unwrap_or_else(|e| panic!("{e:#?}"));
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
        .with_choices(&choose("test", "karma-only"))
        .unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!(skill_points(&patched), [false, false]);
    assert_eq!(patched.options.len(), 1);
    let raw = patched
        .with_choices(&choose("test", RAW))
        .unwrap_or_else(|e| panic!("{e:#?}"));
    assert_eq!(skill_points(&raw), [true, true]);

    let errors = rules.with_choices(&choose("test", "nope")).unwrap_err();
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
    let option = OPTION.replace("\"uneducated\"", "\"nope\"");
    let message = "no entry `nope` in qualities.toml";
    assert_error(with_option(&option), FILE, Some("karma-only"), message);
}

#[test]
fn raw_choice_id_reserved() {
    let option = OPTION.replace("karma-only", RAW);
    assert_error(with_option(&option), FILE, Some(RAW), "reserved");
}

#[test]
fn missing_choice_text() {
    let mut files = with_option(OPTION);
    files.insert(
        "lang/en/options.toml".into(),
        TEXT.replace("choices = { karma-only = \"Karma only\" }\n", ""),
    );
    let file = "lang/en/options.toml";
    assert_error(files, file, Some("test"), "missing choice `karma-only`");
}

#[test]
fn options_setting_the_same_path() {
    let mut files = with_option(OPTION);
    let other = OPTION.replace("\"effects.cost.skill-points\" = false", "effects = []");
    files.insert("options/other.toml".into(), other);
    append(
        &mut files,
        "lang/en/options.toml",
        &TEXT.replace("[test]", "[other]"),
    );
    let message = "sets `effects` in qualities.toml uneducated like option `test`";
    assert_error(files, "options/other.toml", None, message);
}
