use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, AppContext, AsyncWindowContext, Bounds, Context, Div, Entity, FocusHandle,
    Hsla, Image, ImageFormat, InteractiveElement, IntoElement, Menu, MenuItem, ParentElement,
    PathPromptOptions, PromptLevel, QuitMode, Render, SharedString, StatefulInteractiveElement,
    Styled, TaskExt, WeakEntity, Window, WindowBounds, WindowOptions, actions, div, img, px, size,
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
    tab::TabBar,
};
use persona_sr5_core::character::{
    Character, Contact, Creation, CreationReport, Formula, Initiative, KnowledgeKind,
    KnowledgePick, LETTERS, Level, Magic, NATURAL, Priorities, Priority, RitualPick, SkillKey,
    SkillPick,
};
use persona_sr5_core::rules::{
    Attribute, FreeChoice, Rules, Skill, SkillCategory, SpellCategory, SpellVersion, Test,
};

actions!(persona, [New, Open, Save, SaveAs, About]);

type SharedRules = Arc<Result<Rules, Vec<String>>>;
/// One of the five priority columns.
type PriorityField = fn(&mut Priorities) -> &mut Priority;

struct Persona {
    focus: FocusHandle,
    menu_bar: Entity<AppMenuBar>,
    rules: SharedRules,
    character: Option<Character>,
    name: Entity<InputState>,
    /// One name input per knowledge pick / contact, in list order.
    knowledge_names: Vec<Entity<InputState>>,
    contact_names: Vec<Entity<InputState>>,
    path: Option<PathBuf>,
    dirty: bool,
    tab: usize,
}

