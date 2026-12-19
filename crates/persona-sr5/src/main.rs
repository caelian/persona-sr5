use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{
    App, AppContext, Bounds, Context, Entity, FocusHandle, Hsla, Image, ImageFormat,
    InteractiveElement, IntoElement, Menu, MenuItem, ParentElement, PathPromptOptions, QuitMode,
    Render, StatefulInteractiveElement, Styled, TaskExt, Window, WindowBounds, WindowOptions,
    actions, div, img, px, size,
};
use gpui_component::{
    ActiveTheme, GlobalState, Root, StyledExt, TitleBar, WindowExt,
    description_list::DescriptionList, label::Label, menu::AppMenuBar, notification::Notification,
};
use persona_sr5_core::character::{Character, Creation, CreationReport, Initiative, Priorities};
use persona_sr5_core::rules::Rules;

actions!(persona, [Open, About]);

struct Persona {
    focus: FocusHandle,
    menu_bar: Entity<AppMenuBar>,
    rules: Result<Rules, Vec<String>>,
    character: Option<Character>,
}

impl Persona {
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
                this.update_in(cx, |this, window, cx| this.load(&path, window, cx))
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

    fn load(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let parsed = std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|text| Character::from_toml(&text).map_err(|e| e.to_string()));
        match parsed {
            Ok(character) => {
                window.set_window_title(&character.name);
                self.character = Some(character);
                cx.notify();
            }
            Err(e) => {
                let message = format!("{}: {e}", path.display());
                window.push_notification(Notification::error(message), cx);
            }
        }
    }
}

impl Render for Persona {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = match &self.character {
            Some(c) => format!("Persona - {}", c.name),
            None => "Persona".to_string(),
        };
        let body = match (&self.rules, &self.character) {
            (Err(errors), _) => {
                messages("Rules data failed to load", errors, cx.theme().danger).into_any_element()
            }
            (Ok(_), None) => div()
                .v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .child(Label::new("File > Open... a character"))
                .into_any_element(),
            (Ok(rules), Some(character)) => overview(rules, character, cx).into_any_element(),
        };
        div()
            .v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::open))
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
                    .overflow_y_scroll()
                    .p_4()
                    .child(body),
            )
    }
}

fn overview(rules: &Rules, character: &Character, cx: &App) -> impl IntoElement {
    let check = character.check(rules);
    let mut page = div().v_flex().gap_4().child(
        DescriptionList::new()
            .columns(1)
            .item("Name", character.name.clone(), 1)
            .item(
                "Metatype",
                rules
                    .text("en", "metatypes", &character.metatype)
                    .map_or(character.metatype.clone(), |t| t.name.clone()),
                1,
            )
            .item("Creation", creation(&character.creation), 1),
    );
    // Karma and the report assume valid references.
    if !check.is_empty() {
        return page.child(messages("Errors", &check, cx.theme().danger));
    }
    let CreationReport { errors, warnings } = character.creation_report(rules);
    if !errors.is_empty() {
        page = page.child(messages("Errors", &errors, cx.theme().danger));
    }
    if !warnings.is_empty() {
        page = page.child(messages("Warnings", &warnings, cx.theme().warning));
    }
    let karma = character.karma(rules);
    let (spent, available) = character.karma_budget(rules);
    let d = character.derived();
    let initiative = |i: &Initiative| format!("{} + {}D6", i.base, i.dice);
    page.child(
        DescriptionList::new()
            .columns(2)
            .item("Metatype Karma", karma.metatype.to_string(), 1)
            .item("Attributes", karma.attributes.to_string(), 1)
            .item("Active skills", karma.active_skills.to_string(), 1)
            .item("Specializations", karma.specializations.to_string(), 1)
            .item("Knowledge skills", karma.knowledge.to_string(), 1)
            .item("Contacts (before free)", karma.contacts.to_string(), 1)
            .item(
                "Positive qualities",
                karma.positive_qualities.to_string(),
                1,
            )
            .item(
                "Negative qualities",
                format!("-{}", karma.negative_qualities),
                1,
            )
            .item("Karma spent", format!("{spent} / {available}"), 2),
    )
    .child(
        DescriptionList::new()
            .columns(3)
            .item("Initiative", initiative(&d.initiative), 1)
            .item("Astral initiative", initiative(&d.astral_initiative), 1)
            .item("Overflow", d.overflow.to_string(), 1)
            .item("Physical limit", d.physical_limit.to_string(), 1)
            .item("Mental limit", d.mental_limit.to_string(), 1)
            .item("Social limit", d.social_limit.to_string(), 1)
            .item("Physical monitor", d.physical_monitor.to_string(), 1)
            .item("Stun monitor", d.stun_monitor.to_string(), 1)
            .item("Composure", d.composure.to_string(), 1)
            .item("Judge Intentions", d.judge_intentions.to_string(), 1)
            .item("Memory", d.memory.to_string(), 1)
            .item("Lift / carry", format!("{} / {} kg", d.lift, d.carry), 1)
            .item("Walk / run", format!("{} / {} m", d.walk, d.run), 1),
    )
}

fn creation(creation: &Creation) -> String {
    let (method, level, priorities) = match creation {
        Creation::PointBuy { level } => ("Point-buy", level, None),
        Creation::Priority { level, priorities } => ("Priority", level, Some(priorities)),
        Creation::SumToTen { level, priorities } => ("Sum to Ten", level, Some(priorities)),
    };
    let mut text = method.to_string();
    if let Some(level) = level {
        text += &format!(", {level:?}");
    }
    if let Some(Priorities {
        metatype,
        attributes,
        magic,
        skills,
        resources,
    }) = priorities
    {
        text += &format!(
            " (metatype {metatype:?}, attributes {attributes:?}, magic {magic:?}, \
             skills {skills:?}, resources {resources:?})"
        );
    }
    text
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

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            gpui_component::init(cx);
            cx.set_menus([
                Menu::new("File").items([MenuItem::action("Open...", Open)]),
                Menu::new("Help").items([MenuItem::action("About", About)]),
            ]);
            let menus = cx.get_menus().unwrap_or_default();
            GlobalState::global_mut(cx).set_app_menus(menus);
            let rules = Rules::load(&data_dir())
                .map_err(|errors| errors.iter().map(ToString::to_string).collect());
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..TitleBar::window_options()
                },
                |window, cx| {
                    let view = cx.new(|cx| {
                        let focus = cx.focus_handle();
                        focus.focus(window, cx);
                        Persona {
                            focus,
                            menu_bar: AppMenuBar::new(cx),
                            rules,
                            character: None,
                        }
                    });
                    window.set_window_title("Persona");
                    if let Some(path) = std::env::args_os().nth(1) {
                        let view = view.clone();
                        // Deferred: notifications need the Root in place.
                        window.defer(cx, move |window, cx| {
                            view.update(cx, |this, cx| this.load(Path::new(&path), window, cx));
                        });
                    }
                    cx.new(|cx| Root::new(view, window, cx))
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
