use super::*;

use gpui::Global;
use gpui_component::{Theme, ThemeConfig, ThemeRegistry, radio::RadioGroup};
use serde::{Deserialize, Serialize};

/// What the app remembers between runs, shared by all windows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub(super) struct Settings {
    pub(super) theme: ThemeChoice,
    /// None follows the system.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) language: Option<Language>,
    /// What play sheets are printed on.
    pub(super) paper: Paper,
    pub(super) look: Look,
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
                let kept = settings_path().and_then(|path| keep_aside(&path));
                let kept = kept.unwrap_or_default();
                let message = tr!(
                    "The settings can't be read, defaults are used: {e}{kept}",
                    e,
                    kept
                );
                (Self::default(), Some(message))
            }
        }
    }

    fn save(&self) -> Result<(), String> {
        let path = settings_path().ok_or(tr!("there is no folder for settings"))?;
        let text = toml::to_string(self).map_err(|e| e.to_string())?;
        path.parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            // It has the agents' token.
            .and_then(|()| replace_file(&path, &text, true))
            .map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// Moves a broken file out of the way of the next save, and tells where to.
fn keep_aside(path: &Path) -> Option<String> {
    let aside = path.with_extension("broken.toml");
    std::fs::rename(path, &aside).ok()?;
    let kept = tr!("The file was kept as {path}.", path = aside.display());
    Some(format!("\n{kept}"))
}

/// Applies the change to every window and remembers it. Returns what was wrong with the file,
/// if it was written anew.
pub(super) fn change_settings(
    cx: &mut App,
    has_character: bool,
    change: impl FnOnce(&mut Settings),
) -> Result<Option<String>, String> {
    // Another running copy of the app may have saved since.
    let (saved, broken) = match read_settings() {
        Ok(saved) => (saved, None),
        Err(e) => (None, Some(e)),
    };
    let mut settings = saved.unwrap_or_else(|| cx.global::<Settings>().clone());
    change(&mut settings);
    cx.set_global(settings.clone());
    apply_language(cx);
    set_menus(cx, has_character);
    apply_theme(cx);
    apply_agents(cx);
    let problem = match broken {
        None => None,
        Some(e) => {
            // What can't be kept isn't replaced either.
            let kept = settings_path().and_then(|path| keep_aside(&path));
            let kept = kept.ok_or_else(|| e.clone())?;
            Some(tr!(
                "The settings file couldn't be read and was written anew: {e}{kept}",
                e,
                kept
            ))
        }
    };
    settings.save().map(|()| problem)
}

/// Texts are looked up as they are shown, on the thread that shows the windows.
pub(super) fn apply_language(cx: &mut App) {
    let chosen = cx.global::<Settings>().language;
    let language = chosen.unwrap_or_else(system_language);
    if language != Language::in_use() {
        language.use_here();
        cx.refresh_windows();
    }
}

fn system_language() -> Language {
    let locale = sys_locale::get_locale();
    Language::of_locale(&locale.unwrap_or_default())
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
            let settings = entity.update(cx, |_, cx| {
                let settings = div().v_flex().gap_3();
                settings
                    .child(language_setting(cx))
                    .child(paper_setting(cx))
                    .child(look_setting(cx))
            });
            dialog.w(px(480.0)).title(tr!("Settings")).child(settings)
        });
    }
}

fn language_setting(cx: &mut Context<Persona>) -> Div {
    let choices = [(None, tr!("System").into())];
    let languages = Language::ALL.map(|l| (Some(l), l.name().into()));
    let current = cx.global::<Settings>().language;
    let choose = cx.listener(|this, chosen: &Option<Language>, window, cx| {
        this.change_settings(window, cx, |s| s.language = *chosen);
    });
    let choices = choices.into_iter().chain(languages).collect();
    field(
        tr!("Language"),
        radio_row("language", choices, current, choose),
        cx,
    )
}

fn paper_setting(cx: &mut Context<Persona>) -> Div {
    let current = cx.global::<Settings>().paper;
    let choose = cx.listener(|this, chosen: &Paper, window, cx| {
        this.change_settings(window, cx, |s| s.paper = *chosen);
    });
    let sizes = radio_row("paper", Paper::choices(), current, choose);
    field(tr!("Play sheet paper"), sizes, cx)
}

