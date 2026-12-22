use super::*;

const CATEGORIES: [SkillCategory; 7] = [
    SkillCategory::Combat,
    SkillCategory::Physical,
    SkillCategory::Social,
    SkillCategory::Magical,
    SkillCategory::Resonance,
    SkillCategory::Technical,
    SkillCategory::Vehicle,
];

/// Column widths of the active skills; the name takes the rest.
const DICE: f32 = 36.0;
const STEPPER: f32 = 84.0;
const SPECIALIZATION: f32 = 178.0;
const PAID: f32 = 36.0;

/// What the Skills tab shows; not saved with the character.
#[derive(Default)]
pub(super) struct SkillsView {
    /// Knowledge and languages instead of the active skills.
    pub(super) knowledge: bool,
    trained_only: bool,
    /// The skill group picked in the list, its skills highlighted.
    group: Option<String>,
    /// The row under the mouse and its skill group.
    pointed: Option<(String, String)>,
    /// Scroll to the picked group's skills on the next render.
    reveal: bool,
    scroll: ScrollHandle,
}

pub(super) fn skills(
    rules: &Rules,
    character: &Character,
    knowledge_names: &[Entity<InputState>],
    view: &mut SkillsView,
    cx: &mut Context<Persona>,
) -> impl IntoElement + use<> {
    let switch = TabBar::new("skills-view")
        .segmented()
        .selected_index(usize::from(view.knowledge))
        .children(["Active skills", "Knowledge and languages"].map(|l| TabItem::new().label(l)))
        .on_click(cx.listener(|this, i: &usize, _, cx| {
            this.skills.knowledge = *i == 1;
            cx.notify();
        }));
    let mut bar = div().h_flex().flex_none().gap_5().child(switch);
    if view.knowledge {
        return div().v_flex().gap_3().text_sm().child(bar).child(knowledge(
            rules,
            character,
            knowledge_names,
            cx,
        ));
    }
    bar = bar.child(
        Checkbox::new("trained-only")
            .label("Only trained skills")
            .checked(view.trained_only)
            .on_click(cx.listener(|this, &on, _, cx| {
                this.skills.trained_only = on;
                cx.notify();
            })),
    );
    let groups = group_list(rules, character, view, cx);
    let list = skill_list(rules, character, view, cx);
    div()
        .v_flex()
        .size_full()
        .gap_3()
        .text_sm()
        .child(bar)
        .child(
            div()
                .h_flex()
                .items_stretch()
                .flex_1()
                .min_h_0()
                .gap_5()
                .child(groups)
                .child(list),
        )
}

/// Every skill group with its rating; a click on the name highlights its skills.
fn group_list(
    rules: &Rules,
    character: &Character,
    view: &SkillsView,
    cx: &mut Context<Persona>,
) -> impl IntoElement + use<> {
    let mut groups: Vec<(String, &str)> = rules
        .skill_groups
        .iter()
        .map(|g| (display_name(rules, "skill-groups", &g.id), g.id.as_str()))
        .collect();
    groups.sort();
    let mut list = div()
        .id("skill-groups")
        .v_flex()
        .w(px(208.0))
        .flex_none()
        .child(head_row(cx).pl_2().child("Skill groups"));
    for (name, id) in groups {
        let Some((rating, editor)) = group_stepper(rules, character, id, cx) else {
            continue;
        };
        let selected = view.group.as_deref() == Some(id);
        let free = character.free_group_rating(rules, id);
        let mut label = div().h_flex().w_full().gap_2().child(name);
        if rating > 0 {
            label = label.font_semibold();
        } else if !selected {
            label = label.text_color(cx.theme().muted_foreground);
        }
        if free > 0 {
            label = label.child(note(format!("free {free}"), cx));
        }
        let group = id.to_string();
        let pick = Button::new(SharedString::from(format!("pick-{id}")))
            .ghost()
            .small()
            .flex_1()
            .min_w_0()
            .child(label)
            .on_click(cx.listener(move |this, _, _, cx| {
                let view = &mut this.skills;
                view.reveal = view.group.as_ref() != Some(&group);
                view.group = view.reveal.then(|| group.clone());
                cx.notify();
            }));
        let row = table_row(format!("group-{id}"), Some(id), view, cx)
            .justify_between()
            .child(pick)
            .child(editor);
        list = list.child(row);
    }
    list.overflow_y_scrollbar()
}

