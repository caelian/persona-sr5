use super::*;

#[test]
fn a_file_gets_a_name_that_windows_takes() {
    let named = |name| file_named(name, ".psr5").display().to_string();
    assert_eq!(named("AC/DC"), "AC-DC.psr5");
    assert_eq!(named("Zoë \"Z\" 2.0"), "Zoë -Z- 2.0.psr5");
    let ended = |path: &str| with_ending(path.into(), ".psr5").display().to_string();
    assert_eq!(ended("Hero"), "Hero.psr5");
    assert_eq!(ended("Hero 2.0"), "Hero 2.0.psr5");
    assert_eq!(ended("Hero.PSR5"), "Hero.PSR5");
}

#[test]
fn a_character_is_read_as_it_was_written() {
    let folder = std::env::temp_dir().join(format!("persona-file-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("a.psr5");
    let (rules, character) = rules_and_human();
    let written = write_character(&character, path.clone()).unwrap();
    let (file, read) = read_character(path.clone(), Some(&rules)).unwrap();
    assert_eq!((&file.path, &file.text), (&written.path, &written.text));
    assert_eq!(read, character);

    // Neither a failed save nor a broken file goes by without a word.
    let missing = folder.join("missing").join("b.psr5");
    let told = write_character(&character, missing.clone()).unwrap_err();
    assert!(told.contains("b.psr5"));
    assert!(read_character(missing, None).is_err());
    std::fs::write(&path, "name = ").unwrap();
    let told = read_character(path, None).unwrap_err();
    assert!(told.contains("a.psr5"));
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_read_character_has_its_groups_settled() {
    let name = format!("persona-groups-{}.psr5", std::process::id());
    let path = std::env::temp_dir().join(name);
    let (rules, mut character) = rules_and_human();
    let group = &rules.skill_groups[0].id;
    let members = rules.members(group).map(|s| SkillPick {
        id: s.id.clone(),
        rating: 2,
        ..SkillPick::default()
    });
    character.skills = members.collect();
    write_character(&character, path.clone()).unwrap();
    let (_, read) = read_character(path.clone(), Some(&rules)).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(read.skill_groups.get(group), Some(&2));
    assert!(read.skills.is_empty());
}

#[test]
fn saving_asks_before_it_replaces_what_someone_else_wrote() {
    let name = format!("persona-target-{}.psr5", std::process::id());
    let path = std::env::temp_dir().join(name);
    let (_, character) = rules_and_human();
    let own = write_character(&character, path.clone()).unwrap();
    let write = || Some(SaveTarget::Write(path.clone()));
    assert_eq!(save_target(None, Some(&own)), write());
    std::fs::write(&path, "theirs").unwrap();
    let ask = Some(SaveTarget::Ask(path.clone()));
    assert_eq!(save_target(None, Some(&own)), ask);
    // The file dialog has asked already.
    assert_eq!(save_target(Some(path.clone()), Some(&own)), write());
    std::fs::remove_file(&path).unwrap();
    // One that is gone is written again.
    assert_eq!(save_target(None, Some(&own)), write());
    assert_eq!(save_target(None, None), None);
}
