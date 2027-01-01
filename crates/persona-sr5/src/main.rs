// No terminal window beside the app; debug builds keep it for panics and logs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    Action, Anchor, AnyElement, App, AppContext, AsyncWindowContext, Bounds, Context, Div,
    ElementId, Entity, EntityId, EventEmitter, FocusHandle, Focusable, Hsla, Image, ImageFormat,
    InteractiveElement, IntoElement, KeyBinding, Menu, MenuItem, ObjectFit, ParentElement,
    PathPromptOptions, Pixels, QuitMode, Render, ScrollHandle, SharedString, Stateful,
    StatefulInteractiveElement, StyleRefinement, Styled, StyledImage, Task, TaskExt, WeakEntity,
    Window, WindowBounds, WindowOptions, actions, div, img, prelude::FluentBuilder, px, relative,
    size,
};
use gpui_component::{
    ActiveTheme, Disableable, GlobalState, Icon, IconName, IndexPath, Root, Selectable, Sizable,
    StyledExt, TitleBar, WindowExt,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    dialog::DialogFooter,
    input::{
        Editor, EditorState, Input, InputEvent, InputState, Redo, Spacer, SpacerProvider, Textarea,
        TextareaState, Undo,
    },
    list::{List, ListDelegate, ListItem, ListState},
    menu::{AppMenuBar, DropdownMenu, PopupMenu, PopupMenuItem},
    notification::Notification,
    popover::{Popover, PopoverState},
    scroll::{ScrollableElement, ScrollbarAxis},
    tab::{Tab as TabItem, TabBar},
    tooltip::Tooltip,
};
use persona_sr5_core::character::{
    ADEPT, Appearance, Area, AttackValues, BasePart, Bonus, BonusKind, BonusTo, CLEARING_COST,
    Career, Character, ComplexFormPick, Contact, ContactPayment, ContactService, CostPart,
    Creation, CreationMethod, CreationReport, Derived, DicePool, ESSENCE_MAX, Entry as LogEntry,
    Essence, Formula, GUNNERY, GearPick, Grip, InPlay, Initiative, KNOWLEDGE_POINTS, KnowledgeKind,
    KnowledgePick, LETTERS, LIMB_ATTRIBUTES, Level, LifestyleCost, Loaded, MENTOR_SPIRIT,
    MYSTIC_ADEPT, Magic, MentorSide, NATURAL, Picked, Portrait, PowerPick, Priorities, Priority,
    Profile, QualityPick, RitualPick, RuleChoices, Scope, Side, SkillKey, SkillPick, Source,
    SourceBonus, SpritePick, Toll, Value, is_mastery, is_way, mentor_offers_skill,
    power_allows_skill, power_cost,
};
use persona_sr5_core::described::*;
use persona_sr5_core::edit::*;
use persona_sr5_core::files::{KnownFile, replace_file};
use persona_sr5_core::language::{
    Language, decimal, grouped, in_sentence, nuyen, text, translated,
};
use persona_sr5_core::names::*;
use persona_sr5_core::profiles::*;
use persona_sr5_core::rules::{
    ANY_SPIRIT, AdeptPower, Attribute, AttributeKind, CORE_BOOK, Dependency, Drake, DrakeAttack,
    DrakePower, Effect, FormTarget, Gear, GearCategory, GearChoice, Grade, KnowledgeSkill,
    Legality, LimbPlace, Limit, MagicOption, MagicType, MatrixAttribute, MatrixTest, MentorKind,
    MentorSpirit, PartOption, PowerChoice, PriorityRow, Quality, QualityKind, Repeatable,
    ResonanceTest, Rules, Skill, SkillCategory, Spell, SpellCategory, SpellDamage, SpellRange,
    SpellRule, SpellVersion, Sprite, Stat, Test, Tradition, chooses_dependency, chooses_group,
    chooses_limit, chooses_matrix_action, chooses_skill, chooses_spirit, data_dir,
};
use persona_sr5_core::tr;
use velopack::VelopackApp;

mod agents;
mod attributes;
mod breakdown;
mod career;
mod choices;
mod contacts;
mod creation;
mod creation_choices;
mod details;
mod drake;
mod drugs;
#[cfg(windows)]
mod file_association;
mod gear;
mod knowledge;
mod lifestyles;
mod log_file;
mod losses;
mod magic;
mod magic_choices;
mod matrix;
mod money;
mod months;
mod overview;
mod panel;
mod picker;
mod play_sheet;
mod profile;
mod profiles;
mod qualities;
mod resonance;
mod rules_tab;
mod search_menu;
mod settings;
mod skills;
mod trade;
mod undo;
mod vehicles;
mod weapons;
mod widgets;

