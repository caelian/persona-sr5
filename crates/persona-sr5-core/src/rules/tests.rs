use super::*;
use crate::character::Level;
use std::path::Path;

mod creation;
mod data;
mod effect;
mod load;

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

const QUALITY: &str = "\n[[quality]]\nid = \"x\"\nkind = \"positive\"\n";
