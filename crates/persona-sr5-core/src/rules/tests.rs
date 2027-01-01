use super::*;
use crate::character::{KnowledgeKind, Level};
use std::collections::BTreeSet;
use std::path::Path;

mod creation;
mod data;
mod effect;
mod load;
mod options;

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");

pub(crate) fn shipped_rules() -> Rules {
    Rules::load(Path::new(DATA)).unwrap_or_else(|e| panic!("{e:#?}"))
}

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

/// Adds power `nah` with `fields` and asserts loading fails with `message` there.
#[track_caller]
fn assert_power_error(fields: &str, message: &str) {
    let mut files = data();
    append(
        &mut files,
        "adept-powers.toml",
        &format!("[[adept-power]]\nid = \"adept-power/nah\"\n{fields}\n"),
    );
    append(
        &mut files,
        "lang/en/adept-powers.toml",
        "[\"adept-power/nah\"]\nname = \"Nah\"\nsource = { book = \"book/sr5\" }\n",
    );
    assert_error(files, "adept-powers.toml", Some("adept-power/nah"), message);
}

#[track_caller]
fn find<'a, T: HasId>(entries: &'a [T], id: &str) -> &'a T {
    entries
        .iter()
        .find(|e| e.id() == id)
        .unwrap_or_else(|| panic!("no `{id}`"))
}

const QUALITY: &str = "\n[[quality]]\nid = \"quality/x\"\nkind = \"positive\"\n";
