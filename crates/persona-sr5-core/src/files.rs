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
mod tests;