impl Persona {
    /// A human point-buy character at the metatype minimums.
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
            creation: Creation::PointBuy { level: None },
            magic: None,
            attributes,
            attribute_points: BTreeMap::new(),
            skill_groups: BTreeMap::new(),
            skills: Vec::new(),
            knowledge: Vec::new(),
            contacts: Vec::new(),
            qualities: Vec::new(),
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
            open_window(cx, self.rules.clone(), Some(Ok((path, character))));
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
                let tabs = TabBar::new("tabs")
                    .selected_index(self.tab)
                    .on_click(cx.listener(|this, tab: &usize, _, cx| {
                        this.tab = *tab;
                        cx.notify();
                    }))
                    .children(["Overview", "Attributes", "Skills", "Contacts", "Magic"]);
                let page = match self.tab {
                    0 => overview(rules, character, &self.name, cx).into_any_element(),
                    1 => attributes(rules, character, cx).into_any_element(),
                    2 => skills(rules, character, &self.knowledge_names, cx).into_any_element(),
                    3 => contacts(rules, character, &self.contact_names, cx).into_any_element(),
                    _ => magic(rules, character, cx).into_any_element(),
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
                    .overflow_y_scroll()
                    .p_4()
                    .child(body),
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

fn overview(
    rules: &Rules,
    character: &Character,
    name: &Entity<InputState>,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let check = character.check(rules);
    let metatypes = rules
        .metatypes
        .iter()
        .map(|m| (display_name(rules, "metatypes", &m.id), m.id.clone()))
        .collect();
    let (method, level, priorities) = match &character.creation {
        Creation::PointBuy { level } => (POINT_BUY, *level, None),
        Creation::Priority { level, priorities } => (PRIORITY, *level, Some(*priorities)),
        Creation::SumToTen { level, priorities } => (SUM_TO_TEN, *level, Some(*priorities)),
    };
    let methods = [POINT_BUY, PRIORITY, SUM_TO_TEN]
        .map(|m| (m.to_string(), rules_action(move |r, c| set_method(r, c, m))))
        .to_vec();
    let mut basics = DescriptionList::new()
        .columns(1)
        .item("Name", Input::new(name).into_any_element(), 1)
        .item(
            "Metatype",
            select(
                "metatype",
                display_name(rules, "metatypes", &character.metatype),
                metatypes,
                cx,
                |c, id| c.metatype = id,
            ),
            1,
        )
        .item(
            "Creation method",
            menu("method", method.into(), methods, cx),
            1,
        );
    // Point-buy has neither play levels nor priorities.
    if let Some(priorities) = priorities {
        let levels = [Level::Street, Level::Standard, Level::Prime]
            .map(|l| (format!("{l:?}"), l))
            .to_vec();
        let level = select(
            "level",
            format!("{:?}", level.unwrap_or(Level::Standard)),
            levels,
            cx,
            |c, l| *creation_parts(&mut c.creation).0 = (l != Level::Standard).then_some(l),
        );
        let fields: [(&str, PriorityField); 5] = [
            ("Metatype", |p| &mut p.metatype),
            ("Attributes", |p| &mut p.attributes),
            ("Magic", |p| &mut p.magic),
            ("Skills", |p| &mut p.skills),
            ("Resources", |p| &mut p.resources),
        ];
        let mut row = div().h_flex().gap_2();
        for (label, field) in fields {
            let mut copy = priorities;
            let current = *field(&mut copy);
            let letters = LETTERS
                .map(|letter| {
                    let action = rules_action(move |r, c| set_priority(r, c, field, letter));
                    (format!("{letter:?}"), action)
                })
                .to_vec();
            row = row.child(label).child(menu(
                format!("priority-{label}"),
                format!("{current:?}"),
                letters,
                cx,
            ));
        }
        basics = basics
            .item("Play level", level, 1)
            .item("Priorities", row.into_any_element(), 1);
    }
    let mut page = div().v_flex().gap_4().child(basics);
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
    let d = character.derived(rules);
    let test = |t| {
        let pool = character.test_pool(rules, t);
        let mut text = (pool.base + pool.modifier).to_string();
        for (condition, dice) in &pool.conditional {
            text += &format!(
                "; {dice:+} {}",
                display_name(rules, "conditions", condition)
            );
        }
        text
    };
    let initiative = |i: &Initiative| format!("{} + {}D6", i.base, i.dice);
    let mut wounds = format!("-1 per {} boxes", d.wound_interval);
    if d.wound_boxes_ignored > 0 {
        wounds += &format!(", {} ignored", d.wound_boxes_ignored);
    }
    let situational = character
        .situational_dice(rules)
        .iter()
        .map(|(condition, dice)| {
            format!("{dice:+} {}", display_name(rules, "conditions", condition))
        })
        .collect::<Vec<_>>()
        .join("; ");
    let situational = if situational.is_empty() {
        "none".into()
    } else {
        situational
    };
    let mut stats = DescriptionList::new()
        .columns(3)
        .item("Initiative", initiative(&d.initiative), 1)
        .item("Astral initiative", initiative(&d.astral_initiative), 1)
        .item("Overflow", d.overflow.to_string(), 1)
        .item("Physical limit", d.physical_limit.to_string(), 1)
        .item("Mental limit", d.mental_limit.to_string(), 1)
        .item("Social limit", d.social_limit.to_string(), 1)
        .item("Physical monitor", d.physical_monitor.to_string(), 1)
        .item("Stun monitor", d.stun_monitor.to_string(), 1)
        .item("Composure", test(Test::Composure), 1)
        .item("Judge Intentions", test(Test::JudgeIntentions), 1)
        .item("Memory", test(Test::Memory), 1)
        .item("Damage Resistance", test(Test::DamageResistance), 1)
        .item("Toxin Resistance", test(Test::ToxinResistance), 1)
        .item("Surprise (3)", test(Test::Surprise), 1);
    if character.qualities.iter().any(|q| q.id == "unsteady-hands") {
        stats = stats.item("Unsteady Hands (4)", test(Test::UnsteadyHands), 1);
    }
    page.child(
        DescriptionList::new()
            .columns(2)
            .item("Metatype Karma", karma.metatype.to_string(), 1)
            .item("Magic type", karma.magic_type.to_string(), 1)
            .item("Spells", karma.spells.to_string(), 1)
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
        stats
            .item("Lift / carry", format!("{} / {} kg", d.lift, d.carry), 1)
            .item("Walk / run", format!("{} / {} m", d.walk, d.run), 1)
            .item("Armor", d.armor.to_string(), 1)
            .item("Reach", d.reach.to_string(), 1)
            .item(
                "Biofeedback filtering",
                d.biofeedback_filtering.to_string(),
                1,
            )
            .item("Wound modifier", wounds, 1)
            .item("Notoriety", d.notoriety.to_string(), 1)
            .item("Situational dice", situational, 3),
    )
}

fn attributes(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> impl IntoElement {
    let Some(metatype) = rules.metatypes.iter().find(|m| m.id == character.metatype) else {
        return div().child(Label::new("Unknown metatype"));
    };
    let with_points = !matches!(character.creation, Creation::PointBuy { .. });
    let mut header = div()
        .h_flex()
        .font_semibold()
        .child(cell(120.0).child("Attribute"))
        .child(cell(120.0).child("Rating"));
    if with_points {
        header = header.child(cell(120.0).child("Points"));
    }
    let mut table = div()
        .v_flex()
        .gap_1()
        .child(header.child(cell(80.0).child("Karma")));
    // Magic/Resonance starts at the magic type's rating; no row while the type is unavailable.
    let magic = character
        .magic_start(rules)
        .and_then(|(a, start)| Some((a, start, character.attribute_max(rules, a)?)));
    let rows = NATURAL
        .into_iter()
        .map(|a| {
            let range = metatype.attributes.get(a).unwrap();
            let max = character.attribute_max(rules, a).unwrap_or(range.max);
            (a, range.min, max)
        })
        .chain(magic);
    for (attribute, min, max) in rows {
        let rating = character.attributes.get(&attribute).copied().unwrap_or(min);
        let points = character
            .attribute_points
            .get(&attribute)
            .copied()
            .unwrap_or(0);
        let mut row = div()
            .h_flex()
            .child(cell(120.0).child(format!("{attribute:?}")))
            .child(cell(120.0).child(stepper(
                format!("{attribute:?}-rating"),
                rating,
                min..=max,
                cx,
                move |c, rating| set_attribute(c, attribute, min, rating),
            )));
        if with_points {
            row = row.child(cell(120.0).child(stepper(
                format!("{attribute:?}-points"),
                points,
                0..=rating.saturating_sub(min),
                cx,
                move |c, points| set_or_remove(&mut c.attribute_points, attribute, points),
            )));
        }
        table = table.child(
            row.child(cell(80.0).child(character.attribute_karma(rules, attribute).to_string())),
        );
    }
    table
}

/// Lowering a rating clamps its points; nothing else is adjusted.
fn set_attribute(character: &mut Character, attribute: Attribute, min: u8, rating: u8) {
    character.attributes.insert(attribute, rating);
    let points = character
        .attribute_points
        .get(&attribute)
        .copied()
        .unwrap_or(0);
    set_or_remove(
        &mut character.attribute_points,
        attribute,
        points.min(rating.saturating_sub(min)),
    );
}

const CATEGORIES: [SkillCategory; 7] = [
    SkillCategory::Combat,
    SkillCategory::Physical,
    SkillCategory::Social,
    SkillCategory::Magical,
    SkillCategory::Resonance,
    SkillCategory::Technical,
    SkillCategory::Vehicle,
];

fn skills(
    rules: &Rules,
    character: &Character,
    knowledge_names: &[Entity<InputState>],
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let with_points = !matches!(character.creation, Creation::PointBuy { .. });
    let max = rules.creation.active_skill_max;
    let mut page = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child("Skill groups"));
    for group in &rules.skill_groups {
        let id = group.id.clone();
        let members: Vec<&Skill> = rules.members(&id).collect();
        let ratings = members
            .iter()
            .map(|m| character.skill_rating(rules, &m.id, None));
        let (low, high) = (
            ratings.clone().min().unwrap_or(0),
            ratings.max().unwrap_or(0),
        );
        let rating = if with_points {
            character.group_rating(rules, &id)
        } else {
            low
        };
        // A rated group stays visible so it can be lowered; creation_report flags it.
        if rating == 0
            && !(character.group_available(rules, &id)
                && members.iter().all(|m| character.skill_available(rules, m)))
        {
            continue;
        }
        let free = character.free_group_rating(rules, &id);
        let label = name_cell(display_name(rules, "skill-groups", &id), free, cx);
        let editor = if with_points {
            stepper(
                format!("group-{id}"),
                rating,
                free..=max,
                cx,
                move |c, rating| {
                    let bought = if rating > free { rating } else { 0 };
                    set_or_remove(&mut c.skill_groups, id.clone(), bought)
                },
            )
            .into_any_element()
        } else {
            // Point-buy has no group ratings: shift every member skill by one.
            let members: Vec<String> = members.iter().map(|s| s.id.clone()).collect();
            stepper(
                format!("group-{id}"),
                low,
                0..=max.saturating_sub(high - low),
                cx,
                move |c, to| {
                    for member in &members {
                        edit_skill(c, member, None, 0, |p| p.rating = p.rating + to - low);
                    }
                },
            )
            .into_any_element()
        };
        page = page.child(div().h_flex().child(label).child(editor));
    }
    page = page.child(knowledge(rules, character, knowledge_names, cx));
    let mut header = div()
        .h_flex()
        .pt_4()
        .font_semibold()
        .child(cell(200.0).child("Skill"))
        .child(cell(120.0).child("Rating"));
    if with_points {
        header = header.child(cell(120.0).child("Points"));
    }
    header = header.child(cell(200.0).child("Specialization"));
    if with_points {
        header = header.child(cell(120.0).child("Spec. points"));
    }
    page = page.child(header);
    for category in CATEGORIES {
        let shown: Vec<&Skill> = rules
            .skills
            .iter()
            .filter(|s| s.category == category)
            .filter(|s| {
                character.skill_available(rules, s) || character.skills.iter().any(|p| p.id == s.id)
            })
            .collect();
        if shown.is_empty() {
            continue;
        }
        page = page.child(div().pt_2().font_semibold().child(format!("{category:?}")));
        for skill in shown {
            let id = &skill.id;
            if !skill.specific {
                page = page.child(skill_row(rules, character, skill, None, with_points, cx));
            }
            for pick in character
                .skills
                .iter()
                .filter(|p| &p.id == id && p.detail.is_some())
            {
                page = page.child(skill_row(
                    rules,
                    character,
                    skill,
                    pick.detail.clone(),
                    with_points,
                    cx,
                ));
            }
            if skill.specific {
                let id = id.clone();
                let title =
                    SharedString::from(format!("Add {}", display_name(rules, "skills", &id)));
                page = page.child(
                    div()
                        .h_flex()
                        .child(cell(200.0).child(display_name(rules, "skills", &id)))
                        .child(
                            Button::new(SharedString::from(format!("{id}-add")))
                                .label("Add...")
                                .small()
                                .compact()
                                .on_click(cx.listener(move |_, _, window, cx| {
                                    let id = id.clone();
                                    ask_text(title.clone(), window, cx, move |c, detail| {
                                        // An existing detail is reused, never listed twice.
                                        edit_skill(c, &id, Some(&detail), 0, |p| {
                                            p.rating = p.rating.max(1)
                                        })
                                    });
                                })),
                        ),
                );
            }
        }
    }
    page
}

/// One active-skill row; `detail` picks the exotic "(specific)" pick.
fn skill_row(
    rules: &Rules,
    character: &Character,
    skill: &Skill,
    detail: Option<String>,
    with_points: bool,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let id = &skill.id;
    let max = character.skill_max(rules, SkillKey::Active(id, detail.as_deref()));
    let text = rules.text("en", "skills", id);
    let spec_name = |s: &String| {
        text.and_then(|t| t.specializations.get(s))
            .unwrap_or(s)
            .clone()
    };
    let free = character.free_skill_rating(rules, id);
    let group = skill
        .group
        .as_ref()
        .map_or(0, |g| character.group_rating(rules, g));
    let floor = group.max(free);
    // Core p.88: no skill or specialization points on a member of a rated group;
    // points already there stay lowerable and creation_report names them.
    let points_max = |max: u8| if group > 0 { 0 } else { max };
    let pick = character
        .skills
        .iter()
        .find(|p| &p.id == id && p.detail == detail);
    let rating = pick.map_or(floor, |p| p.rating);
    let specs = pick.map_or(0, |p| {
        p.specializations.len() + p.custom_specializations.len()
    }) as u8;
    let set = |f: fn(&mut SkillPick, u8)| {
        let (id, detail) = (id.clone(), detail.clone());
        move |c: &mut Character, value: u8| {
            edit_skill(c, &id, detail.as_deref(), floor, |p| f(p, value))
        }
    };
    let name = display_name(rules, "skills", id);
    let key = format!("{id}-{}", detail.as_deref().unwrap_or_default());
    let mut row = div()
        .h_flex()
        .child(name_cell(
            match &detail {
                Some(d) => format!("{name} ({d})"),
                None => name,
            },
            free,
            cx,
        ))
        .child(cell(120.0).child(stepper(
            format!("{key}-rating"),
            rating,
            floor..=max,
            cx,
            set(|p, v| p.rating = v),
        )));
    if with_points {
        row = row.child(cell(120.0).child(stepper(
            format!("{key}-points"),
            pick.map_or(0, |p| p.points),
            0..=points_max(rating.saturating_sub(floor)),
            cx,
            set(|p, v| p.points = v),
        )));
    }
    let mut spec = cell(200.0);
    if rating > 0 {
        let label = pick
            .and_then(|p| {
                p.specializations
                    .first()
                    .map(spec_name)
                    .or_else(|| p.custom_specializations.first().cloned())
            })
            .unwrap_or("None".to_string());
        // At creation a skill takes one specialization, so every choice replaces it.
        let choose = |listed: Option<String>| -> MenuAction {
            let (id, detail) = (id.clone(), detail.clone());
            Rc::new(
                move |this: &mut Persona, _: &mut Window, cx: &mut Context<Persona>| {
                    let listed = listed.clone();
                    this.edit(cx, |c| {
                        edit_skill(c, &id, detail.as_deref(), floor, |p| {
                            p.specializations = listed.into_iter().collect();
                            p.custom_specializations.clear();
                        })
                    })
                },
            )
        };
        let custom: MenuAction = {
            let (id, detail) = (id.clone(), detail.clone());
            Rc::new(
                move |_: &mut Persona, window: &mut Window, cx: &mut Context<Persona>| {
                    let (id, detail) = (id.clone(), detail.clone());
                    ask_text("Specialization", window, cx, move |c, spec| {
                        edit_skill(c, &id, detail.as_deref(), floor, |p| {
                            p.specializations.clear();
                            p.custom_specializations = vec![spec];
                        })
                    });
                },
            )
        };
        let items = std::iter::once(("None".to_string(), choose(None)))
            .chain(
                skill
                    .specializations
                    .iter()
                    .map(|s| (spec_name(s), choose(Some(s.clone())))),
            )
            .chain(std::iter::once(("Custom...".to_string(), custom)))
            .collect();
        spec = spec.child(menu(format!("{key}-spec"), label, items, cx));
    }
    row = row.child(spec);
    if with_points {
        row = row.child(cell(120.0).child(stepper(
            format!("{key}-spec-points"),
            pick.map_or(0, |p| p.specialization_points),
            0..=points_max(specs),
            cx,
            set(|p, v| p.specialization_points = v),
        )));
    }
    row
}

/// Dialog with one text input; OK hands the trimmed text, if any, to `set`.
fn ask_text(
    title: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut Context<Persona>,
    set: impl Fn(&mut Character, String) + 'static,
) {
    let input = cx.new(|cx| InputState::new(window, cx));
    let entity = cx.entity();
    let (title, set) = (title.into(), Rc::new(set));
    input.update(cx, |input, cx| input.focus(window, cx));
    window.open_dialog(cx, move |dialog, _, _| {
        let field = Input::new(&input);
        let (input, entity, set) = (input.clone(), entity.clone(), set.clone());
        dialog
            .title(title.clone())
            .child(field)
            .footer(
                Button::new("ok")
                    .label("OK")
                    .on_click(move |_, window, cx| {
                        let text = input.read(cx).value().trim().to_string();
                        if !text.is_empty() {
                            entity.update(cx, |this, cx| this.edit(cx, |c| set(c, text)));
                        }
                        window.close_dialog(cx);
                    }),
            )
    });
}

const KINDS: [KnowledgeKind; 5] = [
    KnowledgeKind::Street,
    KnowledgeKind::Academic,
    KnowledgeKind::Professional,
    KnowledgeKind::Interest,
    KnowledgeKind::Language,
];

/// Knowledge and language skills; points come from the free pool in every method.
fn knowledge(
    rules: &Rules,
    character: &Character,
    names: &[Entity<InputState>],
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let mut section = div()
        .v_flex()
        .gap_1()
        .pt_4()
        .child(div().font_semibold().child("Knowledge skills"))
        .child(
            div()
                .h_flex()
                .font_semibold()
                .child(cell(200.0).child("Name"))
                .child(cell(140.0).child("Kind"))
                .child(cell(100.0).child("Native"))
                .child(cell(120.0).child("Rating"))
                .child(cell(120.0).child("Points")),
        );
    let kinds: Vec<_> = KINDS.map(|k| (format!("{k:?}"), k)).to_vec();
    let natives_full = character.knowledge.iter().filter(|k| k.native).count()
        >= usize::from(character.native_languages_max(rules));
    for (i, (k, name)) in character.knowledge.iter().zip(names).enumerate() {
        let mut row = div()
            .h_flex()
            .child(cell(200.0).pr_2().child(Input::new(name)))
            .child(cell(140.0).child(select(
                format!("knowledge-{i}-kind"),
                format!("{:?}", k.kind),
                kinds.clone(),
                cx,
                move |c, kind| edit_knowledge(c, i, |k| k.kind = kind),
            )));
        let mut native = cell(100.0);
        if k.kind == KnowledgeKind::Language {
            let entity = cx.entity();
            native = native.child(
                Checkbox::new(SharedString::from(format!("knowledge-{i}-native")))
                    .checked(k.native)
                    .disabled(!k.native && natives_full)
                    .on_click(move |&on, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.edit(cx, |c| edit_knowledge(c, i, |k| k.native = on))
                        })
                    }),
            );
        }
        row = row.child(native);
        if let Some(rating) = k.rating {
            row = row
                .child(cell(120.0).child(stepper(
                    format!("knowledge-{i}-rating"),
                    rating,
                    1..=character.skill_max(rules, SkillKey::Knowledge(&k.name)),
                    cx,
                    move |c, v| edit_knowledge(c, i, |k| k.rating = Some(v)),
                )))
                .child(cell(120.0).child(stepper(
                    format!("knowledge-{i}-points"),
                    k.points,
                    0..=rating,
                    cx,
                    move |c, v| edit_knowledge(c, i, |k| k.points = v),
                )));
        } else {
            row = row.child(cell(240.0));
        }
        section = section.child(row.child(remove_button(
            format!("knowledge-{i}-remove"),
            cx,
            move |this, cx| {
                this.knowledge_names.remove(i);
                this.edit(cx, |c| {
                    c.knowledge.remove(i);
                })
            },
        )));
    }
    section.child(add_button(
        "knowledge-add",
        "Add knowledge skill",
        cx,
        |this, window, cx| {
            this.knowledge_names
                .push(row_input(String::new(), KNOWLEDGE_NAME, window, cx));
            this.edit(cx, |c| {
                c.knowledge.push(KnowledgePick {
                    name: String::new(),
                    kind: KnowledgeKind::Street,
                    rating: Some(1),
                    points: 0,
                    native: false,
                })
            });
        },
    ))
}

