//! What went wrong, kept in a file beside the settings: an installed app has no console to show it.

use std::fs::File;
use std::io::{Result, Write};
use std::panic;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use log::{LevelFilter, Log, Metadata, Record, error};
use persona_sr5_core::profiles::settings_path;

/// A full file takes the place of the one before, so there are never more than two.
const FULL: u64 = 1024 * 1024;

struct LogFile(Option<PathBuf>);

/// Writes down panics, and the warnings and errors of the app and its libraries, from here on.
pub fn start() {
    let path = settings_path().map(|path| path.with_file_name("persona.log"));
    if log::set_boxed_logger(Box::new(LogFile(path))).is_ok() {
        log::set_max_level(LevelFilter::Warn);
    }
    let usual = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        error!("{info}");
        usual(info);
    }));
}

impl Log for LogFile {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= LevelFilter::Warn
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let (now, version) = (Timestamp::now(), env!("CARGO_PKG_VERSION"));
        let (level, target, text) = (record.level(), record.target(), record.args());
        let entry = format!("{now:.0} {version} {level} {target}: {text}\n");
        // There is nowhere left to report a failure to.
        std::io::stderr().write_all(entry.as_bytes()).ok();
        if let Some(path) = &self.0 {
            append(path, &entry, FULL).ok();
        }
    }

    fn flush(&self) {}
}

/// In one write, as another running copy of the app may be adding its own.
fn append(path: &Path, entry: &str, full: u64) -> Result<()> {
    if path.metadata().is_ok_and(|file| file.len() >= full) {
        // Another program may have it open; better a log that is too long than a lost entry.
        std::fs::rename(path, path.with_extension("old.log")).ok();
    }
    path.parent().map_or(Ok(()), std::fs::create_dir_all)?;
    let mut file = File::options().create(true).append(true).open(path)?;
    file.write_all(entry.as_bytes())
}

#[cfg(test)]
mod tests {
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
}