/// The group's rating and its stepper, or `None` when the character can't have it.
fn group_stepper(
    rules: &Rules,
    character: &Character,
    id: &str,
    cx: &mut Context<Persona>,
) -> Option<(u8, AnyElement)> {
    let with_points = has_points(character);
    let max = rules.creation.active_skill_max;
    let members: Vec<&Skill> = rules.members(id).collect();
    let ratings = members
        .iter()
        .map(|m| character.skill_rating(rules, &m.id, None));
    let (low, high) = (
        ratings.clone().min().unwrap_or(0),
        ratings.max().unwrap_or(0),
    );
    let rating = if with_points {
        character.group_rating(rules, id)
    } else {
        low
    };
    // A rated group stays visible so it can be lowered; creation_report flags it.
    if rating == 0
        && !(character.group_available(rules, id)
            && allowed(rules, character, "skill-groups", id)
            && members.iter().all(|m| {
                character.skill_available(rules, m) && allowed(rules, character, "skills", &m.id)
            }))
    {
        return None;
    }
    let key = format!("group-{id}");
    let editor = if with_points {
        let free = character.free_group_rating(rules, id);
        let id = id.to_string();
        stepper(key, rating, free..=max, cx, move |c, rating| {
            let bought = if rating > free { rating } else { 0 };
            set_or_remove(&mut c.skill_groups, id.clone(), bought)
        })
        .into_any_element()
    } else {
        // Point-buy has no group ratings: shift every member skill by one.
        let members: Vec<String> = members.iter().map(|s| s.id.clone()).collect();
        let range = 0..=max.saturating_sub(high - low);
        stepper(key, low, range, cx, move |c, to| {
            for member in &members {
                edit_skill(c, member, None, 0, |p| p.rating = p.rating + to - low);
            }
        })
        .into_any_element()
    };
    Some((rating, editor))
}

/// The active skills by category, each in name order.
fn skill_list(
    rules: &Rules,
    character: &Character,
    view: &mut SkillsView,
    cx: &mut Context<Persona>,
) -> impl IntoElement + use<> {
    let with_points = has_points(character);
    let mut header = head_row(cx)
        .gap_2p5()
        .px_2()
        .child(div().flex_1().child("Skill"))
        .child(cell(DICE).child("Dice"))
        .child(cell(STEPPER).child("Rating"));
    if with_points {
        header = header.child(cell(STEPPER).child("From points"));
    }
    header = header.child(cell(SPECIALIZATION).child("Specialization"));
    if with_points {
        header = header.child(cell(PAID).child("Point"));
    }
    let mut rows = vec![header.into_any_element()];
    let mut first_picked = None;
    for category in CATEGORIES {
        let mut shown: Vec<(String, &Skill)> = rules
            .skills
            .iter()
            .filter(|s| s.category == category)
            .map(|s| (display_name(rules, "skills", &s.id), s))
            .collect();
        shown.sort_by(|a, b| a.0.cmp(&b.0));
        let title = rows.len();
        for (_, skill) in shown {
            let id = &skill.id;
            let picked = view.group.is_some() && skill.group == view.group;
            let picks = || character.skills.iter().filter(|p| &p.id == id);
            let available =
                character.skill_available(rules, skill) && allowed(rules, character, "skills", id);
            let trained = picks().next().is_some() || character.skill_rating(rules, id, None) > 0;
            if !(available || picks().next().is_some())
                || (view.trained_only && !trained && !picked)
            {
                continue;
            }
            if picked && first_picked.is_none() {
                first_picked = Some(rows.len());
            }
            if !skill.specific {
                rows.push(skill_row(rules, character, skill, None, view, cx));
            }
            for pick in picks().filter(|p| p.detail.is_some()) {
                let detail = pick.detail.clone();
                rows.push(skill_row(rules, character, skill, detail, view, cx));
            }
            if skill.specific && !view.trained_only {
                rows.push(add_specific_row(rules, skill, view, cx));
            }
        }
        if rows.len() > title {
            let title_row = heading(format!("{category:?}"), cx)
                .flex_none()
                .pt_4()
                .pb_1();
            rows.insert(title, title_row.into_any_element());
            if let Some(i) = first_picked.as_mut().filter(|i| **i >= title) {
                *i += 1;
            }
        }
    }
    if std::mem::take(&mut view.reveal)
        && let Some(i) = first_picked
    {
        // From the row above, so the first one doesn't stick to the edge.
        view.scroll.scroll_to_top_of_item(i.saturating_sub(1));
    }
    // The rows are the scroll area's own children: the handle scrolls to a child.
    div()
        .relative()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .id("skill-list")
                .v_flex()
                .size_full()
                .pr_3()
                .track_scroll(&view.scroll)
                .overflow_scroll()
                .children(rows),
        )
        .scrollbar(&view.scroll, ScrollbarAxis::Both)
}