/// Only a language can be native, and a native language has neither rating nor points.
fn edit_knowledge(character: &mut Character, i: usize, change: impl FnOnce(&mut KnowledgePick)) {
    let Some(k) = character.knowledge.get_mut(i) else {
        return;
    };
    change(k);
    k.native &= k.kind == KnowledgeKind::Language;
    if k.native {
        k.rating = None;
        k.points = 0;
    } else if k.rating.is_none() {
        k.rating = Some(1);
    }
}

/// Magic type, aspect and what the magic priority gives for free.
fn magic(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> impl IntoElement {
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let types = std::iter::once(("None".to_string(), None))
        .chain(
            rules
                .magic_types
                .iter()
                .map(|t| (name("magic-types", &t.id), Some(t.id.clone()))),
        )
        .map(|(label, id)| {
            let action = rules_action(move |r, c| set_magic_type(r, c, id.clone()));
            (label, action)
        })
        .collect();
    let current = character.magic.as_ref();
    let mut list = DescriptionList::new().columns(1).item(
        "Magic type",
        menu(
            "magic-type",
            current.map_or("None".to_string(), |m| name("magic-types", &m.kind)),
            types,
            cx,
        ),
        1,
    );
    let Some(magic) = current else {
        return div().v_flex().gap_4().child(list);
    };
    let kind = rules.magic_types.iter().find(|t| t.id == magic.kind);
    if let Some(kind) = kind.filter(|k| !k.aspects.is_empty()) {
        let aspects = kind
            .aspects
            .iter()
            .map(|a| {
                let aspect = a.clone();
                let action = rules_action(move |r, c| {
                    let before = magic_start(r, c);
                    if let Some(m) = &mut c.magic {
                        m.aspect = Some(aspect.clone());
                    }
                    fit_magic(r, c, before);
                });
                (name("skill-groups", a), action)
            })
            .collect();
        let label = magic
            .aspect
            .as_ref()
            .map_or("None".to_string(), |a| name("skill-groups", a));
        list = list.item("Aspect", menu("aspect", label, aspects, cx), 1);
    }
    let option = character.magic_option(rules);
    if let Some(o) = option.filter(|o| o.complex_forms > 0) {
        list = list.item("Free complex forms", o.complex_forms.to_string(), 1);
    }
    // Ruling (user): each list needs the skill that uses it; learned ones stay
    // listed after a type change so they can be removed.
    let available = |skill: &str| {
        rules
            .skills
            .iter()
            .find(|s| s.id == skill)
            .is_some_and(|s| character.skill_available(rules, s))
    };
    let lists = [
        (
            ("Spells", "Add spell"),
            "spellcasting",
            &magic.spells,
            SPELLS,
        ),
        (
            ("Preparations", "Add preparation"),
            "alchemy",
            &magic.preparations,
            PREPARATIONS,
        ),
    ]
    .map(|(titles, skill, learned, list)| (titles, available(skill), learned, list));
    let rituals = available("ritual-spellcasting");
    let learned = magic.spells.len() + magic.preparations.len() + magic.rituals.len();
    if learned > 0 || rituals || lists.iter().any(|l| l.1) {
        let magic_rating = character.attributes.get(&Attribute::Magic).copied();
        let max =
            usize::from(magic_rating.unwrap_or(0)) * usize::from(rules.creation.spells_per_magic);
        let free = option.map_or(0, |o| o.spells);
        list = list.item(
            "Spells, rituals, preparations",
            format!("learned {learned}, free {free}, at most {max}"),
            1,
        );
    }
    if let Some(aspect) = &magic.aspect {
        let free = character.free_group_rating(rules, aspect);
        if free > 0 {
            let group = format!("{} {free}", name("skill-groups", aspect));
            list = list.item("Free skill group", group, 1);
        }
    }
    let mut page = div().v_flex().gap_4().child(list);
    if let Some(choice) = option.and_then(|o| o.free_skills.as_ref()) {
        page = page.child(free_skills(rules, character, magic, choice, cx));
    }
    for (titles, available, learned, list) in lists {
        if available || !learned.is_empty() {
            page = page.child(formulae(rules, titles, available, learned, list, cx));
        }
    }
    if rituals || !magic.rituals.is_empty() {
        page = page.child(ritual_list(rules, rituals, &magic.rituals, cx));
    }
    page
}

/// The magic option's free skills, with Add and Remove.
fn free_skills(
    rules: &Rules,
    character: &Character,
    magic: &Magic,
    choice: &FreeChoice,
    cx: &mut Context<Persona>,
) -> Div {
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let mut section = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child(format!(
            "Free skills ({} of {}) at rating {}",
            magic.free_skills.len(),
            choice.count,
            choice.rating
        )));
    for (i, id) in magic.free_skills.iter().enumerate() {
        let label = name("skills", id);
        section = section.child(magic_row(label, format!("free-skill-{i}"), cx, move |m| {
            m.free_skills.remove(i);
        }));
    }
    // A free skill names one pick, so an exotic skill needs exactly one detail.
    let free = choice.rating;
    let candidates: Vec<_> = rules
        .skills
        .iter()
        .filter(|s| {
            character.free_skill_allowed(rules, &s.id)
                && (!s.specific || character.skills.iter().filter(|p| p.id == s.id).count() == 1)
        })
        .map(|s| {
            let rating = free.max(character.skill_rating(rules, &s.id, None));
            (name("skills", &s.id), (s.id.clone(), rating))
        })
        .collect();
    if !candidates.is_empty() {
        section = section.child(div().h_flex().child(select(
            "free-skill-add",
            "Add free skill".to_string(),
            candidates,
            cx,
            move |c, (id, rating)| add_free_skill(c, id, rating, free),
        )));
    }
    section
}

