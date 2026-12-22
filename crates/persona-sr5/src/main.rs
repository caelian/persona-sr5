use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, AppContext, AsyncWindowContext, Bounds, Context, Div, Entity, FocusHandle,
    Hsla, Image, ImageFormat, InteractiveElement, IntoElement, Menu, MenuItem, ParentElement,
    PathPromptOptions, PromptLevel, QuitMode, Render, SharedString, Styled, TaskExt, WeakEntity,
    Window, WindowBounds, WindowOptions, actions, div, img, px, size,
};
use gpui_component::{
    ActiveTheme, Disableable, GlobalState, Root, Sizable, StyledExt, TitleBar, WindowExt,
    button::Button,
    checkbox::Checkbox,
    description_list::DescriptionList,
    input::{Input, InputEvent, InputState},
    label::Label,
    menu::{AppMenuBar, DropdownMenu, PopupMenu, PopupMenuItem},
    notification::Notification,
    scroll::ScrollableElement,
    tab::TabBar,
};
use persona_sr5_core::character::{
    ADEPT, Character, ComplexFormPick, Contact, Creation, CreationReport, Formula, Initiative,
    KnowledgeKind, KnowledgePick, LATENT_DRACOMORPHOSIS, LETTERS, Level, MENTOR_SPIRIT,
    MYSTIC_ADEPT, Magic, MentorSide, NATURAL, PowerPick, Priorities, Priority, QualityPick,
    RitualPick, RuleChoices, SkillKey, SkillPick, is_mastery, is_way, mentor_offers_skill,
    power_allows_skill, ritual_spirit,
};
use persona_sr5_core::rules::{
    AdeptPower, Attribute, AttributeKind, CORE_BOOK, DrakeAttack, Effect, Limit, MatrixAttribute,
    MatrixTest, MentorKind, PowerChoice, Quality, QualityKind, Rules, Skill, SkillCategory,
    SpellCategory, SpellVersion, Test, chooses_group, chooses_limit, chooses_matrix_action,
    chooses_skill, chooses_spirit,
};

mod attributes;
mod contacts;
mod drake;
mod knowledge;
mod losses;
mod magic;
mod overview;
mod qualities;
mod resonance;
mod skills;
mod widgets;

use attributes::*;
use contacts::*;
use drake::*;
use knowledge::*;
use losses::*;
use magic::*;
use overview::*;
use qualities::*;
use resonance::*;
use skills::*;
use widgets::*;

actions!(persona, [New, Open, Save, SaveAs, About]);

type SharedRules = Arc<Result<Rules, Vec<String>>>;

struct Persona {
    focus: FocusHandle,
    menu_bar: Entity<AppMenuBar>,
    /// The rules as written, shared by all windows.
    base: SharedRules,
    /// The rules this window plays by: `base` with the `played` choices applied.
    rules: SharedRules,
    played: BTreeMap<String, String>,
    character: Option<Character>,
    name: Entity<InputState>,
    /// One name input per knowledge pick / contact, in list order.
    knowledge_names: Vec<Entity<InputState>>,
    contact_names: Vec<Entity<InputState>>,
    path: Option<PathBuf>,
    dirty: bool,
    tab: Tab,
}

/// A tab; its title is the variant name.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Tab {
    Overview,
    Attributes,
    Skills,
    Qualities,
    Contacts,
    Magic,
    Resonance,
    Drake,
}

impl Persona {
    /// A mundane human Priority character (the only method in Core) at the metatype
    /// minimums.
    fn new_character(&mut self, _: &New, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(rules) = self.rules.as_ref() else {
            return;
        };
        let Some(human) = rules.metatypes.iter().find(|m| m.id == "human") else {
            return;
        };
        let attributes = NATURAL
            .into_iter()
            .filter_map(|a| Some((a, human.attributes.get(a)?.min)))
            .collect();
        let character = Character {
            name: "New character".into(),
            metatype: human.id.clone(),
            creation: Creation::Priority {
                level: None,
                priorities: Priorities {
                    metatype: Priority::D,
                    attributes: Priority::A,
                    magic: Priority::E,
                    skills: Priority::B,
                    resources: Priority::C,
                },
            },
            rules: RuleChoices::default(),
            magic: None,
            attributes,
            attribute_points: BTreeMap::new(),
            skill_groups: BTreeMap::new(),
            skills: Vec::new(),
            knowledge: Vec::new(),
            contacts: Vec::new(),
            qualities: Vec::new(),
            shifted: false,
        };
        self.show(None, character, window, cx);
    }

