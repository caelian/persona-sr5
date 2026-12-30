use super::details::*;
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
pub(super) const DICE: f32 = 44.0;
const SPECIALIZATION: f32 = 150.0;
pub(super) const PAID: f32 = 36.0;

/// Width of a skill group's row.
const GROUP: f32 = 204.0;
/// The narrowest window that fits the skill groups beside the skills.
const SIDE_BY_SIDE: f32 = 1180.0;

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
    view: &mut SkillsView,
    window: &Window,
    cx: &mut Context<Persona>,
) -> impl IntoElement + use<> {
    let switch = view_switch(
        "skills-view",
        [tr!("Active skills"), tr!("Knowledge and languages")].map(|l| TabItem::new().label(l)),
        usize::from(view.knowledge),
        cx,
        |this, i| this.skills.knowledge = i == 1,
    );
    let page = div().v_flex().size_full().gap_3().text_sm();
    let mut bar = div().h_flex().flex_none().gap_5().child(switch);
    if view.knowledge {
        let add = add_knowledge_buttons(rules, character, cx);
        let list = knowledge(rules, character, cx);
        return page
            .child(bar.justify_between().child(add))
            .child(div().flex_1().min_h_0().child(list.overflow_y_scrollbar()));
    }
    bar = bar.child(
        Checkbox::new("trained-only")
            .label(tr!("Only trained skills"))
            .checked(view.trained_only)
            .on_click(cx.listener(|this, &on, _, cx| {
                this.skills.trained_only = on;
                cx.notify();
            })),
    );
    let groups = group_list(rules, character, view, cx);
    let list = skill_list(rules, character, view, cx);
    let lists = if window.viewport_size().width < px(SIDE_BY_SIDE) {
        div().v_flex().gap_3().child(groups.flex_none())
    } else {
        div()
            .h_flex()
            .items_stretch()
            .gap_5()
            .child(groups.w(px(GROUP)).flex_none().overflow_y_scrollbar())
    };
    page.child(bar).child(lists.flex_1().min_h_0().child(list))
}

/// Every skill group with its rating, in as many columns as fit; a click on the name
/// highlights its skills.
fn group_list(
    rules: &Rules,
    character: &Character,
    view: &SkillsView,
    cx: &mut Context<Persona>,
) -> Stateful<Div> {
    let mut groups: Vec<(String, &str)> = rules
        .skill_groups
        .iter()
        .map(|g| (display_name(rules, "skill-groups", &g.id), g.id.as_str()))
        .collect();
    groups.sort_by_cached_key(|(name, _)| sort_key(name));
    let mut list = div().h_flex().flex_wrap().gap_x_1p5();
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
            label = label.child(note(tr!("free {free}", free), cx));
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
            .w(px(GROUP))
            .justify_between()
            .child(pick)
            .child(editor);
        list = list.child(row);
    }
    div()
        .id("skill-groups")
        .v_flex()
        .child(head_row(cx).pl_2().child(tr!("Skill groups")))
        .child(list)
}

