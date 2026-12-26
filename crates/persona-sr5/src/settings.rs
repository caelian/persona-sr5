use super::*;

use gpui::Global;
use gpui_component::{Theme, ThemeConfig, ThemeRegistry, radio::RadioGroup};
use serde::{Deserialize, Serialize};

/// What the app remembers between runs, shared by all windows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub(super) struct Settings {
    pub(super) theme: ThemeChoice,
    /// What play sheets are printed on.
    pub(super) paper: Paper,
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
            // It has the agents' token.
            .and_then(|()| replace_file(&path, &text, true))
            .map_err(|e| format!("{}: {e}", path.display()))
    }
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

impl Persona {
    pub(super) fn settings_dialog(
        &mut self,
        _: &OpenSettings,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The menus stay usable under a dialog.
        if window.has_active_dialog(cx) {
            return;
        }
        let entity = cx.entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let paper = entity.update(cx, |_, cx| paper_setting(cx));
            dialog.w(px(420.0)).title("Settings").child(paper)
        });
    }
}

fn paper_setting(cx: &mut Context<Persona>) -> Div {
    let current = cx.global::<Settings>().paper;
    let sizes = RadioGroup::horizontal("paper")
        .children(Paper::ALL.map(|paper| format!("{paper:?}")))
        .selected_index(Paper::ALL.iter().position(|paper| *paper == current))
        .on_click(cx.listener(|this, chosen: &usize, window, cx| {
            this.change_settings(window, cx, |s| s.paper = Paper::ALL[*chosen]);
            window.refresh();
        }));
    field("Play sheet paper", sizes, cx)
}

fn persona_theme() -> ThemeConfig {
    toml::from_str(include_str!("../assets/theme.toml")).expect("the shipped theme is valid")
}

/// The app menus, with a check mark at the current theme. Only a window that is the
/// only one can be without a character.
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
            MenuItem::action("Print to PDF…", Print).disabled(!has_character),
            MenuItem::separator(),
            MenuItem::action("Rule profiles…", RuleProfiles),
            MenuItem::action("AI agents…", AiAgents),
            MenuItem::action("Settings…", OpenSettings),
            MenuItem::separator(),
            MenuItem::action("Close", Close).disabled(!has_character),
        ]),
        Menu::new("Edit").items([
            MenuItem::action("Undo", Undo).disabled(!has_character),
            MenuItem::action("Redo", Redo).disabled(!has_character),
        ]),
        Menu::new("View").items([
            MenuItem::action("Next tab", NextTab).disabled(!has_character),
            MenuItem::action("Previous tab", PreviousTab).disabled(!has_character),
            MenuItem::separator(),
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
            paper: Paper::Letter,
            ..Settings::default()
        };
        let text = toml::to_string(&settings).unwrap();
        assert_eq!(text, "theme = \"system\"\npaper = \"letter\"\n");
        assert_eq!(toml::from_str::<Settings>(&text).unwrap(), settings);
        let settings = Settings {
            profiles: Profiles {
                new_characters: Some("Table".into()),
                list: vec![Profile {
                    name: "Table".into(),
                    books: vec!["book/sg".into()],
                    method: CreationMethod::PointBuy,
                    choices: [("option/uncouth-points".into(), "karma-only".into())].into(),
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