/// The muted line of column titles.
fn head_row(cx: &App) -> Div {
    div()
        .h_flex()
        .flex_none()
        .h(px(26.0))
        .text_xs()
        .text_color(cx.theme().muted_foreground)
}

/// Small muted text after a name.
fn note(text: String, cx: &App) -> Div {
    div()
        .flex_none()
        .text_xs()
        .text_color(cx.theme().muted_foreground)
        .child(text)
}

/// A skill's name and the note after it, in the column that takes the spare width.
fn name_cell(name: String, about: String, muted: bool, cx: &App) -> Div {
    // min_w_0 lets a long name wrap instead of running into the next column.
    let cell = div()
        .h_flex()
        .flex_1()
        .min_w(px(160.0))
        .gap_2()
        .child(div().min_w_0().child(name))
        .child(note(about, cx));
    if muted {
        cell.text_color(cx.theme().muted_foreground)
    } else {
        cell
    }
}

/// Point-buy pays for skills with Karma alone.
fn has_points(character: &Character) -> bool {
    !matches!(character.creation, Creation::PointBuy { .. })
}

/// A ruled row, marked while its skill group is picked or pointed at.
fn table_row(
    key: String,
    group: Option<&str>,
    view: &SkillsView,
    cx: &mut Context<Persona>,
) -> Stateful<Div> {
    let theme = cx.theme();
    let picked = group.is_some() && group == view.group.as_deref();
    let pointed = group.is_some() && group == view.pointed.as_ref().map(|(_, g)| g.as_str());
    let mut row = div()
        .id(SharedString::from(format!("row-{key}")))
        .h_flex()
        .flex_none()
        .min_h(px(34.0))
        .border_b_1()
        .border_color(theme.border);
    if picked {
        row = row.bg(theme.accent);
    } else if pointed {
        row = row.bg(theme.secondary);
    }
    let Some(group) = group.map(str::to_string) else {
        return row;
    };
    row.on_hover(cx.listener(move |this, &over, _, cx| {
        let pointed = &mut this.skills.pointed;
        if over {
            *pointed = Some((key.clone(), group.clone()));
        } else if pointed.as_ref().is_some_and(|(row, _)| *row == key) {
            // The next row may already have reported the mouse.
            *pointed = None;
        } else {
            return;
        }
        cx.notify();
    }))
}

/// The linked attribute's usual abbreviation, e.g. AGI.
fn abbreviation(attribute: Attribute) -> String {
    format!("{attribute:?}")[..3].to_uppercase()
}

/// Adds a pick of an exotic "(specific)" skill.
fn add_specific_row(
    rules: &Rules,
    skill: &Skill,
    view: &SkillsView,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let name = display_name(rules, "skills", &skill.id);
    let title = SharedString::from(format!("Add {name}"));
    let id = skill.id.clone();
    table_row(format!("{id}-add"), skill.group.as_deref(), view, cx)
        .gap_2p5()
        .px_2()
        .child(name_cell(name, abbreviation(skill.attribute), true, cx))
        .child(
            Button::new(SharedString::from(format!("{id}-add")))
                .label("Add...")
                .small()
                .compact()
                .on_click(cx.listener(move |_, _, window, cx| {
                    let id = id.clone();
                    ask_text(title.clone(), window, cx, move |c, detail| {
                        // An existing detail is reused, never listed twice.
                        edit_skill(c, &id, Some(&detail), 0, |p| p.rating = p.rating.max(1))
                    });
                })),
        )
        .into_any_element()
}