/// The group's rating and its stepper, or `None` when the character can't have it.
fn group_stepper(
    rules: &Rules,
    character: &Character,
    id: &str,
    cx: &mut Context<Persona>,
) -> Option<(u8, AnyElement)> {
    let (rating, range) = group_range(rules, character, id);
    // A rated group stays visible so it can be lowered; creation_report flags it.
    if rating == 0
        && !(character.group_available(rules, id)
            && allowed(rules, character, "skill-groups", id)
            && rules.members(id).all(|m| {
                character.skill_available(rules, m) && allowed(rules, character, "skills", &m.id)
            }))
    {
        return None;
    }
    let key = format!("group-{id}");
    let price = character.career.as_ref();
    let price = price.map(|_| character.group_rate(rules, id));
    let price = price.and_then(|rate| next_price(rate, rating, *range.end()));
    let id = id.to_string();
    let editor = priced_stepper(key, rating, range, price, cx, move |r, c, rating| {
        rate_group(r, c, &id, rating)
    });
    Some((rating, editor.into_any_element()))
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
        .gap_2()
        .px_2()
        .child(div().flex_1().child(tr!("Skill")))
        .child(cell(DICE).child(tr!("Dice")))
        .child(cell(STEPPER).child(tr!("Rating")));
    if with_points {
        header = header.child(cell(STEPPER).child(tr!("From points")));
    }
    if character.career.is_some() {
        header = header.child(cell(NEXT).child(tr!("Next rank")));
    }
    header = header.child(cell(SPECIALIZATION).child(tr!("Specialization")));
    if with_points {
        header = header.child(cell(PAID).child(tr!("Point")));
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
        shown.sort_by_cached_key(|(name, _)| sort_key(name));
        let title = rows.len();
        for (_, skill) in shown {
            let id = &skill.id;
            let picked = view.group.is_some() && skill.group == view.group;
            let picks = || character.skills.iter().filter(|p| &p.id == id);
            let available =
                character.skill_available(rules, skill) && allowed(rules, character, "skills", id);
            let details = character.skill_details(rules, skill);
            let trained = || {
                picks().next().is_some()
                    || details
                        .iter()
                        .any(|d| is_trained(rules, character, id, d.as_ref()))
            };
            if !(available || picks().next().is_some())
                || (view.trained_only && !trained() && !picked)
            {
                continue;
            }
            if picked && first_picked.is_none() {
                first_picked = Some(rows.len());
            }
            for detail in details {
                rows.push(skill_row(rules, character, skill, detail, view, cx));
            }
            if skill.specific && !view.trained_only {
                rows.push(add_specific_row(rules, character, skill, view, cx));
            }
        }
        if rows.len() > title {
            let title_row = list_title(skill_category_name(category), cx);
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
        .min_h_0()
        .child(
            div()
                .id("skill-list")
                .v_flex()
                .size_full()
                .pr_3()
                .track_scroll(&view.scroll)
                .overflow_y_scroll()
                .children(rows),
        )
        .scrollbar(&view.scroll, ScrollbarAxis::Vertical)
}

/// A skill the character can roll, untrained ones included.
pub(super) struct SkillPool<'a> {
    pub(super) skill: &'a Skill,
    pub(super) detail: Option<Picked>,
    pub(super) name: String,
    pub(super) pool: DicePool<'a>,
    pub(super) trained: bool,
}

pub(super) fn skill_pools<'a>(
    rules: &'a Rules,
    character: &'a Character,
) -> impl Iterator<Item = SkillPool<'a>> {
    rules.skills.iter().flat_map(move |skill| {
        let details = character.skill_details(rules, skill).into_iter();
        details.filter_map(move |detail| {
            let pool = character.dice_pool(rules, &skill.id, detail.as_ref())?;
            Some(SkillPool {
                skill,
                name: skill_label(rules, &skill.id, detail.as_ref()),
                pool,
                trained: is_trained(rules, character, &skill.id, detail.as_ref()),
                detail,
            })
        })
    })
}

/// Whether the skill is learned or comes from an activesoft.
pub(super) fn is_trained(
    rules: &Rules,
    character: &Character,
    id: &str,
    detail: Option<&Picked>,
) -> bool {
    let pool = || character.dice_pool(rules, id, detail);
    character.skill_rating(rules, id, detail) > 0 || pool().is_some_and(|p| p.skillsoft().is_some())
}

/// The button with a skill's dice; `None` when it can't be rolled.
pub(super) fn dice_cell(dice: Option<AnyElement>) -> Div {
    let dice = dice.unwrap_or("–".into_any_element());
    cell(DICE).flex_none().font_semibold().child(dice)
}

