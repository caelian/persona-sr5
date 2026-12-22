use super::*;
use gpui::Global;
use gpui_component::{Theme, ThemeConfig, ThemeRegistry};
use serde::{Deserialize, Serialize};

/// What the app remembers between runs, shared by all windows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Settings {
    pub(super) theme: ThemeChoice,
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
    /// The saved settings; defaults when there are none or they can't be read.
    pub(super) fn load() -> Self {
        settings_path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }

    fn save(&self) -> Result<(), String> {
        let path = settings_path().ok_or("no APPDATA folder")?;
        let text = toml::to_string(self).map_err(|e| e.to_string())?;
        path.parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, text))
            .map_err(|e| format!("{}: {e}", path.display()))
    }
}

fn settings_path() -> Option<PathBuf> {
    // shortcut: Windows only, elsewhere settings last one run; add the platform's folder when porting.
    let folder = PathBuf::from(std::env::var_os("APPDATA")?);
    Some(folder.join("Persona SR5").join("settings.toml"))
}

/// Applies the choice to every window and remembers it.
pub(super) fn choose_theme(theme: ThemeChoice, cx: &mut App) -> Result<(), String> {
    let settings = Settings { theme };
    cx.set_global(settings);
    set_menus(cx);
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

/// The app menus, with a check mark at the current theme.
pub(super) fn set_menus(cx: &mut App) {
    let current = cx.global::<Settings>().theme;
    cx.set_menus([
        Menu::new("File").items([
            MenuItem::action("New", New),
            MenuItem::action("Open...", Open),
            MenuItem::action("Save", Save),
            MenuItem::action("Save As...", SaveAs),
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
        };
        let text = toml::to_string(&settings).unwrap();
        assert_eq!(text, "theme = \"system\"\n");
        assert_eq!(toml::from_str::<Settings>(&text).unwrap(), settings);
        assert_eq!(toml::from_str::<Settings>("").unwrap(), Settings::default());

        let theme = persona_theme();
        assert!(theme.mode.is_dark());
        assert_eq!(theme.colors.background.as_deref(), Some("#0f151b"));
    }
}