use agents::*;
use attributes::*;
use breakdown::*;
use career::*;
use choices::*;
use contacts::*;
use creation::*;
use creation_choices::*;
use drake::*;
use gear::*;
use knowledge::*;
use lifestyles::*;
use losses::*;
use magic::*;
use magic_choices::*;
use matrix::*;
use money::*;
use months::*;
use overview::*;
use panel::*;
use picker::*;
use play_sheet::*;
use profile::*;
use profiles::*;
use qualities::*;
use resonance::*;
use rules_tab::*;
use search_menu::*;
use settings::*;
use skills::*;
use trade::*;
use undo::*;
use vehicles::*;
use weapons::*;
use widgets::*;

actions!(
    persona,
    [
        New,
        Open,
        Save,
        SaveAs,
        Close,
        Print,
        RuleProfiles,
        AiAgents,
        OpenSettings,
        NextTab,
        PreviousTab,
        PersonaTheme,
        SystemTheme,
        About
    ]
);

/// What follows once a question is answered.
type Then = fn(&mut Persona, &mut Window, &mut Context<Persona>);

type SharedRules = Result<Arc<Rules>, Vec<String>>;

struct Persona {
    /// What agents call the window by, a new one after `close`: it never means a second character.
    number: u32,
    focus: FocusHandle,
    menu_bar: Entity<AppMenuBar>,
    icon: Arc<Image>,
    /// The usual rules, shared by all windows.
    base: SharedRules,
    /// The rules this window plays by: `base` with the `played` choices applied, shared by
    /// the windows with the same ones.
    rules: SharedRules,
    played: BTreeMap<String, String>,
    character: Option<Character>,
    name: Entity<InputState>,
    /// One name input per contact, in list order.
    contact_names: Vec<Entity<InputState>>,
    contact_notes: Vec<Entity<TextareaState>>,
    /// The places of the contacts as listed. It stays while one is renamed on the tab, so
    /// that no row moves away from under the pointer.
    contact_order: Vec<usize>,
    /// The character's, for the screen.
    portrait: Option<Arc<Image>>,
    /// In the order of `Appearance::ALL`.
    looks: Vec<Entity<InputState>>,
    /// The description and the background.
    texts: Vec<Entity<EditorState>>,
    file: Option<KnownFile>,
    /// The character as in its file, or as created.
    saved: Option<Character>,
    trail: Trail,
    tab: Tab,
    skills: SkillsView,
    /// The Magic tab shows a mystic adept's powers instead of the spells; not saved.
    show_powers: bool,
    /// The area shown on the Gear tab; not saved.
    gear_area: GearArea,
    /// What is selected in a picker, as it would be added; not saved.
    gear_draft: Option<GearPick>,
    power_draft: Option<PowerPick>,
    quality_draft: Option<QualityPick>,
    /// The draft comes from the gamemaster, without Karma.
    quality_given: bool,
    /// The same for the knowledge picker; an open specialization is still in brackets.
    knowledge_draft: Option<KnowledgePick>,
    /// The profile on the page of rule profiles while that is open; empty = the first.
    editing_profile: Option<String>,
    /// A play sheet is being asked for or made; one at a time.
    printing: bool,
}

/// A tab; its title is the variant name.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Tab {
    Overview,
    /// Only in play.
    Career,
    Rules,
    Creation,
    Attributes,
    Magic,
    Resonance,
    Drake,
    Qualities,
    Skills,
    Gear,
    Matrix,
    Lifestyle,
    Contacts,
    Profile,
}

impl Tab {
    fn name(self) -> &'static str {
        match self {
            Tab::Overview => tr!("Overview"),
            Tab::Career => tr!("Career"),
            Tab::Rules => tr!("Rules"),
            Tab::Creation => tr!("Creation"),
            Tab::Attributes => tr!("Attributes"),
            Tab::Magic => tr!("Magic"),
            Tab::Resonance => tr!("Resonance"),
            Tab::Drake => tr!("Drake"),
            Tab::Qualities => tr!("Qualities"),
            Tab::Skills => tr!("Skills"),
            Tab::Gear => tr!("Gear"),
            Tab::Matrix => tr!("Matrix"),
            Tab::Lifestyle => tr!("Lifestyle"),
            Tab::Contacts => tr!("Contacts"),
            Tab::Profile => tr!("Profile"),
        }
    }

    /// Where a character opens: a new one, without a file yet, has nothing to sum up.
    fn first(file: Option<&KnownFile>) -> Self {
        file.map_or(Tab::Creation, |_| Tab::Overview)
    }
}

/// The tab `by` places after `current`, going round at the ends.
fn tab_beside(shown: &[Tab], current: Tab, by: isize) -> Tab {
    let at = shown.iter().position(|&t| t == current).unwrap_or(0);
    shown[(at as isize + by).rem_euclid(shown.len() as isize) as usize]
}

