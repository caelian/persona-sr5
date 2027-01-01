//! The rule profiles, kept in the app's settings file so that every program that builds
//! characters plays by the same ones.

use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::character::Profile;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Profiles {
    /// Name of the profile new characters start with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_characters: Option<String>,
    #[serde(rename = "profile", skip_serializing_if = "Vec::is_empty")]
    pub list: Vec<Profile>,
}

impl Profiles {
    /// The saved profiles; none when nothing was saved yet.
    pub fn load() -> Result<Self, String> {
        Ok(read_settings(settings_path().as_deref())?.unwrap_or_default())
    }

    pub fn get(&self, name: &str) -> Option<&Profile> {
        self.list.iter().find(|p| p.name == name)
    }

    /// The profile a new character starts with.
    pub fn starting(&self) -> Option<&Profile> {
        self.get(self.new_characters.as_ref()?)
    }

    /// The followed profile where it says something else than the character's copy.
    pub fn changed(&self, copy: &Profile) -> Option<&Profile> {
        self.get(&copy.name).filter(|current| *current != copy)
    }

    /// Adds an empty profile, unless there is one with the name.
    pub fn add(&mut self, name: &str) {
        if self.get(name).is_none() {
            self.list.push(Profile {
                name: name.to_owned(),
                ..Profile::default()
            });
        }
    }

    /// New characters no longer start with it either.
    pub fn remove(&mut self, name: &str) {
        self.list.retain(|p| p.name != name);
        self.new_characters.take_if(|n| n == name);
    }

    /// Changes the profile with the name, if it is still there.
    pub fn edit(&mut self, name: &str, change: impl FnOnce(&mut Profile)) {
        if let Some(profile) = self.list.iter_mut().find(|p| p.name == name) {
            change(profile);
        }
    }
}

/// The settings in the file, or the part of them `T` has; `None` when nothing was saved yet.
pub fn read_settings<T: DeserializeOwned>(path: Option<&Path>) -> Result<Option<T>, String> {
    let Some(path) = path.filter(|p| p.exists()) else {
        return Ok(None);
    };
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    toml::from_str(&text).map(Some).map_err(|e| e.to_string())
}

pub fn settings_path() -> Option<PathBuf> {
    Some(config_folder()?.join("Persona SR5").join("settings.toml"))
}

/// Where the platform keeps the settings of the user's apps.
fn config_folder() -> Option<PathBuf> {
    let folder = |name| {
        let path = PathBuf::from(std::env::var_os(name)?);
        path.is_absolute().then_some(path)
    };
    if cfg!(windows) {
        folder("APPDATA")
    } else if cfg!(target_os = "macos") {
        Some(folder("HOME")?.join("Library/Application Support"))
    } else {
        folder("XDG_CONFIG_HOME").or_else(|| Some(folder("HOME")?.join(".config")))
    }
}

#[cfg(test)]
mod tests;