type FormulaList = fn(&mut Magic) -> &mut Vec<Formula>;
const SPELLS: FormulaList = |m| &mut m.spells;
const PREPARATIONS: FormulaList = |m| &mut m.preparations;

const SPELL_CATEGORIES: [SpellCategory; 5] = [
    SpellCategory::Combat,
    SpellCategory::Detection,
    SpellCategory::Health,
    SpellCategory::Illusion,
    SpellCategory::Manipulation,
];

/// Learned spells or preparations; each version of a spell is learned on its own.
fn formulae(
    rules: &Rules,
    (title, add_label): (&'static str, &'static str),
    available: bool,
    learned: &[Formula],
    list: FormulaList,
    cx: &mut Context<Persona>,
) -> Div {
    let name = |id: &str| display_name(rules, "spells", id);
    let mut section = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child(title));
    for (i, f) in learned.iter().enumerate() {
        let version = f.attribute.map(|a| format!("{a:?}")).or(f.detail.clone());
        let label = match version {
            Some(v) => format!("{} ({v})", name(&f.id)),
            None => name(&f.id),
        };
        section = section.child(magic_row(label, format!("{title}-{i}"), cx, move |m| {
            list(m).remove(i);
        }));
    }
    if !available {
        return section;
    }
    let add = |formula: Formula| -> MenuAction {
        Rc::new(move |this, _, cx| {
            let formula = formula.clone();
            this.edit(cx, |c| learn(c, list, formula))
        })
    };
    let categories = SPELL_CATEGORIES
        .into_iter()
        .filter_map(|category| {
            let spells: Vec<Node> = rules
                .spells
                .iter()
                .filter(|s| s.category == category)
                .filter_map(|s| {
                    let label = name(&s.id);
                    let known = |a: Option<Attribute>| {
                        learned.iter().any(|f| f.id == s.id && f.attribute == a)
                    };
                    let formula = |attribute, detail| Formula {
                        id: s.id.clone(),
                        attribute,
                        detail,
                    };
                    match s.version {
                        None => (!known(None)).then(|| Node::Item(label, add(formula(None, None)))),
                        Some(SpellVersion::Attribute) => {
                            let versions: Vec<Node> = NATURAL
                                .into_iter()
                                .filter(|&a| a != Attribute::Edge && !known(Some(a)))
                                .map(|a| Node::Item(format!("{a:?}"), add(formula(Some(a), None))))
                                .collect();
                            (!versions.is_empty()).then(|| Node::Sub(label, versions))
                        }
                        Some(SpellVersion::Detail) => {
                            let (base, title) = (formula(None, None), format!("Add {label}"));
                            let ask: MenuAction = Rc::new(move |_, window, cx| {
                                let base = base.clone();
                                ask_text(title.clone(), window, cx, move |c, detail| {
                                    let mut formula = base.clone();
                                    formula.detail = Some(detail);
                                    learn(c, list, formula)
                                })
                            });
                            Some(Node::Item(format!("{label}..."), ask))
                        }
                    }
                })
                .collect();
            (!spells.is_empty()).then(|| Node::Sub(format!("{category:?}"), spells))
        })
        .collect();
    let id = format!("{title}-add");
    section.child(
        div()
            .h_flex()
            .child(tree_menu(id, add_label.into(), categories, cx)),
    )
}