impl Persona {
    fn turn_tab(&mut self, by: isize, cx: &mut Context<Self>) {
        // The page of profiles hides the tabs.
        if self.editing_profile.is_none()
            && let (Ok(rules), Some(character)) = (&self.rules, &self.character)
        {
            self.tab = tab_beside(&shown_tabs(rules, character), self.tab, by);
            cx.notify();
        }
    }

    /// Without a character.
    fn empty(
        number: u32,
        focus: FocusHandle,
        menu_bar: Entity<AppMenuBar>,
        icon: Arc<Image>,
        base: SharedRules,
        name: Entity<InputState>,
    ) -> Self {
        Persona {
            number,
            focus,
            menu_bar,
            icon,
            rules: base.clone(),
            base,
            played: BTreeMap::new(),
            character: None,
            name,
            contact_names: Vec::new(),
            contact_notes: Vec::new(),
            contact_order: Vec::new(),
            portrait: None,
            looks: Vec::new(),
            texts: Vec::new(),
            file: None,
            saved: None,
            trail: Trail::default(),
            tab: Tab::first(None),
            skills: SkillsView::default(),
            show_powers: false,
            gear_area: GearArea::default(),
            gear_draft: None,
            power_draft: None,
            quality_draft: None,
            quality_given: false,
            knowledge_draft: None,
            editing_profile: None,
            printing: false,
        }
    }

    fn new_character(&mut self, _: &New, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(rules) = self.rules.as_ref() else {
            return;
        };
        let profile = cx.global::<Settings>().profiles.starting().cloned();
        let Some(character) = new_character(rules, profile) else {
            return;
        };
        self.show(None, character, window, cx);
    }

    fn save(&mut self, _: &Save, window: &mut Window, cx: &mut Context<Self>) {
        self.start_saving(false, |_, _, _| (), window, cx);
    }

    fn save_as(&mut self, _: &SaveAs, window: &mut Window, cx: &mut Context<Self>) {
        self.start_saving(true, |_, _, _| (), window, cx);
    }

