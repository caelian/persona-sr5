//! Writing the user's files without putting what they had at risk.

use std::fs::OpenOptions;
use std::io::{ErrorKind, Result, Write};
use std::path::{Path, PathBuf};

/// A file with what was in it when it was last read or written here.
#[derive(Debug, Clone)]
pub struct KnownFile {
    pub path: PathBuf,
    pub text: String,
}

impl KnownFile {
    /// Whether someone else has written it since. One that is gone has nothing to lose.
    pub fn changed(&self) -> Result<bool> {
        match std::fs::read(&self.path) {
            Ok(now) => Ok(now != self.text.as_bytes()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    }
}

/// Writes the file whole or not at all: when it fails, and for whoever reads it meanwhile,
/// it still has the old content. With `private` only its user can read it.
pub fn replace_file(path: &Path, text: impl AsRef<[u8]>, private: bool) -> Result<()> {
    // A link stays one: the file it leads to is replaced.
    let path = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    let mut new = path.clone().into_os_string();
    new.push(".new");
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    // On Windows the folder sees to it.
    #[cfg(unix)]
    if private {
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    }
    #[cfg(not(unix))]
    let _ = private;
    let written = options.open(&new).and_then(|mut file| {
        file.write_all(text.as_ref())?;
        file.sync_all()
    });
    let replaced = written.and_then(|()| std::fs::rename(&new, &path));
    if replaced.is_err() {
        std::fs::remove_file(&new).ok();
    }
    replaced
}

#[cfg(test)]
mod tests {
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
}