/// Adds the formula unless that version is already learned.
fn learn(c: &mut Character, list: FormulaList, formula: Formula) {
    if let Some(m) = &mut c.magic {
        let learned = list(m);
        if !learned.contains(&formula) {
            learned.push(formula);
        }
    }
}

fn ritual_list(
    rules: &Rules,
    available: bool,
    learned: &[RitualPick],
    cx: &mut Context<Persona>,
) -> Div {
    let name = |id: &str| display_name(rules, "rituals", id);
    let mut section = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child("Rituals"));
    for (i, pick) in learned.iter().enumerate() {
        section = section.child(magic_row(
            name(&pick.id),
            format!("ritual-{i}"),
            cx,
            move |m| {
                m.rituals.remove(i);
            },
        ));
    }
    let candidates: Vec<_> = rules
        .rituals
        .iter()
        .filter(|r| available && !learned.iter().any(|p| p.id == r.id))
        .map(|r| (name(&r.id), r.id.clone()))
        .collect();
    if !candidates.is_empty() {
        section = section.child(div().h_flex().child(select(
            "ritual-add",
            "Add ritual".to_string(),
            candidates,
            cx,
            |c, id| {
                if let Some(m) = &mut c.magic {
                    m.rituals.push(RitualPick { id });
                }
            },
        )));
    }
    section
}

