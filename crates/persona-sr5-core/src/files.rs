//! Writing the user's files without putting what they had at risk.

use std::fs::{File, OpenOptions};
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
    let (new, mut file) = create_beside(&path, private)?;
    let written = file.write_all(text.as_ref()).and_then(|()| file.sync_all());
    drop(file);
    let replaced = written.and_then(|()| std::fs::rename(&new, &path));
    if replaced.is_err() {
        std::fs::remove_file(&new).ok();
    }
    replaced
}

/// A new file beside `path`. One that is there already may be the user's, or that of another
/// running copy of the app.
fn create_beside(path: &Path, private: bool) -> Result<(PathBuf, File)> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    // On Windows the folder sees to it.
    #[cfg(unix)]
    if private {
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    }
    #[cfg(not(unix))]
    let _ = private;
    let mut ending = String::from(".new");
    let mut tried = 1;
    loop {
        let mut new = path.as_os_str().to_owned();
        new.push(&ending);
        match options.open(&new) {
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                tried += 1;
                ending = format!(".new-{tried}");
            }
            opened => return opened.map(|file| (new.into(), file)),
        }
    }
}

#[cfg(test)]
mod tests;
