use super::*;

#[test]
fn a_full_log_makes_room_and_is_kept_once() {
    let folder = std::env::temp_dir().join(format!("persona-log-{}", std::process::id()));
    let path = folder.join("persona.log");
    for entry in ["one\n", "two\n", "three\n", "four\n", "five\n"] {
        append(&path, entry, 8).unwrap();
    }
    let read = |name| std::fs::read_to_string(folder.join(name)).unwrap();
    let (now, before) = (read("persona.log"), read("persona.old.log"));
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!((before.as_str(), now.as_str()), ("three\nfour\n", "five\n"));
}