/// A Magic tab list row: name and Remove.
fn magic_row(
    label: String,
    id: String,
    cx: &mut Context<Persona>,
    remove: impl Fn(&mut Magic) + 'static,
) -> impl IntoElement {
    div()
        .h_flex()
        .child(cell(300.0).child(label))
        .child(remove_button(
            format!("{id}-remove"),
            cx,
            move |this, cx| {
                this.edit(cx, |c| {
                    if let Some(m) = &mut c.magic {
                        remove(m);
                    }
                })
            },
        ))
}

/// Connection and Loyalty together stay within the creation limit.
fn contacts(
    rules: &Rules,
    character: &Character,
    names: &[Entity<InputState>],
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let max = rules.creation.contact_karma_max as u8;
    let mut page = div().v_flex().gap_1().child(
        div()
            .h_flex()
            .font_semibold()
            .child(cell(200.0).child("Name"))
            .child(cell(120.0).child("Connection"))
            .child(cell(120.0).child("Loyalty")),
    );
    for (i, (contact, name)) in character.contacts.iter().zip(names).enumerate() {
        let edit = |f: fn(&mut Contact, u8)| {
            move |c: &mut Character, v: u8| {
                if let Some(contact) = c.contacts.get_mut(i) {
                    f(contact, v)
                }
            }
        };
        page = page.child(
            div()
                .h_flex()
                .child(cell(200.0).pr_2().child(Input::new(name)))
                .child(cell(120.0).child(stepper(
                    format!("contact-{i}-connection"),
                    contact.connection,
                    1..=max.saturating_sub(contact.loyalty),
                    cx,
                    edit(|c, v| c.connection = v),
                )))
                .child(cell(120.0).child(stepper(
                    format!("contact-{i}-loyalty"),
                    contact.loyalty,
                    1..=max.saturating_sub(contact.connection),
                    cx,
                    edit(|c, v| c.loyalty = v),
                )))
                .child(remove_button(
                    format!("contact-{i}-remove"),
                    cx,
                    move |this, cx| {
                        this.contact_names.remove(i);
                        this.edit(cx, |c| {
                            c.contacts.remove(i);
                        })
                    },
                )),
        );
    }
    page.child(add_button(
        "contact-add",
        "Add contact",
        cx,
        |this, window, cx| {
            this.contact_names
                .push(row_input(String::new(), CONTACT_NAME, window, cx));
            this.edit(cx, |c| {
                c.contacts.push(Contact {
                    name: String::new(),
                    connection: 1,
                    loyalty: 1,
                })
            });
        },
    ))
}

fn cell(width: f32) -> Div {
    div().w(px(width))
}

/// A 200 px name cell, with a "free N" mark for free priority skills and groups.
fn name_cell(name: String, free: u8, cx: &App) -> Div {
    let mut cell = cell(200.0).h_flex().gap_2().child(name);
    if free > 0 {
        cell = cell.child(
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(format!("free {free}")),
        );
    }
    cell
}

/// The English name from the language files, or the id when there is none.
fn display_name(rules: &Rules, category: &str, id: &str) -> String {
    rules
        .text("en", category, id)
        .map_or(id.to_string(), |t| t.name.clone())
}

/// Zero means "not bought", so it is stored as no entry.
fn set_or_remove<K: Ord>(map: &mut BTreeMap<K, u8>, key: K, value: u8) {
    if value == 0 {
        map.remove(&key);
    } else {
        map.insert(key, value);
    }
}

fn add_button(
    id: &'static str,
    label: &'static str,
    cx: &mut Context<Persona>,
    add: impl Fn(&mut Persona, &mut Window, &mut Context<Persona>) + 'static,
) -> impl IntoElement {
    div().h_flex().child(
        Button::new(id)
            .label(label)
            .small()
            .on_click(cx.listener(move |this, _, window, cx| add(this, window, cx))),
    )
}

fn remove_button(
    id: String,
    cx: &mut Context<Persona>,
    remove: impl Fn(&mut Persona, &mut Context<Persona>) + 'static,
) -> impl IntoElement {
    Button::new(SharedString::from(id))
        .label("Remove")
        .small()
        .compact()
        .on_click(cx.listener(move |this, _, _, cx| remove(this, cx)))
}

/// Which list a row input belongs to: its inputs and how to rename row `i`.
type RowList = (
    fn(&Persona) -> &[Entity<InputState>],
    fn(&mut Character, usize, String),
);