/// The title of a category's rows.
pub(super) fn list_title(text: impl Into<SharedString>, cx: &App) -> Div {
    heading(text, cx).flex_none().pt_4().pb_1()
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
    let mut row = ruled_row(cx).id(SharedString::from(format!("row-{key}")));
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
pub(super) fn abbreviation(attribute: Attribute) -> String {
    match attribute {
        // Not the start of "Stärke".
        Attribute::Strength => "STR".to_owned(),
        other => {
            let name = attribute_name(other).chars();
            name.take(3).collect::<String>().to_uppercase()
        }
    }
}

/// Adds a pick of an exotic "(specific)" skill.
fn add_specific_row(
    rules: &Rules,
    character: &Character,
    skill: &Skill,
    view: &SkillsView,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let name = display_name(rules, "skills", &skill.id);
    let id = skill.id.clone();
    let uses = rules.exotic_uses(&id);
    let mut options = detail_options(rules, character, ("skills", &id), &uses);
    let had = character.skills.iter().filter(|p| p.id == id);
    options.retain(|(_, of)| !had.clone().any(|p| p.detail == Some(Picked::listed(&**of))));
    let set = {
        let id = id.clone();
        move |r: &Rules, c: &mut Character, detail: Picked| {
            // An existing detail is reused, never listed twice.
            edit_skill(r, c, &id, Some(&detail), 0, |p| p.rating = p.rating.max(1))
        }
    };
    let items = detail_items(tr!("Add {name}", name), options, set);
    let add = detail_button(format!("{id}-add"), tr!("Add…").into(), items, cx);
    table_row(format!("{id}-add"), skill.group.as_deref(), view, cx)
        .gap_2()
        .px_2()
        .child(name_cell(name, abbreviation(skill.attribute), true, cx))
        .child(add)
        .into_any_element()
}

/// One active-skill row; `detail` picks the exotic "(specific)" pick.
fn skill_row(
    rules: &Rules,
    character: &Character,
    skill: &Skill,
    detail: Option<Picked>,
    view: &SkillsView,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let with_points = has_points(character);
    let id = &skill.id;
    let range = skill_range(rules, character, skill, detail.as_ref());
    let max = *range.end();
    let spec_name = |s: &String| specialization_name(rules, id, s);
    let free = character.free_skill_rating(rules, id);
    let group = skill
        .group
        .as_ref()
        .map_or(0, |g| character.group_rating(rules, g));
    let floor = skill_floor(rules, character, skill);
    // Core p.88: no skill or specialization points on a member of a rated group;
    // points already there stay lowerable and creation_report names them.
    let points_max = |max: u8| if group > 0 { 0 } else { max };
    let pick = character
        .skills
        .iter()
        .find(|p| &p.id == id && p.detail == detail);
    let rating = character.skill_rating(rules, id, detail.as_ref());
    let rating = rating.max(floor);
    let specs = pick.map_or(0, SkillPick::specialization_count) as u8;
    let set = |f: fn(&mut SkillPick, u8)| {
        let (id, detail) = (id.clone(), detail.clone());
        move |r: &Rules, c: &mut Character, value: u8| {
            edit_skill(r, c, &id, detail.as_ref(), floor, |p| f(p, value))
        }
    };
    let key = format!("{id}-{}", detail.as_ref().map_or("", Picked::stored));
    let mut about = abbreviation(skill.attribute);
    if free > 0 {
        about += &tr!(" · free {free}", free);
    }
    if group > 0 && rating == group {
        about += tr!(" · from group");
    }
    let pool = character.dice_pool(rules, id, detail.as_ref());
    let soft = pool.as_ref().and_then(DicePool::skillsoft);
    if let Some(soft) = soft {
        about += &tr!(" · activesoft {soft}", soft);
    }
    let picked = skill.group.is_some() && skill.group == view.group;
    let name = name_cell(
        skill_label(rules, id, detail.as_ref()),
        about,
        rating == 0 && soft.is_none() && !picked,
        cx,
    );
    let dice = pool.map(|p| {
        let title = skill_label(rules, id, detail.as_ref());
        Breakdown::pool(rules, title, &p).button(format!("{key}-dice"), cx)
    });
    let mut row = table_row(key.clone(), skill.group.as_deref(), view, cx)
        .gap_2()
        .px_2()
        // Room for the dice's dot beside a name that wraps.
        .child(name.pr_2())
        .child(dice_cell(dice))
        .child(cell(STEPPER).child(stepper(
            format!("{key}-rating"),
            rating,
            range,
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
    if character.career.is_some() {
        let price = (rating < max).then(|| character.rank_price(rules, id, rating + 1));
        row = row.child(next_rank(price, cx));
    }
    let mut spec = cell(SPECIALIZATION).overflow_hidden();
    // One left on an unrated skill stays visible so it can be removed.
    if rating > 0 || specs > 0 {
        let set = {
            let (id, detail) = (id.clone(), detail.clone());
            move |r: &Rules, c: &mut Character, choice: Specialty| {
                let several = c.career.is_some();
                edit_skill(r, c, &id, detail.as_ref(), floor, |p| {
                    let lists = [&mut p.specializations, &mut p.custom_specializations];
                    choice.apply(lists, several)
                })
            }
        };
        let named = |s: &String| (spec_name(s), s.clone());
        let own = pick.map_or(Vec::new(), |p| {
            own_specialties(&p.specializations, &p.custom_specializations, spec_name)
        });
        let career = character.career.as_ref();
        let specializations = Specializations {
            own,
            listed: skill.specializations.iter().map(named).collect(),
            price: career.map(|_| character.specialization_price(rules, id)),
        };
        let of = display_name(rules, "skills", &skill.id);
        spec = spec.child(specialization_menu(
            &key,
            &of,
            specializations,
            |_| Vec::new(),
            cx,
            set,
        ));
    }
    row = row.child(spec);
    if with_points {
        let points = pick.map_or(0, |p| p.specialization_points);
        let mut paid = cell(PAID);
        if points.max(points_max(specs)) > 0 {
            let set = set(|p, v| p.specialization_points = v);
            paid = paid.child(paid_with_point(&key, points > 0, cx, move |r, c, on| {
                set(r, c, u8::from(on))
            }));
        }
        row = row.child(paid);
    }
    row.into_any_element()
}

/// What a skill is or can be specialized in, each by its name and the value it is stored as.
pub(super) struct Specializations {
    pub(super) own: Vec<(String, Specialty)>,
    pub(super) listed: Vec<(String, String)>,
    /// The Karma for another one in play; at creation a skill takes only one.
    pub(super) price: Option<u32>,
}

/// A choice in a `specialization_menu`.
#[derive(Clone, PartialEq)]
pub(super) enum Specialty {
    None,
    /// The id of a listed one.
    Listed(String),
    /// What the player typed.
    Custom(String),
    /// Gives up one the skill has.
    Drop(Box<Specialty>),
}

impl Specialty {
    /// It joins those in the lists of `listed` ones and the player's `own` if there can be
    /// `several`, else it takes their place.
    pub(super) fn apply(self, [listed, own]: [&mut Vec<String>; 2], several: bool) {
        match self {
            Specialty::Drop(old) => match *old {
                Specialty::Listed(old) => listed.retain(|s| *s != old),
                Specialty::Custom(old) => own.retain(|s| *s != old),
                _ => {}
            },
            _ if !several => {
                listed.clear();
                own.clear();
                self.apply([listed, own], true);
            }
            Specialty::Listed(new) if !listed.contains(&new) => listed.push(new),
            Specialty::Custom(new) if !own.contains(&new) => own.push(new),
            _ => {}
        }
    }
}

/// Those a skill has, each by its name.
pub(super) fn own_specialties(
    listed: &[String],
    own: &[String],
    name: impl Fn(&String) -> String,
) -> Vec<(String, Specialty)> {
    let listed = listed.iter();
    let listed = listed.map(|s| (name(s), Specialty::Listed(s.clone())));
    let own = own
        .iter()
        .map(|s| (s.clone(), Specialty::Custom(s.clone())));
    listed.chain(own).collect()
}

/// Chooses the one specialization a skill takes at creation, so every choice replaces it, or
/// adds one more in play. `answers`: the usual ones, by name and id, to a listed one that asks
/// for a detail.
pub(super) fn specialization_menu(
    key: &str,
    of: &str,
    Specializations {
        own,
        mut listed,
        price,
    }: Specializations,
    answers: impl Fn(&str) -> Vec<(String, String)>,
    cx: &mut Context<Persona>,
    set: impl Fn(&Rules, &mut Character, Specialty) + Clone + 'static,
) -> AnyElement {
    let label = match &own[..] {
        [] => tr!("None").to_string(),
        [(name, _)] => name.clone(),
        [(name, _), more @ ..] => format!("{name} +{}", more.len()),
    };
    let action = |choice: Specialty| {
        let set = set.clone();
        rules_action(move |r, c| set(r, c, choice.clone()))
    };
    let choose = |value: Option<String>| action(value.map_or(Specialty::None, Specialty::Listed));
    let ask = |detail: Option<&str>| {
        let set = set.clone();
        let title = match detail {
            Some(detail) => format!("{of}: {detail}"),
            None => tr!("Specialization in {of}", of),
        };
        ask_action(title, move |r, c, text| set(r, c, Specialty::Custom(text)))
    };
    if price.is_some() {
        listed.retain(|(_, id)| {
            !own.iter()
                .any(|(_, has)| *has == Specialty::Listed(id.clone()))
        });
    }
    let mut nodes = specialization_nodes(listed, answers, choose, ask);
    if let Some(price) = price {
        // In the place of "None": each is dropped on its own.
        let own = own.into_iter();
        let own =
            own.map(|(name, value)| Node::Checked(name, action(Specialty::Drop(value.into()))));
        let price = Node::Disabled(tr!("{price} Karma each", price));
        nodes.splice(..1, own.chain([price]));
    }
    node_menu(format!("{key}-spec"), label, nodes, cx)
}

/// The entries of a `specialization_menu`: `choose` takes a listed one's value or nothing,
/// `ask` has the player type one, or the detail a listed one asks for.
pub(super) fn specialization_nodes(
    listed: Vec<(String, String)>,
    answers: impl Fn(&str) -> Vec<(String, String)>,
    choose: impl Fn(Option<String>) -> MenuAction,
    ask: impl Fn(Option<&str>) -> MenuAction,
) -> Vec<Node> {
    let mut nodes = vec![Node::Item(tr!("None").into(), choose(None))];
    nodes.extend(listed.into_iter().map(|(name, s)| {
        let Some(detail) = asked_detail(&name) else {
            return Node::Item(name, choose(Some(s)));
        };
        let other = ask(Some(detail));
        let usual = answers(&s);
        if usual.is_empty() {
            return Node::Item(format!("{detail}…"), other);
        }
        let usual = usual.into_iter();
        let usual = usual.map(|(name, s)| Node::Item(name, choose(Some(s))));
        let other = Node::Item(tr!("Other…").into(), other);
        Node::Group(detail.into(), usual.chain([other]).collect())
    }));
    nodes.push(Node::Item(tr!("Custom…").into(), ask(None)));
    nodes
}

/// The checkbox that pays for a specialization.
pub(super) fn paid_with_point(
    key: &str,
    on: bool,
    cx: &mut Context<Persona>,
    set: impl Fn(&Rules, &mut Character, bool) + 'static,
) -> impl IntoElement {
    let toggle = checkbox(format!("{key}-spec-points"), on, cx, set);
    with_tooltip(
        format!("{key}-spec-paid"),
        tr!("Paid with a point instead of Karma"),
        toggle,
    )
}

/// The skills in the allowed books that `fits` accepts, as id and detail, by name.
/// Ruling (user): an exotic skill is chosen from the character's picks of it, so
/// its detail matches exactly.
pub(super) fn skill_options(
    rules: &Rules,
    character: &Character,
    fits: impl Fn(&Skill) -> bool,
) -> Vec<(String, Option<Picked>)> {
    let mut options: Vec<_> = rules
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
        .collect();
    options.sort_by_cached_key(|(id, detail)| sort_key(&skill_label(rules, id, detail.as_ref())));
    options
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_specialization_replaces_the_last_only_at_creation() {
        let listed = |s: &str| Specialty::Listed(s.into());
        let custom = |s: &str| Specialty::Custom(s.into());
        let (mut ids, mut own) = (Vec::new(), Vec::new());
        let mut choose = |choice: Specialty, several| {
            choice.apply([&mut ids, &mut own], several);
            (ids.join(" "), own.join(" "))
        };
        let is = |ids: &str, own: &str| (ids.to_owned(), own.to_owned());
        choose(listed("a"), false);
        assert_eq!(choose(listed("b"), false), is("b", ""));
        assert_eq!(choose(custom("c"), false), is("", "c"));
        choose(listed("b"), true);
        choose(custom("b"), true);
        choose(listed("b"), true);
        assert_eq!(choose(Specialty::None, true), is("b", "c b"));
        // Of the two with the same text only the one that is meant.
        assert_eq!(
            choose(Specialty::Drop(listed("b").into()), true),
            is("", "c b")
        );
        assert_eq!(
            choose(Specialty::Drop(custom("c").into()), true),
            is("", "b")
        );
        assert_eq!(choose(Specialty::None, false), is("", ""));
    }
}
