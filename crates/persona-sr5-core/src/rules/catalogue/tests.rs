use super::*;

#[test]
fn a_build_in_target_finds_the_repository_data() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2);
    let root = root.unwrap();
    let exe = root.join("target/release/persona-sr5.exe");
    assert_eq!(data_of(&exe), root.join("data"));
}

#[test]
fn a_shipped_program_looks_only_beside_itself() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2);
    let folder = root.unwrap().join("shipped");
    assert_eq!(
        data_of(&folder.join("persona-sr5.exe")),
        folder.join("data")
    );
}

#[test]
fn every_category_has_entries_that_follow_the_options() {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    let rules = Rules::load(data.as_ref()).unwrap();
    for category in rules.categories() {
        assert!(!rules.entries(category).is_empty(), "{category}");
    }
    assert_eq!(rules.entries("skills").len(), rules.skills.len());
    assert_eq!(rules.entries("options").len(), rules.options.len());
    assert!(rules.entries("no").is_empty());

    let option = &rules.options[0];
    let choices = BTreeMap::from([(option.id.clone(), option.choices[0].id.clone())]);
    let changed = rules.with_choices(&choices).unwrap();
    let differs = |c: &&str| rules.entries(c) != changed.entries(c);
    assert_eq!(rules.categories().iter().filter(|c| differs(c)).count(), 1);
}