/// Qualities naming the knowledge skill follow the rename.
const KNOWLEDGE_NAME: RowList = (
    |p| &p.knowledge_names,
    |c, i, value| {
        let Some(k) = c.knowledge.get_mut(i) else {
            return;
        };
        let old = std::mem::replace(&mut k.name, value);
        for q in &mut c.qualities {
            if q.knowledge.as_ref() == Some(&old) {
                q.knowledge = Some(k.name.clone());
            }
        }
    },
);
const CONTACT_NAME: RowList = (
    |p| &p.contact_names,
    |c, i, value| {
        if let Some(k) = c.contacts.get_mut(i) {
            k.name = value
        }
    },
);

/// A name input whose edits go to the row it currently sits at in `list`.
fn row_input(
    value: String,
    (inputs, rename): RowList,
    window: &mut Window,
    cx: &mut Context<Persona>,
) -> Entity<InputState> {
    let input = cx.new(|cx| InputState::new(window, cx).default_value(value));
    cx.subscribe(&input, move |this: &mut Persona, input, event, cx| {
        if let InputEvent::Change = event
            && let Some(i) = inputs(this)
                .iter()
                .position(|e| e.entity_id() == input.entity_id())
        {
            let value = input.read(cx).value().to_string();
            this.edit(cx, |c| rename(c, i, value));
        }
    })
    .detach();
    input
}

fn name_inputs(
    character: Option<&Character>,
    window: &mut Window,
    cx: &mut Context<Persona>,
) -> (Vec<Entity<InputState>>, Vec<Entity<InputState>>) {
    let Some(c) = character else {
        return (Vec::new(), Vec::new());
    };
    (
        c.knowledge
            .iter()
            .map(|k| row_input(k.name.clone(), KNOWLEDGE_NAME, window, cx))
            .collect(),
        c.contacts
            .iter()
            .map(|k| row_input(k.name.clone(), CONTACT_NAME, window, cx))
            .collect(),
    )
}

/// Edits the skill's pick, creating it at the group rating `floor`. Clamps points
/// to what the rating and specializations allow, and drops a pick that no longer
/// adds anything to its group.
fn edit_skill(
    character: &mut Character,
    id: &str,
    detail: Option<&str>,
    floor: u8,
    change: impl FnOnce(&mut SkillPick),
) {
    let skills = &mut character.skills;
    let i = match skills
        .iter()
        .position(|p| p.id == id && p.detail.as_deref() == detail)
    {
        Some(i) => i,
        None => {
            skills.push(SkillPick {
                id: id.to_string(),
                detail: detail.map(str::to_string),
                rating: floor,
                ..SkillPick::default()
            });
            skills.len() - 1
        }
    };
    let pick = &mut skills[i];
    change(pick);
    let specs = pick.specializations.len() + pick.custom_specializations.len();
    pick.points = pick.points.min(pick.rating.saturating_sub(floor));
    pick.specialization_points = pick.specialization_points.min(specs as u8);
    // A free priority skill keeps its pick: the free list needs one entry per skill.
    let free = character
        .magic
        .as_ref()
        .is_some_and(|m| m.free_skills.iter().any(|s| s == id));
    if pick.rating <= floor && specs == 0 && !free {
        skills.remove(i);
    }
}

/// `-` value `+`, each button disabled at its end of `range`.
fn stepper(
    id: String,
    value: u8,
    range: std::ops::RangeInclusive<u8>,
    cx: &mut Context<Persona>,
    set: impl Fn(&mut Character, u8) + 'static,
) -> impl IntoElement {
    let set = Rc::new(set);
    let button = |label: &'static str, to: u8, enabled: bool, cx: &mut Context<Persona>| {
        let set = set.clone();
        Button::new(SharedString::from(format!("{id}{label}")))
            .label(label)
            .small()
            .compact()
            .disabled(!enabled)
            .on_click(cx.listener(move |this, _, _, cx| this.edit(cx, |c| set(c, to))))
    };
    div()
        .h_flex()
        .gap_1()
        .child(button(
            "-",
            value.saturating_sub(1),
            value > *range.start(),
            cx,
        ))
        .child(div().w(px(24.0)).text_center().child(value.to_string()))
        .child(button(
            "+",
            value.saturating_add(1),
            value < *range.end(),
            cx,
        ))
}

type MenuAction = Rc<dyn Fn(&mut Persona, &mut Window, &mut Context<Persona>)>;

/// Button with a dropdown of `(label, action)` items.
fn menu(
    id: impl Into<SharedString>,
    label: String,
    items: Vec<(String, MenuAction)>,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let nodes = items.into_iter().map(|(l, a)| Node::Item(l, a)).collect();
    tree_menu(id, label, nodes, cx)
}

#[derive(Clone)]
enum Node {
    Item(String, MenuAction),
    Sub(String, Vec<Node>),
}

/// Button with a dropdown whose items may open submenus.
fn tree_menu(
    id: impl Into<SharedString>,
    label: String,
    nodes: Vec<Node>,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let entity = cx.entity();
    Button::new(id.into())
        .label(label)
        .small()
        .compact()
        .dropdown_menu(move |menu, window, cx| fill_menu(menu, &nodes, &entity, window, cx))
        .into_any_element()
}

fn fill_menu(
    mut menu: PopupMenu,
    nodes: &[Node],
    entity: &Entity<Persona>,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    for node in nodes {
        menu = match node {
            Node::Item(label, action) => {
                let (entity, action) = (entity.clone(), action.clone());
                menu.item(
                    PopupMenuItem::new(label.clone()).on_click(move |_, window, cx| {
                        entity.update(cx, |this, cx| action(this, window, cx))
                    }),
                )
            }
            Node::Sub(label, children) => {
                let (children, entity) = (children.clone(), entity.clone());
                menu.submenu(label.clone(), window, cx, move |m, window, cx| {
                    fill_menu(m, &children, &entity, window, cx)
                })
            }
        };
    }
    menu
}

/// Button with a dropdown of `(label, value)` options; picking one calls `set`.
fn select<T: Clone + 'static>(
    id: impl Into<SharedString>,
    label: String,
    options: Vec<(String, T)>,
    cx: &mut Context<Persona>,
    set: impl Fn(&mut Character, T) + 'static,
) -> AnyElement {
    let set = Rc::new(set);
    let items = options
        .into_iter()
        .map(|(label, value)| {
            let set = set.clone();
            let action: MenuAction = Rc::new(move |this, _, cx| {
                let value = value.clone();
                this.edit(cx, |c| set(c, value))
            });
            (label, action)
        })
        .collect();
    menu(id, label, items, cx)
}

