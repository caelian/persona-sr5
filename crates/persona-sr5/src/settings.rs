use super::*;
use std::io::Write;

use gpui::Global;
use gpui_component::{Theme, ThemeConfig, ThemeRegistry};
use serde::{Deserialize, Serialize};

/// What the app remembers between runs, shared by all windows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub(super) struct Settings {
    pub(super) theme: ThemeChoice,
    #[serde(skip_serializing_if = "is_default")]
    pub(super) agents: AgentAccess,
    #[serde(flatten)]
    pub(super) profiles: Profiles,
}

impl Global for Settings {}

fn is_default(access: &AgentAccess) -> bool {
    *access == AgentAccess::default()
}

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
        match read_settings() {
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

    fn save(&self) -> Result<(), String> {
        let path = settings_path().ok_or("there is no folder for settings")?;
        let text = toml::to_string(self).map_err(|e| e.to_string())?;
        path.parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| write_private(&path, &text))
            .map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// Writes a file that only its user can read: it has the agents' token. Whoever reads it
/// meanwhile gets the old one, not half of the new one.
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    let new = path.with_extension("new.toml");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    // On Windows the folder sees to it.
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(&new)?.write_all(text.as_bytes())?;
    std::fs::rename(new, path)
}

/// Applies the change to every window and remembers it.
pub(super) fn change_settings(
    cx: &mut App,
    has_character: bool,
    change: impl FnOnce(&mut Settings),
) -> Result<(), String> {
    // Another running copy of the app may have saved since.
    let saved = read_settings().ok().flatten();
    let mut settings = saved.unwrap_or_else(|| cx.global::<Settings>().clone());
    change(&mut settings);
    cx.set_global(settings.clone());
    set_menus(cx, has_character);
    apply_theme(cx);
    apply_agents(cx);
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
            MenuItem::action("AI agents…", AiAgents),
        ]),
        Menu::new("Edit").items([
            MenuItem::action("Undo", Undo).disabled(!has_character),
            MenuItem::action("Redo", Redo).disabled(!has_character),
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
            profiles: Profiles {
                new_characters: Some("Table".into()),
                list: vec![Profile {
                    name: "Table".into(),
                    books: vec!["sg".into()],
                    method: CreationMethod::PointBuy,
                    choices: [("uncouth-points".into(), "karma-only".into())].into(),
                }],
            },
            agents: AgentAccess {
                on: true,
                token: "secret".into(),
            },
            ..settings
        };
        let text = toml::to_string(&settings).unwrap();
        assert_eq!(toml::from_str::<Settings>(&text).unwrap(), settings);
        // Other programs read only the profiles.
        assert_eq!(
            toml::from_str::<Profiles>(&text).unwrap(),
            settings.profiles
        );
        assert_eq!(toml::from_str::<Settings>("").unwrap(), Settings::default());

        let theme = persona_theme();
        assert!(theme.mode.is_dark());
        assert_eq!(theme.colors.background.as_deref(), Some("#0f151b"));
    }
}