    fn save(&mut self, _: &Save, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| save(this, false, cx).await)
            .detach();
    }

    fn save_as(&mut self, _: &SaveAs, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| save(this, true, cx).await)
            .detach();
    }

    fn write(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(character) = &self.character else {
            return false;
        };
        let written = character
            .to_toml()
            .map_err(|e| e.to_string())
            .and_then(|text| std::fs::write(&path, text).map_err(|e| e.to_string()));
        if let Err(e) = written {
            let message = format!("{}: {e}", path.display());
            window.push_notification(Notification::error(message), cx);
            return false;
        }
        self.path = Some(path);
        self.dirty = false;
        cx.notify();
        true
    }

    /// Closes at once when clean; otherwise asks Save/Discard/Cancel and closes later.
    fn should_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.dirty {
            return true;
        }
        cx.spawn_in(window, async move |this, cx| {
            let Ok(answer) = cx.update(|window, cx| {
                window.prompt(
                    PromptLevel::Warning,
                    "Save changes before closing?",
                    None,
                    &["Save", "Discard", "Cancel"],
                    cx,
                )
            }) else {
                return;
            };
            let close = match answer.await {
                Ok(0) => save(this, false, cx).await,
                Ok(1) => true,
                _ => false,
            };
            if close {
                cx.update(|window, _| window.remove_window()).ok();
            }
        })
        .detach();
        false
    }

    fn open(&mut self, _: &Open, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = paths.await
                && let Some(path) = paths.into_iter().next()
            {
                this.update_in(cx, |this, window, cx| this.load(path, window, cx))
                    .ok();
            }
        })
        .detach();
    }

    fn about(&mut self, _: &About, window: &mut Window, cx: &mut Context<Self>) {
        let logo = Arc::new(Image::from_bytes(
            ImageFormat::Png,
            include_bytes!("../assets/logo.png").to_vec(),
        ));
        window.open_dialog(cx, move |dialog, _, _| {
            dialog.w(px(420.0)).child(
                div()
                    .v_flex()
                    .items_center()
                    .gap_2()
                    .child(img(logo.clone()).size(px(160.0)))
                    .child(div().font_semibold().child("Persona"))
                    .child(concat!("Version ", env!("CARGO_PKG_VERSION")))
                    .child("Shadowrun 5 character builder")
                    .child("Licensed under BSD-3-Clause")
                    .child(
                        div()
                            .text_sm()
                            .text_center()
                            .child("Unofficial fan tool. Shadowrun is a trademark of its owners."),
                    ),
            )
        });
    }

    fn edit(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Character)) {
        if let Some(character) = &mut self.character {
            change(character);
            self.dirty = true;
            cx.notify();
        }
    }

    fn load(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        match read_character(&path) {
            Err(e) => window.push_notification(Notification::error(e), cx),
            Ok(character) => self.show(Some(path), character, window, cx),
        }
    }

    /// Shows the character here, or in a new window when this one already holds one.
    fn show(
        &mut self,
        path: Option<PathBuf>,
        character: Character,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.character.is_some() {
            open_window(cx, self.base.clone(), Some(Ok((path, character))));
            return;
        }
        self.name.update(cx, |name, cx| {
            name.set_value(character.name.clone(), window, cx)
        });
        (self.knowledge_names, self.contact_names) = name_inputs(Some(&character), window, cx);
        self.character = Some(character);
        self.path = path;
        cx.notify();
    }

    /// Plays by the character's rule choices; as written while they don't resolve.
    fn replay(&mut self, window: &mut Window, cx: &mut App) {
        let (Ok(base), Some(character)) = (self.base.as_ref(), &self.character) else {
            return;
        };
        let choices = character.rule_choices(base).unwrap_or_default();
        if choices == self.played {
            return;
        }
        self.rules = if choices.is_empty() {
            self.base.clone()
        } else {
            match base.with_choices(&choices) {
                Ok(rules) => Arc::new(Ok(rules)),
                Err(errors) => {
                    let message = errors
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("\n");
                    // Deferred: the Root is mid-render.
                    window.defer(cx, move |window, cx| {
                        window.push_notification(Notification::error(message), cx)
                    });
                    self.base.clone()
                }
            }
        };
        self.played = choices;
    }
}