const POINT_BUY: &str = "Point-buy";
const PRIORITY: &str = "Priority";
const SUM_TO_TEN: &str = "Sum to Ten";

fn creation_parts(creation: &mut Creation) -> (&mut Option<Level>, Option<&mut Priorities>) {
    match creation {
        Creation::PointBuy { level } => (level, None),
        Creation::Priority { level, priorities } | Creation::SumToTen { level, priorities } => {
            (level, Some(priorities))
        }
    }
}

/// Priority and Sum to Ten keep level and letters between each other; leaving
/// point-buy picks the letters that cover the most Karma. Point-buy has no points,
/// so entering it turns group ratings into member skill picks and drops attribute,
/// skill and specialization points; ratings stay and are paid in Karma.
fn set_method(rules: &Rules, c: &mut Character, method: &str) {
    let before = magic_start(rules, c);
    let (level, priorities) = match c.creation {
        Creation::PointBuy { .. } => {
            if method != POINT_BUY {
                c.convert_from_point_buy(rules, method == SUM_TO_TEN);
            }
            return;
        }
        Creation::Priority { level, priorities } | Creation::SumToTen { level, priorities } => {
            (level, priorities)
        }
    };
    c.creation = match method {
        PRIORITY => Creation::Priority { level, priorities },
        SUM_TO_TEN => Creation::SumToTen { level, priorities },
        _ => {
            for skill in &rules.skills {
                let rating = skill.group.as_ref().map_or(0, |g| c.group_rating(rules, g));
                if rating > 0
                    && !c
                        .skills
                        .iter()
                        .any(|p| p.id == skill.id && p.detail.is_none())
                {
                    c.skills.push(SkillPick {
                        id: skill.id.clone(),
                        rating,
                        ..SkillPick::default()
                    });
                }
            }
            c.skill_groups.clear();
            c.attribute_points.clear();
            for pick in &mut c.skills {
                pick.points = 0;
                pick.specialization_points = 0;
            }
            if let Some(m) = &mut c.magic {
                m.free_skills.clear();
            }
            Creation::PointBuy { level: None }
        }
    };
    fit_magic(rules, c, before);
}

/// A new magic letter brings a new magic option, whose free skills are chosen anew.
fn set_priority(rules: &Rules, c: &mut Character, field: PriorityField, letter: Priority) {
    let before = magic_start(rules, c);
    let (_, Some(p)) = creation_parts(&mut c.creation) else {
        return;
    };
    let magic = p.magic;
    *field(p) = letter;
    if p.magic != magic
        && let Some(m) = &mut c.magic
    {
        m.free_skills.clear();
    }
    fit_magic(rules, c, before);
}

/// A new type keeps an aspect it allows, else takes its first, and the learned
/// formulae; it starts without free skills.
fn set_magic_type(rules: &Rules, c: &mut Character, kind: Option<String>) {
    if c.magic.as_ref().map(|m| &m.kind) == kind.as_ref() {
        return;
    }
    let before = magic_start(rules, c);
    let kind = kind.and_then(|id| rules.magic_types.iter().find(|t| t.id == id));
    let old = c.magic.take().unwrap_or_default();
    c.magic = kind.map(|k| Magic {
        kind: k.id.clone(),
        aspect: old
            .aspect
            .filter(|a| k.aspects.contains(a))
            .or_else(|| k.aspects.first().cloned()),
        free_skills: Vec::new(),
        ..old
    });
    fit_magic(rules, c, before);
}

/// The magic type's special attribute and starting rating. A type the magic
/// priority doesn't offer has no start, so it takes point-buy's; the report says so.
fn magic_start(rules: &Rules, c: &Character) -> Option<(Attribute, u8)> {
    let kind = c.magic.as_ref()?;
    let kind = rules.magic_types.iter().find(|t| t.id == kind.kind)?;
    let start = c
        .magic_start(rules)
        .map_or(rules.point_buy.magic_type_rating, |(_, s)| s);
    Some((kind.attribute, start))
}

/// Keeps `check` clean after the magic type, aspect, magic priority or method
/// changed from `before` (`magic_start`): only the type's special attribute stays,
/// moved to the new start if it was still at the old one, else raised to it, with
/// no more points than ranks above the start, and a bought aspect group does not
/// fall below its free rating.
fn fit_magic(rules: &Rules, c: &mut Character, before: Option<(Attribute, u8)>) {
    let now = magic_start(rules, c);
    for a in [Attribute::Magic, Attribute::Resonance] {
        if now.map(|(attribute, _)| attribute) != Some(a) {
            c.attributes.remove(&a);
            c.attribute_points.remove(&a);
        }
    }
    let Some((attribute, start)) = now else {
        return;
    };
    let rating = match c.attributes.get(&attribute) {
        Some(&r) if before != Some((attribute, r)) => r.max(start),
        _ => start,
    };
    c.attributes.insert(attribute, rating);
    let points = c.attribute_points.get(&attribute).copied().unwrap_or(0);
    set_or_remove(
        &mut c.attribute_points,
        attribute,
        points.min(rating.saturating_sub(start)),
    );
    if let Some(aspect) = c.magic.as_ref().and_then(|m| m.aspect.clone()) {
        let free = c.free_group_rating(rules, &aspect);
        if c.skill_groups.get(&aspect).is_some_and(|&r| r < free) {
            c.skill_groups.remove(&aspect);
        }
    }
}

/// The skill's pick rises to `rating` at least; its points stay within the ranks
/// above the free rating.
fn add_free_skill(c: &mut Character, id: String, rating: u8, free: u8) {
    match c.skills.iter_mut().find(|p| p.id == id) {
        Some(p) => {
            p.rating = p.rating.max(rating);
            p.points = p.points.min(p.rating - free);
        }
        None => c.skills.push(SkillPick {
            id: id.clone(),
            rating,
            ..SkillPick::default()
        }),
    }
    if let Some(m) = &mut c.magic {
        m.free_skills.push(id);
    }
}

/// A menu action that edits the character with the rules at hand.
fn rules_action(set: impl Fn(&Rules, &mut Character) + 'static) -> MenuAction {
    Rc::new(move |this, _, cx| {
        let rules = this.rules.clone();
        if let Ok(rules) = &*rules {
            this.edit(cx, |c| set(rules, c));
        }
    })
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
                    rules,
                    character,
                    name,
                    knowledge_names,
                    contact_names,
                    path: path.flatten(),
                    dirty: false,
                    tab: 0,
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