    /// Writes the character to its file, asking for a path when it has none or `ask` is set, and
    /// does `then` once it is written.
    fn start_saving(&self, ask: bool, then: Then, window: &mut Window, cx: &mut Context<Self>) {
        let Some(character) = &self.character else {
            return;
        };
        let number = self.number;
        let ask = ask || self.file.is_none();
        let suggested = match &self.file {
            Some(file) => file.path.clone(),
            None => file_named(&character.name, ".psr5"),
        };
        cx.spawn_in(window, async move |this, cx| {
            let mut chosen = None;
            if ask {
                chosen = ask_path(suggested, ".psr5", cx).await;
                if chosen.is_none() {
                    return;
                }
            }
            this.update_in(cx, |this, window, cx| {
                // Another character may be here since the path was asked for.
                if this.number == number {
                    this.save_to(chosen, then, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Without a `chosen` path to the character's own file, unless someone else changed that.
    fn save_to(
        &mut self,
        chosen: Option<PathBuf>,
        then: Then,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let path = match (chosen, &self.file) {
            (Some(path), _) => path,
            // What can't be read can't be told to be the same.
            (None, Some(file)) if file.changed().unwrap_or(true) => {
                let title = tr!("{file} was changed since", file = file_name(&file.path));
                ask_to_replace(title, file.path.clone(), then, window, cx);
                return;
            }
            (None, Some(file)) => file.path.clone(),
            (None, None) => return,
        };
        if self.write(path, window, cx) {
            then(self, window, cx);
        }
    }

    fn write(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(character) = &self.character else {
            return false;
        };
        let written = character
            .to_toml()
            .map_err(|e| e.to_string())
            .and_then(|text| match replace_file(&path, &text, false) {
                Ok(()) => Ok(text),
                Err(e) => Err(e.to_string()),
            });
        let text = match written {
            Ok(text) => text,
            Err(e) => {
                let message = tr!("Couldn't save {file}: {e}", file = file_name(&path), e);
                window.push_notification(Notification::error(message), cx);
                return false;
            }
        };
        self.saved = self.character.clone();
        self.file = Some(KnownFile { path, text });
        cx.notify();
        true
    }

    /// Closes at once when clean; otherwise asks Save/Discard/Cancel and closes later.
    fn should_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.may_leave(|_, window, _| window.remove_window(), window, cx)
    }

    /// Closes the character, and its window unless that is the only one.
    fn close(&mut self, _: &Close, window: &mut Window, cx: &mut Context<Self>) {
        if self.character.is_some() && self.may_leave(Self::leave, window, cx) {
            self.leave(window, cx);
        }
    }

    fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if cx.windows().len() > 1 {
            window.remove_window();
            return;
        }
        // They are about the character.
        window.close_all_dialogs(cx);
        let handle = window.window_handle();
        let view = cx.weak_entity();
        let number = cx.global_mut::<Agents>().add_window(handle, view);
        *self = Persona {
            printing: self.printing,
            ..Persona::empty(
                number,
                self.focus.clone(),
                self.menu_bar.clone(),
                self.icon.clone(),
                self.base.clone(),
                self.name.clone(),
            )
        };
        self.focus.focus(window, cx);
        self.reload_menus(cx);
        cx.notify();
    }

    fn reload_menus(&self, cx: &mut Context<Self>) {
        set_menus(cx, self.character.is_some());
        self.menu_bar.update(cx, |menu_bar, cx| menu_bar.reload(cx));
    }

    /// True when nothing is unsaved; otherwise asks and does `then` on Save or Discard.
    fn may_leave(&mut self, then: Then, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(character) = self.character.as_ref().filter(|_| self.unsaved()) else {
            return true;
        };
        let title = tr!("Save changes to {name}?", name = quoted(&character.name));
        let save_first: MenuAction =
            Rc::new(move |this, window, cx| this.start_saving(false, then, window, cx));
        let discard: MenuAction = Rc::new(then);
        // The title bar stays usable under a dialog; closing again must not stack them.
        window.close_all_dialogs(cx);
        ask(
            title,
            Vec::new(),
            vec![(tr!("Save"), save_first), (tr!("Discard changes"), discard)],
            tr!("Cancel"),
            window,
            cx,
        );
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
        // Made while packaging, so a development build has none.
        let exe = std::env::current_exe().unwrap_or_default();
        let licenses = Some(exe.with_file_name("licenses.html")).filter(|page| page.is_file());
        window.open_dialog(cx, move |dialog, _, _| {
            dialog.w(px(420.0)).child(
                div()
                    .v_flex()
                    .items_center()
                    .gap_2()
                    .child(img(logo.clone()).size(px(320.0)))
                    .child(div().font_semibold().child("Persona"))
                    .child(concat!("Version ", env!("CARGO_PKG_VERSION")))
                    .child(tr!("Shadowrun 5 character builder"))
                    .child(tr!("Licensed under BSD-3-Clause"))
                    .children(licenses.clone().map(|page| {
                        Button::new("licenses")
                            .link()
                            .label(tr!("Licenses of the libraries"))
                            .on_click(move |_, _, cx| cx.open_with_system(&page))
                    }))
                    .child(div().text_sm().text_center().child(tr!(
                        "Unofficial fan tool. Shadowrun is a trademark of its owners."
                    ))),
            )
        });
    }

    fn change_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Settings),
    ) {
        let problem = change_settings(cx, self.character.is_some(), change)
            .unwrap_or_else(|e| Some(tr!("The settings were not saved: {e}", e)));
        if let Some(message) = problem {
            window.push_notification(Notification::error(message), cx);
        }
    }

    fn load(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        match read_character(path, self.base.as_deref().ok()) {
            Err(e) => window.push_notification(Notification::error(e), cx),
            Ok((file, character)) => self.show(Some(file), character, window, cx),
        }
    }

    /// Shows the character here, or in a new window when this one already holds one.
    fn show(
        &mut self,
        file: Option<KnownFile>,
        mut character: Character,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.character.is_some() {
            let opened = Some((file, character));
            open_window(cx, self.base.clone(), opened, Vec::new());
            return;
        }
        if let Ok(rules) = self.base.as_ref() {
            character.settle_groups(rules);
        }
        self.saved = Some(character.clone());
        self.character = Some(character);
        self.show_names(window, cx);
        self.tab = Tab::first(file.as_ref());
        self.file = file;
        self.editing_profile = None;
        self.reload_menus(cx);
        self.meet_profile(window, cx);
        cx.notify();
    }

    /// Plays by the character's rule choices; as usual while they don't resolve.
    fn replay(&mut self, window: &mut Window, cx: &mut App) {
        let (Ok(base), Some(character)) = (self.base.as_ref(), &self.character) else {
            return;
        };
        let choices = character.rule_choices(base).unwrap_or_default();
        if choices == self.played {
            return;
        }
        let rules = base.playing(&choices).unwrap_or_else(|errors| {
            let message = errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            // Deferred: the Root is mid-render.
            window.defer(cx, move |window, cx| {
                window.push_notification(Notification::error(message), cx)
            });
            base.clone()
        });
        self.rules = Ok(rules);
        self.played = choices;
    }
}

/// Asks before the character replaces what someone else wrote to its file.
fn ask_to_replace(
    title: String,
    path: PathBuf,
    then: Then,
    window: &mut Window,
    cx: &mut Context<Persona>,
) {
    let elsewhere: MenuAction =
        Rc::new(move |this, window, cx| this.start_saving(true, then, window, cx));
    let replace: MenuAction =
        Rc::new(move |this, window, cx| this.save_to(Some(path.clone()), then, window, cx));
    // Saving again must not stack them.
    window.close_all_dialogs(cx);
    ask(
        title,
        vec![
            tr!("Another window or program has saved it. Replacing it loses those changes.").into(),
        ],
        vec![(tr!("Save as…"), elsewhere), (tr!("Replace file"), replace)],
        tr!("Cancel"),
        window,
        cx,
    );
}

/// Where to write a file with this `ending`; `None` when cancelled.
async fn ask_path(
    mut suggested: PathBuf,
    ending: &str,
    cx: &mut AsyncWindowContext,
) -> Option<PathBuf> {
    loop {
        let dir = suggested.parent().unwrap_or(Path::new(""));
        let name = suggested.file_name().map(|n| n.to_string_lossy());
        let chosen = cx.update(|_, cx| cx.prompt_for_new_path(dir, name.as_deref()));
        let chosen = chosen.ok()?.await.ok()?.ok()??;
        let path = with_ending(chosen.clone(), ending);
        if path == chosen || !path.exists() {
            return Some(path);
        }
        // The dialog has asked about replacing the name as typed only, so it asks again.
        suggested = path;
    }
}

/// The path, with the `ending` if it was left out.
fn with_ending(path: PathBuf, ending: &str) -> PathBuf {
    if file_name(&path).to_lowercase().ends_with(ending) {
        return path;
    }
    let mut path = path.into_os_string();
    path.push(ending);
    path.into()
}

/// A file named after a character, without what Windows takes in no name.
fn file_named(name: &str, ending: &str) -> PathBuf {
    let refused = |c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c);
    format!("{}{ending}", name.replace(refused, "-")).into()
}

/// The tabs the character needs, in the order a character is made.
fn shown_tabs(rules: &Rules, character: &Character) -> Vec<Tab> {
    // A list learned under another type keeps its tab so it can be removed.
    let attribute = character.magic_attribute(rules);
    let picks = character.magic.as_ref();
    let leftover = |f: fn(&Magic) -> bool| picks.is_some_and(f);
    let mut shown = vec![Tab::Overview];
    if character.career.is_some() {
        shown.push(Tab::Career);
    }
    shown.extend([Tab::Rules, Tab::Creation, Tab::Attributes]);
    if attribute == Some(Attribute::Magic)
        || leftover(|m| {
            !m.spells.is_empty()
                || !m.preparations.is_empty()
                || !m.rituals.is_empty()
                || !m.enchantments.is_empty()
                || !m.enhancements.is_empty()
                || !m.powers.is_empty()
                || !m.groups.is_empty()
                || m.power_points.is_some()
        })
        || attribute != Some(Attribute::Resonance) && leftover(|m| !m.initiations.is_empty())
    {
        shown.push(Tab::Magic);
    }
    if attribute == Some(Attribute::Resonance)
        || leftover(|m| !m.complex_forms.is_empty() || !m.sprites.is_empty())
    {
        shown.push(Tab::Resonance);
    }
    if character.drake(rules).is_some() {
        shown.push(Tab::Drake);
    }
    shown.extend([Tab::Qualities, Tab::Skills, Tab::Gear]);
    if character.persona(rules).is_some() {
        shown.push(Tab::Matrix);
    }
    shown.extend([Tab::Lifestyle, Tab::Contacts, Tab::Profile]);
    shown
}

/// The tab bar; a dot marks the tabs with an error.
fn tab_bar(
    shown: Vec<Tab>,
    current: Tab,
    problems: &[Problem],
    cx: &mut Context<Persona>,
) -> TabBar {
    let danger = cx.theme().danger;
    let tabs = shown.iter().map(|&tab| {
        let item = TabItem::new().label(tab.name());
        if problems.iter().any(|p| p.error && p.tab == tab) {
            item.suffix(div().ml_2().size(px(7.0)).rounded_full().bg(danger))
        } else {
            item
        }
    });
    TabBar::new("tabs")
        .underline()
        .px_4()
        .bg(cx.theme().tab_bar)
        .selected_index(shown.iter().position(|&t| t == current).unwrap_or(0))
        .children(tabs.collect::<Vec<_>>())
        .on_click(cx.listener(move |this, i: &usize, _, cx| {
            this.tab = shown[*i];
            cx.notify();
        }))
}

impl Render for Persona {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = self
            .character
            .as_ref()
            .map(|c| format!("{}{}", c.name, if self.unsaved() { "*" } else { "" }));
        let title = name
            .as_ref()
            .map_or("Persona".into(), |name| format!("Persona - {name}"));
        window.set_window_title(&title);
        let number = (name.is_some() && cx.global::<Agents>().listening())
            .then(|| format!("#{}", self.number));
        self.replay(window, cx);
        let mut tabs = None;
        let mut side = None;
        let body = match (self.rules.as_ref(), &self.character) {
            (Err(errors), _) => {
                messages(tr!("Rules data failed to load"), errors, cx.theme().danger)
                    .into_any_element()
            }
            (Ok(rules), _) if self.editing_profile.is_some() => {
                let shown = self.editing_profile.as_deref().unwrap_or_default();
                profiles_page(rules, shown, cx).into_any_element()
            }
            (Ok(_), None) => div()
                .v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .gap_4()
                .child(muted(tr!("No character open"), cx))
                .child(
                    div()
                        .h_flex()
                        .gap_2()
                        .child(
                            Button::new("start-new")
                                .label(tr!("New character"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.new_character(&New, window, cx)
                                })),
                        )
                        .child(Button::new("start-open").label(tr!("Open…")).on_click(
                            cx.listener(|this, _, window, cx| this.open(&Open, window, cx)),
                        )),
                )
                .into_any_element(),
            (Ok(rules), Some(character)) => {
                let shown = shown_tabs(rules, character);
                if !shown.contains(&self.tab) {
                    self.tab = Tab::Overview;
                }
                let problems = problems(rules, character, &shown);
                let errors = problems.iter().any(|p| p.error);
                tabs = Some(tab_bar(shown, self.tab, &problems, cx));
                side = Some(panel(rules, character, problems, cx));
                if self.tab != Tab::Contacts {
                    self.contact_order = contact_order(character);
                }
                match self.tab {
                    Tab::Overview => overview(rules, character, cx).into_any_element(),
                    Tab::Career => match &character.career {
                        Some(career) => career_tab(rules, character, career, cx),
                        None => div(),
                    }
                    .into_any_element(),
                    Tab::Creation => {
                        creation(rules, character, &self.name, errors, cx).into_any_element()
                    }
                    Tab::Attributes => attributes(rules, character, cx).into_any_element(),
                    Tab::Skills => {
                        skills(rules, character, &mut self.skills, window, cx).into_any_element()
                    }
                    Tab::Qualities => qualities(rules, character, cx).into_any_element(),
                    Tab::Contacts => {
                        let rows = (
                            &self.contact_order[..],
                            &self.contact_names[..],
                            &self.contact_notes[..],
                        );
                        contacts(rules, character, rows, cx).into_any_element()
                    }
                    Tab::Profile => profile(&self.portrait, &self.looks, &self.texts, window, cx)
                        .into_any_element(),
                    Tab::Gear => gear(rules, character, self.gear_area, cx).into_any_element(),
                    Tab::Matrix => matrix(rules, character, cx).into_any_element(),
                    Tab::Lifestyle => lifestyles(rules, character, cx).into_any_element(),
                    Tab::Magic => magic(rules, character, self.show_powers, cx).into_any_element(),
                    Tab::Resonance => resonance(rules, character, cx).into_any_element(),
                    Tab::Drake => drake(rules, character, cx).into_any_element(),
                    Tab::Rules => rules_tab(rules, character, cx).into_any_element(),
                }
            }
        };
        let page = div().size_full().p_4();
        let profiles = self.editing_profile.is_some();
        let own_scroll = !profiles && self.character.is_some() && self.tab == Tab::Skills;
        let page = if own_scroll {
            // The lists scroll down by themselves.
            page.child(body).into_any_element()
        } else {
            // Not sideways: content that may be any width never wraps to fit the window.
            page.child(body).overflow_y_scrollbar().into_any_element()
        };
        // An id for each page, or they would share one scroll position.
        let page_id = if profiles {
            "profiles".into()
        } else {
            format!("{:?}", self.tab)
        };
        div()
            .v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::new_character))
            .on_action(cx.listener(Self::open))
            .on_action(cx.listener(Self::save))
            .on_action(cx.listener(Self::save_as))
            .on_action(cx.listener(Self::close))
            .on_action(cx.listener(Self::print))
            .capture_action(cx.listener(before_name_input(Self::undo)))
            .capture_action(cx.listener(before_name_input(Self::redo)))
            .on_action(cx.listener(Self::undo))
            .on_action(cx.listener(Self::redo))
            .on_action(cx.listener(|this, _: &NextTab, _, cx| this.turn_tab(1, cx)))
            .on_action(cx.listener(|this, _: &PreviousTab, _, cx| this.turn_tab(-1, cx)))
            .on_action(cx.listener(Self::about))
            .on_action(cx.listener(|this, _: &PersonaTheme, window, cx| {
                this.change_settings(window, cx, |s| s.theme = ThemeChoice::Persona)
            }))
            .on_action(cx.listener(|this, _: &SystemTheme, window, cx| {
                this.change_settings(window, cx, |s| s.theme = ThemeChoice::System)
            }))
            .on_action(cx.listener(|this, _: &RuleProfiles, _, cx| this.edit_profiles(cx)))
            .on_action(cx.listener(Self::agents_dialog))
            .on_action(cx.listener(Self::settings_dialog))
            .child(
                TitleBar::new()
                    .child(
                        div()
                            .h_flex()
                            .flex_1()
                            .gap_2()
                            .child(img(self.icon.clone()).size(px(28.0)))
                            .child(self.menu_bar.clone()),
                    )
                    .child(
                        div()
                            .h_flex()
                            .gap_2()
                            .text_color(cx.theme().muted_foreground)
                            .children(number)
                            .children(name),
                    )
                    .child(div().flex_1()),
            )
            .children(tabs)
            .child(
                div()
                    .h_flex()
                    .items_stretch()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id(SharedString::from(page_id))
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(page),
                    )
                    .children(side),
            )
    }
}