/// One active-skill row; `detail` picks the exotic "(specific)" pick.
fn skill_row(
    rules: &Rules,
    character: &Character,
    skill: &Skill,
    detail: Option<String>,
    view: &SkillsView,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let with_points = has_points(character);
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
    let key = format!("{id}-{}", detail.as_deref().unwrap_or_default());
    let mut about = abbreviation(skill.attribute);
    if free > 0 {
        about += &format!(" · free {free}");
    }
    if group > 0 && rating == group {
        about += " · from group";
    }
    let picked = skill.group.is_some() && skill.group == view.group;
    let name = name_cell(
        skill_label(rules, id, &detail),
        about,
        rating == 0 && !picked,
        cx,
    );
    let dice = character
        .dice_pool(rules, id, detail.as_deref())
        .map_or("–".to_string(), |p| {
            (p.base + p.modifier).max(0).to_string()
        });
    let mut row = table_row(key.clone(), skill.group.as_deref(), view, cx)
        .gap_2p5()
        .px_2()
        .child(name)
        .child(cell(DICE).font_semibold().child(dice))
        .child(cell(STEPPER).child(stepper(
            format!("{key}-rating"),
            rating,
            floor..=max,
            cx,
            set(|p, v| p.rating = v),
        )));
    if with_points {
        let points = pick.map_or(0, |p| p.points);
        let max = points_max(rating.saturating_sub(floor));
        let mut paid = cell(STEPPER);
        if points.max(max) > 0 {
            let set = set(|p, v| p.points = v);
            paid = paid.child(stepper(format!("{key}-points"), points, 0..=max, cx, set));
        }
        row = row.child(paid);
    }
    let mut spec = cell(SPECIALIZATION).overflow_hidden();
    // One left on an unrated skill stays visible so it can be removed.
    if rating > 0 || specs > 0 {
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
        let points = pick.map_or(0, |p| p.specialization_points);
        let mut paid = cell(PAID);
        if points.max(points_max(specs)) > 0 {
            let set = set(|p, v| p.specialization_points = v);
            let toggle = checkbox(
                format!("{key}-spec-points"),
                points > 0,
                cx,
                move |c, on| set(c, u8::from(on)),
            );
            paid = paid.child(
                div()
                    .id(SharedString::from(format!("{key}-spec-paid")))
                    .tooltip(|window, cx| {
                        Tooltip::new("Paid with a skill point instead of Karma").build(window, cx)
                    })
                    .child(toggle),
            );
        }
        row = row.child(paid);
    }
    row.into_any_element()
}

/// A skill's name, with the exotic skill's detail.
pub(super) fn skill_label(rules: &Rules, id: &str, detail: &Option<String>) -> String {
    let name = display_name(rules, "skills", id);
    match detail {
        Some(d) => format!("{name} ({d})"),
        None => name,
    }
}

/// The skills in the allowed books that `fits` accepts, as id and detail.
/// Ruling (user): an exotic skill is chosen from the character's picks of it, so
/// its detail matches exactly.
pub(super) fn skill_options(
    rules: &Rules,
    character: &Character,
    fits: impl Fn(&Skill) -> bool,
) -> Vec<(String, Option<String>)> {
    rules
        .skills
        .iter()
        .filter(|s| fits(s) && allowed(rules, character, "skills", &s.id))
        .flat_map(|s| {
            let details: Vec<_> = if s.specific {
                character
                    .skills
                    .iter()
                    .filter(|p| p.id == s.id && p.detail.is_some())
                    .map(|p| p.detail.clone())
                    .collect()
            } else {
                vec![None]
            };
            details.into_iter().map(|detail| (s.id.clone(), detail))
        })
        .collect()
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