/// Writes the character to its file, asking for a path when it has none or `ask` is set.
/// True when written.
async fn save(this: WeakEntity<Persona>, ask: bool, cx: &mut AsyncWindowContext) -> bool {
    let Ok(Some((path, suggested))) = this.read_with(cx, |this, _| {
        let character = this.character.as_ref()?;
        let suggested = match &this.path {
            Some(path) => path.clone(),
            None => PathBuf::from(format!("{}.psr5", character.name)),
        };
        Some((this.path.clone().filter(|_| !ask), suggested))
    }) else {
        return false;
    };
    let path = match path {
        Some(path) => path,
        None => {
            let dir = suggested.parent().unwrap_or(Path::new("")).to_path_buf();
            let name = suggested
                .file_name()
                .map(|n| n.to_string_lossy().into_owned());
            let Ok(chosen) = cx.update(|_, cx| cx.prompt_for_new_path(&dir, name.as_deref()))
            else {
                return false;
            };
            match chosen.await {
                Ok(Ok(Some(path))) => path,
                _ => return false,
            }
        }
    };
    this.update_in(cx, |this, window, cx| this.write(path, window, cx))
        .unwrap_or(false)
}

impl Render for Persona {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = match &self.character {
            Some(c) => format!("Persona - {}{}", c.name, if self.dirty { "*" } else { "" }),
            None => "Persona".to_string(),
        };
        window.set_window_title(&title);
        self.replay(window, cx);
        let mut status = None;
        let body = match (self.rules.as_ref(), &self.character) {
            (Err(errors), _) => {
                messages("Rules data failed to load", errors, cx.theme().danger).into_any_element()
            }
            (Ok(_), None) => div()
                .v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .child(Label::new("File > New or Open... a character"))
                .into_any_element(),
            (Ok(rules), Some(character)) => {
                // Karma and pools assume valid references.
                if character.check(rules).is_empty() {
                    status = Some(status_line(rules, character));
                }
                // A list learned under another type keeps its tab so it can be removed.
                let attribute = character.magic_attribute(rules);
                let picks = character.magic.as_ref();
                let leftover = |f: fn(&Magic) -> bool| picks.is_some_and(f);
                let mut shown = vec![
                    Tab::Overview,
                    Tab::Attributes,
                    Tab::Skills,
                    Tab::Qualities,
                    Tab::Contacts,
                ];
                if attribute == Some(Attribute::Magic)
                    || leftover(|m| {
                        !m.spells.is_empty()
                            || !m.preparations.is_empty()
                            || !m.rituals.is_empty()
                            || !m.powers.is_empty()
                            || m.power_points.is_some()
                    })
                {
                    shown.push(Tab::Magic);
                }
                if attribute == Some(Attribute::Resonance)
                    || leftover(|m| !m.complex_forms.is_empty())
                {
                    shown.push(Tab::Resonance);
                }
                if character.drake(rules).is_some() {
                    shown.push(Tab::Drake);
                }
                if !shown.contains(&self.tab) {
                    self.tab = Tab::Overview;
                }
                let tabs = TabBar::new("tabs")
                    .selected_index(shown.iter().position(|&t| t == self.tab).unwrap_or(0))
                    .children(shown.iter().map(|t| format!("{t:?}")))
                    .on_click(cx.listener(move |this, i: &usize, _, cx| {
                        this.tab = shown[*i];
                        cx.notify();
                    }));
                let page = match self.tab {
                    Tab::Overview => overview(rules, character, &self.name, cx).into_any_element(),
                    Tab::Attributes => attributes(rules, character, cx).into_any_element(),
                    Tab::Skills => {
                        skills(rules, character, &self.knowledge_names, cx).into_any_element()
                    }
                    Tab::Qualities => qualities(rules, character, cx).into_any_element(),
                    Tab::Contacts => {
                        contacts(rules, character, &self.contact_names, cx).into_any_element()
                    }
                    Tab::Magic => magic(rules, character, cx).into_any_element(),
                    Tab::Resonance => resonance(rules, character, cx).into_any_element(),
                    Tab::Drake => drake(rules, character, cx).into_any_element(),
                };
                div()
                    .v_flex()
                    .gap_4()
                    .child(tabs)
                    .child(page)
                    .into_any_element()
            }
        };
        div()
            .v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::new_character))
            .on_action(cx.listener(Self::open))
            .on_action(cx.listener(Self::save))
            .on_action(cx.listener(Self::save_as))
            .on_action(cx.listener(Self::about))
            .child(
                TitleBar::new()
                    .child(self.menu_bar.clone())
                    .child(div().flex_1().child(title)),
            )
            .child(
                div()
                    .id("body")
                    .flex_1()
                    .p_4()
                    .child(body)
                    .overflow_scrollbar(),
            )
            .children(status.map(|status| {
                div()
                    .px_4()
                    .py_1()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .text_sm()
                    .child(status)
            }))
    }
}