fn messages(title: &str, lines: &[String], color: Hsla) -> impl IntoElement {
    div()
        .v_flex()
        .gap_1()
        .text_color(color)
        .child(div().font_semibold().child(title.to_string()))
        .children(lines.iter().map(|line| div().child(line.clone())))
}

fn read_character(path: PathBuf, rules: Option<&Rules>) -> Result<(KnownFile, Character), String> {
    let failed = |e| tr!("Couldn't open {file}: {e}", file = file_name(&path), e);
    let text = std::fs::read_to_string(&path).map_err(|e| failed(e.to_string()))?;
    let mut character = Character::parse(&text).map_err(failed)?;
    if let Some(rules) = rules {
        character.update_choices(rules);
    }
    Ok((KnownFile { path, text }, character))
}

fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

/// `file` is shown in the window; each of `errors` becomes a notification there.
fn open_window(
    cx: &mut App,
    rules: SharedRules,
    file: Option<(Option<KnownFile>, Character)>,
    errors: Vec<String>,
) {
    let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(960.0), px(600.0))),
            ..TitleBar::window_options()
        },
        |window, cx| {
            let (file, mut character) = file.unzip();
            if let (Ok(rules), Some(character)) = (rules.as_ref(), &mut character) {
                character.settle_groups(rules);
            }
            if character.is_some() {
                set_menus(cx, true);
            }
            let handle = window.window_handle();
            let view = cx.new(|cx| {
                let view = cx.weak_entity();
                let number = cx.global_mut::<Agents>().add_window(handle, view);
                let focus = cx.focus_handle();
                focus.focus(window, cx);
                // Shortcuts need a focus in the window; a tab change may remove the focused input.
                cx.on_focus_lost(window, |this: &mut Persona, window, cx| {
                    this.focus.focus(window, cx)
                })
                .detach();
                let name = cx.new(|cx| InputState::new(window, cx));
                cx.subscribe(&name, |this: &mut Persona, name, event, cx| {
                    if let InputEvent::Change = event {
                        let value = name.read(cx).value().to_string();
                        this.edit_from(Some(name.entity_id()), cx, |c| c.name = value);
                    }
                })
                .detach();
                // Another window may have switched the theme or changed a profile.
                cx.observe_global::<Settings>(|this: &mut Persona, cx| {
                    this.menu_bar.update(cx, |menu_bar, cx| menu_bar.reload(cx));
                    this.follow_profile(cx);
                    cx.notify();
                })
                .detach();
                let file = file.flatten();
                let icon = Image::from_bytes(
                    ImageFormat::Png,
                    include_bytes!("../assets/title.png").to_vec(),
                );
                let mut this = Persona {
                    saved: character.clone(),
                    character,
                    tab: Tab::first(file.as_ref()),
                    file,
                    ..Persona::empty(
                        number,
                        focus,
                        AppMenuBar::new(cx),
                        Arc::new(icon),
                        rules,
                        name,
                    )
                };
                this.show_names(window, cx);
                this
            });
            let weak = view.downgrade();
            window.on_window_should_close(cx, move |window, cx| {
                weak.update(cx, |this, cx| this.should_close(window, cx))
                    .unwrap_or(true)
            });
            window
                .observe_window_appearance(|_, cx| apply_theme(cx))
                .detach();
            // Deferred: the dialog needs the Root in place.
            let opened = view.downgrade();
            window.defer(cx, move |window, cx| {
                opened
                    .update(cx, |this, cx| this.meet_profile(window, cx))
                    .ok();
            });
            // Deferred: notifications need the Root in place.
            window.defer(cx, |window, cx| {
                for error in errors {
                    window.push_notification(Notification::error(error), cx);
                }
            });
            cx.new(|cx| Root::new(view, window, cx))
        },
    )
    .detach_and_log_err(cx);
}

