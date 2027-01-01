use super::*;

#[test]
fn a_change_by_someone_else_is_noticed() {
    let name = format!("persona-known-{}.psr5", std::process::id());
    let path = std::env::temp_dir().join(name);
    let text = "mine".to_owned();
    let known = KnownFile { path, text };
    assert!(!known.changed().unwrap());
    replace_file(&known.path, "mine", false).unwrap();
    assert!(!known.changed().unwrap());
    replace_file(&known.path, "theirs", false).unwrap();
    assert!(known.changed().unwrap());
    std::fs::remove_file(&known.path).unwrap();
}

#[test]
fn a_file_is_replaced_whole_or_stays() {
    let folder = std::env::temp_dir().join(format!("persona-files-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("a.psr5");
    for text in ["a longer text", "short"] {
        replace_file(&path, text, false).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    }
    // The new text has no place to go.
    let blocked = folder.join("a.psr5.new");
    std::fs::create_dir(&blocked).unwrap();
    assert!(replace_file(&path, "lost", false).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "short");
    std::fs::remove_dir(&blocked).unwrap();
    // Nor can a folder be replaced; nothing is left lying about.
    let inner = folder.join("inner");
    std::fs::create_dir(&inner).unwrap();
    assert!(replace_file(&inner, "lost", false).is_err());
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2);
    std::fs::remove_dir_all(&folder).unwrap();
}
