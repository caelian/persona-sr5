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
        let files = self.files.keys();
        files
            .filter_map(|file| {
                let id = rule_id(category, file)?;
                Some((id, read(self.file(file)?)))
            })
            .collect()
    }

    /// The text of a data file, with the options played by applied.
    fn file(&self, name: &str) -> Option<&String> {
        self.patched.get(name).or_else(|| self.files.get(name))
    }
}

/// The rules folder: `data` beside the program or, for a build in `target`, that of the repository.
pub fn data_dir() -> PathBuf {
    data_of(&std::env::current_exe().unwrap_or_default())
}

fn data_of(exe: &Path) -> PathBuf {
    let beside = exe.with_file_name("data");
    let target = exe.ancestors().find(|folder| folder.ends_with("target"));
    match target {
        Some(target) if !beside.is_dir() => target.with_file_name("data"),
        _ => beside,
    }
}

#[cfg(test)]
mod tests;
