use super::*;
use gpui::Global;
use gpui_component::{Theme, ThemeConfig, ThemeRegistry};
use serde::{Deserialize, Serialize};

/// What the app remembers between runs, shared by all windows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub(super) struct Settings {
    pub(super) theme: ThemeChoice,
    /// Name of the profile new characters start with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) new_characters: Option<String>,
    #[serde(rename = "profile", skip_serializing_if = "Vec::is_empty")]
    pub(super) profiles: Vec<Profile>,
}

impl Global for Settings {}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum ThemeChoice {
    #[default]
    Persona,
    /// The library's light or dark theme, whichever the system uses.
    System,
}

impl Settings {
    /// The saved settings, defaults when there are none, and what was wrong with them.
    /// A broken file is moved aside, so that the next save doesn't replace it.
    pub(super) fn load() -> (Self, Option<String>) {
        match Self::read() {
            Ok(settings) => (settings.unwrap_or_default(), None),
            Err(e) => {
                let kept = settings_path().and_then(|path| {
                    let aside = path.with_extension("broken.toml");
                    std::fs::rename(&path, &aside).ok()?;
                    Some(format!("\nThe file was kept as {}.", aside.display()))
                });
                let kept = kept.unwrap_or_default();
                let message = format!("The settings can't be read, defaults are used: {e}{kept}");
                (Self::default(), Some(message))
            }
        }
    }

    /// `None` when nothing was saved yet.
    fn read() -> Result<Option<Self>, String> {
        let Some(path) = settings_path().filter(|p| p.exists()) else {
            return Ok(None);
        };
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        toml::from_str(&text).map(Some).map_err(|e| e.to_string())
    }

    pub(super) fn profile(&self, name: &str) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.name == name)
    }

    fn save(&self) -> Result<(), String> {
        let path = settings_path().ok_or("there is no folder for settings")?;
        let text = toml::to_string(self).map_err(|e| e.to_string())?;
        path.parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, text))
            .map_err(|e| format!("{}: {e}", path.display()))
    }
}

fn settings_path() -> Option<PathBuf> {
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

/// Applies the change to every window and remembers it.
pub(super) fn change_settings(
    cx: &mut App,
    has_character: bool,
    change: impl FnOnce(&mut Settings),
) -> Result<(), String> {
    // Another running copy of the app may have saved since.
    let saved = Settings::read().ok().flatten();
    let mut settings = saved.unwrap_or_else(|| cx.global::<Settings>().clone());
    change(&mut settings);
    cx.set_global(settings.clone());
    set_menus(cx, has_character);
    apply_theme(cx);
    settings.save()
}

/// Shows the chosen theme; also called when the system switches between light and dark.
pub(super) fn apply_theme(cx: &mut App) {
    match cx.global::<Settings>().theme {
        ThemeChoice::Persona => {
            let config = Rc::new(persona_theme());
            Theme::update(cx, |theme| {
                theme.apply_config(&config);
                theme.radius = px(3.0);
            });
        }
        ThemeChoice::System => {
            // The Persona theme took the dark theme's place.
            let dark = ThemeRegistry::global(cx).default_dark_theme().clone();
            Theme::update(cx, |theme| {
                theme.dark_theme = dark;
                theme.radius = px(6.0);
            });
            Theme::sync_system_appearance(None, cx);
        }
    }
}

fn persona_theme() -> ThemeConfig {
    toml::from_str(include_str!("../assets/theme.toml")).expect("the shipped theme is valid")
}

/// The app menus, with a check mark at the current theme. Only the first window can be
/// without a character, and only while it is the only one.
pub(super) fn set_menus(cx: &mut App, has_character: bool) {
    let current = cx.global::<Settings>().theme;
    cx.set_menus([
        Menu::new("File").items([
            MenuItem::action("New", New),
            MenuItem::action("Open…", Open),
            MenuItem::separator(),
            MenuItem::action("Save", Save).disabled(!has_character),
            MenuItem::action("Save as…", SaveAs).disabled(!has_character),
            MenuItem::separator(),
            MenuItem::action("Rule profiles…", RuleProfiles),
        ]),
        Menu::new("View").items([
            MenuItem::action("Persona theme", PersonaTheme)
                .checked(current == ThemeChoice::Persona),
            MenuItem::action("Match system theme", SystemTheme)
                .checked(current == ThemeChoice::System),
        ]),
        Menu::new("Help").items([MenuItem::action("About", About)]),
    ]);
    let menus = cx.get_menus().unwrap_or_default();
    GlobalState::global_mut(cx).set_app_menus(menus);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_round_trip_and_the_theme_parses() {
        let settings = Settings {
            theme: ThemeChoice::System,
            ..Settings::default()
        };
        let text = toml::to_string(&settings).unwrap();
        assert_eq!(text, "theme = \"system\"\n");
        assert_eq!(toml::from_str::<Settings>(&text).unwrap(), settings);
        let settings = Settings {
            new_characters: Some("Table".into()),
            profiles: vec![Profile {
                name: "Table".into(),
                books: vec!["sg".into()],
                method: CreationMethod::PointBuy,
                choices: [("uncouth-points".into(), "karma-only".into())].into(),
            }],
            ..settings
        };
        let text = toml::to_string(&settings).unwrap();
        assert_eq!(toml::from_str::<Settings>(&text).unwrap(), settings);
        assert_eq!(toml::from_str::<Settings>("").unwrap(), Settings::default());

        let theme = persona_theme();
        assert!(theme.mode.is_dark());
        assert_eq!(theme.colors.background.as_deref(), Some("#0f151b"));
    }
}