fn status_line(rules: &Rules, character: &Character) -> String {
    let (spent, available) = character.karma_budget(rules);
    let mut line = format!("Karma {spent} / {available}");
    for pool in character.pools(rules) {
        line += &format!("   {} {} / {}", pool.name, pool.used, pool.available);
    }
    line
}

fn messages(title: &str, lines: &[String], color: Hsla) -> impl IntoElement {
    div()
        .v_flex()
        .gap_1()
        .text_color(color)
        .child(div().font_semibold().child(title.to_string()))
        .children(lines.iter().map(|line| div().child(line.clone())))
}

fn data_dir() -> PathBuf {
    let beside_exe = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.join("data")));
    match beside_exe {
        Some(dir) if dir.is_dir() || !cfg!(debug_assertions) => dir,
        _ => Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data"),
    }
}

fn read_character(path: &Path) -> Result<Character, String> {
    std::fs::read_to_string(path)
        .map_err(|e| e.to_string())
        .and_then(|text| Character::from_toml(&text).map_err(|e| e.to_string()))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// `file` is shown in the window; an error becomes a notification there.
fn open_window(
    cx: &mut App,
    rules: SharedRules,
    file: Option<Result<(Option<PathBuf>, Character), String>>,
) {
    let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..TitleBar::window_options()
        },
        |window, cx| {
            let (file, error) = match file {
                Some(Err(e)) => (None, Some(e)),
                file => (file.and_then(Result::ok), None),
            };
            let (path, character) = file.unzip();
            let view = cx.new(|cx| {
                let focus = cx.focus_handle();
                focus.focus(window, cx);
                let value = character.as_ref().map_or(String::new(), |c| c.name.clone());
                let name = cx.new(|cx| InputState::new(window, cx).default_value(value));
                cx.subscribe(&name, |this: &mut Persona, name, event, cx| {
                    if let InputEvent::Change = event {
                        let value = name.read(cx).value().to_string();
                        this.edit(cx, |c| c.name = value);
                    }
                })
                .detach();
                let (knowledge_names, contact_names) = name_inputs(character.as_ref(), window, cx);
                Persona {
                    focus,
                    menu_bar: AppMenuBar::new(cx),
                    base: rules.clone(),
                    rules,
                    played: BTreeMap::new(),
                    character,
                    name,
                    knowledge_names,
                    contact_names,
                    path: path.flatten(),
                    dirty: false,
                    tab: Tab::Overview,
                }
            });
            let weak = view.downgrade();
            window.on_window_should_close(cx, move |window, cx| {
                weak.update(cx, |this, cx| this.should_close(window, cx))
                    .unwrap_or(true)
            });
            if let Some(error) = error {
                // Deferred: notifications need the Root in place.
                window.defer(cx, |window, cx| {
                    window.push_notification(Notification::error(error), cx)
                });
            }
            cx.new(|cx| Root::new(view, window, cx))
        },
    )
    .detach_and_log_err(cx);
}

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            gpui_component::init(cx);
            cx.set_menus([
                Menu::new("File").items([
                    MenuItem::action("New", New),
                    MenuItem::action("Open...", Open),
                    MenuItem::action("Save", Save),
                    MenuItem::action("Save As...", SaveAs),
                ]),
                Menu::new("Help").items([MenuItem::action("About", About)]),
            ]);
            let menus = cx.get_menus().unwrap_or_default();
            GlobalState::global_mut(cx).set_app_menus(menus);
            let rules: SharedRules = Arc::new(
                Rules::load(&data_dir())
                    .map_err(|errors| errors.iter().map(ToString::to_string).collect()),
            );
            let file = std::env::args_os()
                .nth(1)
                .map(|path| read_character(Path::new(&path)).map(|c| (Some(path.into()), c)));
            open_window(cx, rules, file);
            cx.activate(true);
        });
}

/// The shipped rules and a point-buy human, for the tabs' tests.
#[cfg(test)]
fn rules_and_human() -> (Rules, Character) {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    let rules = Rules::load(data.as_ref()).unwrap();
    let c =
        Character::from_toml("name = \"A\"\nmetatype = \"human\"\ncreation.method = \"point-buy\"")
            .unwrap();
    (rules, c)
}
