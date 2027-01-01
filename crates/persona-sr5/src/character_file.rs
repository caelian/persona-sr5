//! Reading and writing the files of characters, and what their names may be.

use super::*;

/// What saving does.
#[derive(Debug, PartialEq)]
pub(super) enum SaveTarget {
    Write(PathBuf),
    /// Someone else changed the file: the player decides.
    Ask(PathBuf),
}

/// Without a `chosen` path the character's own file; `None` when it has none either.
pub(super) fn save_target(chosen: Option<PathBuf>, own: Option<&KnownFile>) -> Option<SaveTarget> {
    if let Some(path) = chosen {
        return Some(SaveTarget::Write(path));
    }
    let own = own?;
    let path = own.path.clone();
    // What can't be read can't be told to be the same.
    Some(match own.changed().unwrap_or(true) {
        true => SaveTarget::Ask(path),
        false => SaveTarget::Write(path),
    })
}

pub(super) fn write_character(character: &Character, path: PathBuf) -> Result<KnownFile, String> {
    let failed = |e| tr!("Couldn't save {file}: {e}", file = file_name(&path), e);
    let text = character.to_toml().map_err(|e| failed(e.to_string()))?;
    replace_file(&path, &text, false).map_err(|e| failed(e.to_string()))?;
    Ok(KnownFile { path, text })
}

pub(super) fn read_character(
    path: PathBuf,
    rules: Option<&Rules>,
) -> Result<(KnownFile, Character), String> {
    let failed = |e| tr!("Couldn't open {file}: {e}", file = file_name(&path), e);
    let text = std::fs::read_to_string(&path).map_err(|e| failed(e.to_string()))?;
    let mut character = Character::parse(&text).map_err(failed)?;
    if let Some(rules) = rules {
        character.update_choices(rules);
        character.settle_groups(rules);
    }
    Ok((KnownFile { path, text }, character))
}

pub(super) fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

/// The path, with the `ending` if it was left out.
pub(super) fn with_ending(path: PathBuf, ending: &str) -> PathBuf {
    if file_name(&path).to_lowercase().ends_with(ending) {
        return path;
    }
    let mut path = path.into_os_string();
    path.push(ending);
    path.into()
}

/// A file named after a character, without what Windows takes in no name.
pub(super) fn file_named(name: &str, ending: &str) -> PathBuf {
    let refused = |c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c);
    format!("{}{ending}", name.replace(refused, "-")).into()
}

#[cfg(test)]
mod tests;
