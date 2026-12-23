use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use toml::{Table, Value};

use super::*;

/// The data entries as authored, for readers who want all of one, and where they are.
impl Rules {
    /// The kinds of entries there are, named like their data file or folder.
    pub fn categories(&self) -> BTreeSet<&str> {
        let names = self.files.keys().filter(|f| !f.starts_with("lang/"));
        names
            .map(|f| f.split(['/', '.']).next().unwrap_or(f))
            .collect()
    }

    /// Id and values of every entry in a category, with the options played by applied.
    /// A category with a folder has one entry per file.
    pub fn entries(&self, category: &str) -> Vec<(String, Table)> {
        // The load check vouches for the files.
        let read = |text: &String| toml::from_str::<Table>(text).unwrap_or_default();
        if let Some(text) = self.file(&format!("{category}.toml")) {
            let lists = read(text).into_iter().filter_map(|(_, list)| match list {
                Value::Array(entries) => Some(entries),
                _ => None,
            });
            return lists
                .flatten()
                .filter_map(|entry| match entry {
                    Value::Table(mut entry) => match entry.remove("id")? {
                        Value::String(id) => Some((id, entry)),
                        _ => None,
                    },
                    _ => None,
                })
                .collect();
        }
        let folder = format!("{category}/");
        let files = self.files.keys();
        files
            .filter_map(|file| {
                let id = file.strip_prefix(&folder)?.strip_suffix(".toml")?;
                Some((id.to_owned(), read(self.file(file)?)))
            })
            .collect()
    }

    /// The text of a data file, with the options played by applied.
    fn file(&self, name: &str) -> Option<&String> {
        self.patched.get(name).or_else(|| self.files.get(name))
    }
}

/// The rules folder of a shipped program or, for one in `target`, of the repository.
pub fn data_dir() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    // Without one, loading names the place it belongs.
    find_data(&exe).unwrap_or_else(|| exe.with_file_name("data"))
}

/// The nearest `data` folder with rules in it, beside the exe or further up.
// shortcut: the search upwards is for builds in `target`; distribution builds must only look in their own place, change it with packaging.
fn find_data(exe: &Path) -> Option<PathBuf> {
    exe.ancestors()
        .skip(1)
        .map(|folder| folder.join("data"))
        .find(|data| data.join("books.toml").is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_in_target_finds_the_repository_data() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2);
        let root = root.unwrap();
        let exe = root.join("target/release/persona-sr5.exe");
        assert_eq!(find_data(&exe), Some(root.join("data")));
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
}
