use super::*;

#[test]
fn profiles_are_read_from_the_settings() {
    let name = format!("persona-profiles-{}.toml", std::process::id());
    let path = std::env::temp_dir().join(name);
    let read = |path| read_settings::<Profiles>(path);
    assert_eq!(read(None), Ok(None));
    assert_eq!(read(Some(&path)), Ok(None));
    std::fs::write(&path, "theme = \"system\"\n[[profile]]\nname = \"Table\"").unwrap();
    let profiles = read(Some(&path)).unwrap().unwrap();
    assert!(profiles.get("Table").is_some());
    std::fs::write(&path, "profile = ").unwrap();
    assert!(read(Some(&path)).is_err());
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn profiles_are_added_changed_and_removed() {
    let mut profiles = Profiles::default();
    profiles.add("Table");
    profiles.add("Con");
    profiles.edit("Table", |p| p.books.push("book/sg".into()));
    // Neither empties nor doubles the one there is.
    profiles.add("Table");
    assert_eq!(profiles.list.len(), 2);
    assert_eq!(profiles.get("Table").unwrap().books, ["book/sg"]);
    // It may be gone by then.
    profiles.edit("Gone", |_| panic!("there is no such profile"));

    profiles.new_characters = Some("Table".into());
    profiles.remove("Con");
    assert_eq!(profiles.starting().unwrap().name, "Table");
    profiles.remove("Table");
    assert_eq!(profiles, Profiles::default());
}