/// `secondary` is Cmd on macOS and Ctrl elsewhere, which only `KeyBinding::load` resolves.
fn bind_shortcuts(cx: &mut App) {
    let shortcuts: [(&str, Box<dyn Action>); 12] = [
        ("secondary-n", Box::new(New)),
        ("secondary-o", Box::new(Open)),
        ("secondary-s", Box::new(Save)),
        ("secondary-shift-s", Box::new(SaveAs)),
        ("secondary-w", Box::new(Close)),
        ("secondary-p", Box::new(Print)),
        ("secondary-z", Box::new(Undo)),
        ("secondary-shift-z", Box::new(Redo)),
        ("secondary-y", Box::new(Redo)),
        ("secondary-,", Box::new(OpenSettings)),
        // Ctrl on macOS too, where Cmd+Tab changes the app.
        ("ctrl-tab", Box::new(NextTab)),
        ("ctrl-shift-tab", Box::new(PreviousTab)),
    ];
    let bindings = shortcuts.map(|(keys, action)| {
        KeyBinding::load(keys, action, None, false, None, cx).expect("the shortcut is valid")
    });
    cx.bind_keys(bindings);
}

const HEADING_FONT: &[u8] = include_bytes!("../../../data/play-sheet/fonts/DINish-SemiBold.ttf");