fn look_setting(cx: &mut Context<Persona>) -> Div {
    let current = cx.global::<Settings>().look;
    let choose = cx.listener(|this, chosen: &Look, window, cx| {
        this.change_settings(window, cx, |s| s.look = *chosen);
    });
    let looks = radio_row("look", Look::choices(), current, choose);
    field(tr!("Play sheet look"), looks, cx)
}

/// The choices by name with the current one marked.
pub(super) fn radio_row<T: Copy + PartialEq + 'static>(
    id: impl Into<ElementId>,
    choices: Vec<(T, SharedString)>,
    current: T,
    choose: impl Fn(&T, &mut Window, &mut App) + 'static,
) -> RadioGroup {
    RadioGroup::horizontal(id)
        .children(choices.iter().map(|(_, name)| name.clone()))
        .selected_index(choices.iter().position(|(choice, _)| *choice == current))
        .on_click(move |chosen, window, cx| {
            choose(&choices[*chosen].0, window, cx);
            window.refresh();
        })
}

fn persona_theme() -> ThemeConfig {
    toml::from_str(include_str!("../assets/theme.toml")).expect("the shipped theme is valid")
}

/// The app menus, with a check mark at the current theme. Only a window that is the
/// only one can be without a character.
pub(super) fn set_menus(cx: &mut App, has_character: bool) {
    let current = cx.global::<Settings>().theme;
    cx.set_menus([
        Menu::new(tr!("File")).items([
            MenuItem::action(tr!("New"), New),
            MenuItem::action(tr!("Open…"), Open),
            MenuItem::separator(),
            MenuItem::action(tr!("Save"), Save).disabled(!has_character),
            MenuItem::action(tr!("Save as…"), SaveAs).disabled(!has_character),
            MenuItem::separator(),
            MenuItem::action(tr!("Print to PDF…"), Print).disabled(!has_character),
            MenuItem::separator(),
            MenuItem::action(tr!("Rule profiles…"), RuleProfiles),
            MenuItem::action(tr!("AI agents…"), AiAgents),
            MenuItem::action(tr!("Settings…"), OpenSettings),
            MenuItem::separator(),
            MenuItem::action(tr!("Close"), Close).disabled(!has_character),
        ]),
        Menu::new(tr!("Edit")).items([
            MenuItem::action(tr!("Undo"), Undo).disabled(!has_character),
            MenuItem::action(tr!("Redo"), Redo).disabled(!has_character),
        ]),
        Menu::new(tr!("View")).items([
            MenuItem::action(tr!("Next tab"), NextTab).disabled(!has_character),
            MenuItem::action(tr!("Previous tab"), PreviousTab).disabled(!has_character),
            MenuItem::separator(),
            MenuItem::action(tr!("Persona theme"), PersonaTheme)
                .checked(current == ThemeChoice::Persona),
            MenuItem::action(tr!("Match system theme"), SystemTheme)
                .checked(current == ThemeChoice::System),
        ]),
        Menu::new(tr!("Help")).items([MenuItem::action(tr!("About"), About)]),
    ]);
    let menus = cx.get_menus().unwrap_or_default();
    GlobalState::global_mut(cx).set_app_menus(menus);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_file_is_kept_aside() {
        let folder = std::env::temp_dir().join(format!("persona-aside-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("settings.toml");
        assert_eq!(keep_aside(&path), None);
        std::fs::write(&path, "theme = ").unwrap();
        assert!(keep_aside(&path).unwrap().contains("settings.broken.toml"));
        assert!(!path.exists());
        let kept = std::fs::read_to_string(folder.join("settings.broken.toml"));
        assert_eq!(kept.unwrap(), "theme = ");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn settings_survive_a_round_trip_and_the_theme_parses() {
        let settings = Settings {
            theme: ThemeChoice::System,
            paper: Paper::Letter,
            look: Look::Ink,
            ..Settings::default()
        };
        let text = toml::to_string(&settings).unwrap();
        assert_eq!(
            text,
            "theme = \"system\"\npaper = \"letter\"\nlook = \"ink\"\n"
        );
        assert_eq!(toml::from_str::<Settings>(&text).unwrap(), settings);
        let settings = Settings {
            language: Some(Language::German),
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