/// Without it headings fall back to one of the system's fonts.
fn add_heading_font(cx: &App) {
    if let Err(e) = cx.text_system().add_fonts(vec![HEADING_FONT.into()]) {
        log::error!("the heading font can't be loaded: {e}");
    }
}

/// Has to come before the app: the installer runs the app for its own steps, which end here.
fn run_installer_steps() {
    let mut app = VelopackApp::build();
    #[cfg(windows)]
    {
        let tell = |result: windows_registry::Result<()>| {
            if let Err(e) = result {
                log::error!(".psr5 files can't be associated: {e}");
            }
        };
        app = app
            .on_after_install_fast_callback(move |_| {
                let exe = std::env::current_exe().unwrap_or_default();
                tell(file_association::add(&exe));
            })
            .on_before_uninstall_fast_callback(move |_| tell(file_association::remove()));
    }
    app.run();
}

fn main() {
    log_file::start();
    run_installer_steps();
    gpui_platform::application()
        .with_assets(gpui_kit_assets::Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            gpui_component::init(cx);
            add_heading_font(cx);
            let (settings, problem) = Settings::load();
            cx.set_global(settings);
            apply_language(cx);
            // Before the menus, which show them.
            bind_shortcuts(cx);
            set_menus(cx, false);
            apply_theme(cx);
            let rules: SharedRules = Rules::load(&data_dir())
                .map(Arc::new)
                .map_err(|errors| errors.iter().map(ToString::to_string).collect());
            cx.set_global(Agents::new(rules.clone()));
            apply_agents(cx);
            let agents = cx.global::<Agents>().problem().cloned();
            let mut errors: Vec<_> = problem.into_iter().chain(agents).collect();
            let file = std::env::args_os().nth(1).and_then(|path| {
                let read = read_character(path.into(), rules.as_deref().ok());
                let (file, character) = read.map_err(|e| errors.push(e)).ok()?;
                Some((Some(file), character))
            });
            open_window(cx, rules, file, errors);
            cx.activate(true);
        });
}

/// The shipped rules and a point-buy human, for the tabs' tests.
#[cfg(test)]
fn rules_and_human() -> (Rules, Character) {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    let rules = Rules::load(data.as_ref()).unwrap();
    let c = Character::from_toml(
        "name = \"A\"\nmetatype = \"metatype/human\"\ncreation.method = \"point-buy\"",
    )
    .unwrap();
    (rules, c)
}

/// The same with this gear, as "gear = [...]".
#[cfg(test)]
fn with_gear(gear: &str) -> (Rules, Character) {
    let (rules, mut character) = rules_and_human();
    #[derive(serde::Deserialize)]
    struct Bag {
        gear: Vec<GearPick>,
    }
    character.gear = toml::from_str::<Bag>(gear).unwrap().gear;
    (rules, character)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_gets_a_name_that_windows_takes() {
        let named = |name| file_named(name, ".psr5").display().to_string();
        assert_eq!(named("AC/DC"), "AC-DC.psr5");
        assert_eq!(named("Zoë \"Z\" 2.0"), "Zoë -Z- 2.0.psr5");
        let ended = |path: &str| with_ending(path.into(), ".psr5").display().to_string();
        assert_eq!(ended("Hero"), "Hero.psr5");
        assert_eq!(ended("Hero 2.0"), "Hero 2.0.psr5");
        assert_eq!(ended("Hero.PSR5"), "Hero.PSR5");
    }

    #[test]
    fn tabs_go_round() {
        let shown = [Tab::Overview, Tab::Creation, Tab::Contacts];
        assert_eq!(tab_beside(&shown, Tab::Overview, 1), Tab::Creation);
        assert_eq!(tab_beside(&shown, Tab::Contacts, 1), Tab::Overview);
        assert_eq!(tab_beside(&shown, Tab::Overview, -1), Tab::Contacts);
    }
}
