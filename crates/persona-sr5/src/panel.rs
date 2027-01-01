use super::*;

/// Something to fix, and the tab where that is done.
#[derive(Debug, PartialEq)]
pub(super) struct Problem {
    pub(super) tab: Tab,
    /// Otherwise a warning.
    pub(super) error: bool,
    area: Area,
    text: String,
}

/// What [`Character::problems`] finds, each with its tab.
pub(super) fn problems(rules: &Rules, character: &Character, shown: &[Tab]) -> Vec<Problem> {
    let CreationReport { errors, warnings } = character.problems(rules);
    let problem = |error| {
        move |persona_sr5_core::character::Problem { area, text }| Problem {
            tab: tab_of(rules, &area, shown),
            error,
            area,
            text,
        }
    };
    errors
        .into_iter()
        .map(problem(true))
        .chain(warnings.into_iter().map(problem(false)))
        .collect()
}

/// The first shown tab that sets what the area is about; the rest is on the Creation tab.
fn tab_of(rules: &Rules, area: &Area, shown: &[Tab]) -> Tab {
    let tabs = match area {
        // In play the Karma is all there is left to it.
        Area::Creation => [Tab::Career, Tab::Creation],
        Area::Attributes => [Tab::Attributes; 2],
        Area::Skills | Area::Knowledge => [Tab::Skills; 2],
        Area::Qualities => [Tab::Qualities; 2],
        Area::Quality(id) => {
            let quality = rules.qualities.iter().find(|q| q.id == *id);
            let tab = quality.and_then(|q| picked_on(rules, q));
            [tab.unwrap_or(Tab::Qualities), Tab::Qualities]
        }
        Area::Drake => [Tab::Drake, Tab::Qualities],
        Area::Contacts => [Tab::Contacts; 2],
        Area::Gear | Area::Item(_) | Area::Essence | Area::Foci => [Tab::Gear; 2],
        Area::Lifestyle => [Tab::Lifestyle; 2],
        Area::Magic | Area::Powers => [Tab::Magic; 2],
        // On the tab of the character's own attribute.
        Area::FreeSkills => [Tab::Magic, Tab::Resonance],
        Area::Resonance => [Tab::Resonance; 2],
        Area::Rules => [Tab::Rules; 2],
    };
    let tab = tabs.into_iter().find(|tab| shown.contains(tab));
    tab.unwrap_or(Tab::Creation)
}

/// Karma, points left and problems, beside every tab.
pub(super) fn panel(
    rules: &Rules,
    character: &Character,
    problems: Vec<Problem>,
    cx: &mut Context<Persona>,
) -> impl IntoElement + use<> {
    let border = cx.theme().sidebar_border;
    div()
        .id("panel")
        .v_flex()
        .flex_none()
        .w(px(300.0))
        .h_full()
        .border_l_1()
        .border_color(border)
        .bg(cx.theme().sidebar)
        .child(
            div()
                .id("panel-body")
                .v_flex()
                .flex_1()
                .p_4()
                .gap_5()
                .text_sm()
                .child(karma(rules, character, cx))
                .children(points(rules, character, cx))
                .child(to_fix(rules, problems, cx))
                .overflow_y_scrollbar(),
        )
}

fn karma(rules: &Rules, character: &Character, cx: &App) -> Div {
    let (spent, budget) = character.karma_budget(rules);
    let (number, about) = left_of(budget - spent, budget.to_string(), |n| n.to_string());
    let gauge = gauge(tr!("Karma"), number, about, spent, budget, cx);
    if character.career.is_some() {
        // What it went to is in the log.
        return gauge;
    }
    let karma = character.karma(rules);
    let contacts = karma
        .contacts
        .saturating_sub(character.free_contact_karma(rules));
    let parts = [
        (tr!("Metatype"), karma.metatype),
        (tr!("Magic type"), karma.magic_type),
        (tr!("Attributes"), karma.attributes),
        (tr!("Active skills"), karma.active_skills),
        (tr!("Specializations"), karma.specializations),
        (tr!("Knowledge skills"), karma.knowledge),
        (tr!("Spells"), karma.spells),
        (tr!("Power Points"), karma.power_points),
        (
            match character.submerges(rules) {
                true => tr!("Submersion"),
                false => tr!("Initiation"),
            },
            karma.initiation,
        ),
        (tr!("Magical groups"), karma.magical_groups),
        (tr!("Enhancements"), karma.enhancements),
        (tr!("Complex forms"), karma.complex_forms),
        (tr!("Sprites"), karma.sprites),
        (tr!("Contacts"), contacts),
        (tr!("Positive qualities"), karma.positive_qualities),
        (tr!("Foci"), karma.foci),
        (tr!("Nuyen"), karma.gear),
    ]
    .map(|(label, karma)| (label, i64::from(karma)));
    let gains = [
        (tr!("Negative qualities"), karma.negative_qualities),
        (tr!("Swapped spells"), karma.swapped_spells),
    ]
    .map(|(label, karma)| (label, -i64::from(karma)));
    gauge.children(
        parts
            .into_iter()
            .chain(gains)
            .filter(|(_, karma)| *karma != 0)
            .map(|(label, karma)| line(label.into(), karma.to_string(), false, cx)),
    )
}

/// A budget's number and what it says: ("5", "left of 25") or ("3", "over 25").
pub(super) fn left_of(left: i64, budget: String, show: fn(u64) -> String) -> (String, String) {
    let about = if left < 0 {
        tr!("over {budget}", budget)
    } else {
        tr!("left of {budget}", budget)
    };
    (show(left.unsigned_abs()), about)
}

/// What is left of a budget, over ticks that fill as it is spent.
pub(super) fn gauge(
    title: &'static str,
    left: String,
    about: String,
    spent: i64,
    budget: i64,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let filled = gauge_ticks(spent, budget);
    let ticks = div()
        .h_flex()
        .items_end()
        .gap(px(3.0))
        .py_1()
        .children((1..=TICKS).map(|tick| {
            let height = if tick % 5 == 0 { 18.0 } else { 10.0 };
            let color = if tick <= filled {
                theme.primary
            } else {
                theme.border
            };
            div().flex_1().h(px(height)).bg(color)
        }));
    let mut number = heading(left, cx).text_3xl();
    if spent > budget {
        number = number.text_color(theme.danger);
    }
    let about = muted(about, cx).pb_1();
    div()
        .v_flex()
        .child(heading(title, cx))
        .child(
            div()
                .h_flex()
                .items_end()
                .gap_2()
                .child(number)
                .child(about),
        )
        .child(ticks)
}

const TICKS: i64 = 25;

/// How many of the gauge's ticks the spent Karma fills; any spending fills one.
fn gauge_ticks(spent: i64, budget: i64) -> i64 {
    if spent <= 0 {
        return 0;
    }
    (spent * TICKS / budget.max(1)).clamp(1, TICKS)
}

/// The creation pools and what the character gets free of Karma then, and the Power Points.
fn points(rules: &Rules, character: &Character, cx: &App) -> Option<Div> {
    let mut lines = Vec::new();
    let creating = character.career.is_none();
    let pools = creating.then(|| character.pools(rules));
    for pool in pools.into_iter().flatten() {
        let left = i64::from(pool.available) - i64::from(pool.used);
        let bad = left < 0 || (pool.exact && left > 0);
        let label = match translated(pool.name) {
            Some(name) => capitalized(name),
            // "attribute points" -> "Attributes"
            None => {
                let name = pool.name.trim_end_matches(" points");
                let plural = if name.ends_with("knowledge") { "" } else { "s" };
                capitalized(name) + plural
            }
        };
        lines.push(line(
            label,
            match left {
                0.. => tr!("{left} of {available}", left, available = pool.available),
                _ => tr!(
                    "{over} over {available}",
                    over = -left,
                    available = pool.available
                ),
            },
            bad,
            cx,
        ));
    }
    let free = creating.then(|| character.free_of_karma(rules));
    let free = free.into_iter().flatten();
    for (label, free, used) in free.filter(|(_, free, _)| *free > 0) {
        let left = free.saturating_sub(used);
        lines.push(line(
            label.into(),
            tr!("{left} of {available}", left, available = free),
            false,
            cx,
        ));
    }
    let (spent, available) = character.power_points(rules);
    if spent > 0.0 || available > 0.0 {
        let left = available - spent;
        lines.push(line(
            tr!("Power Points").into(),
            tr!(
                "{left} of {available}",
                left = decimal(left),
                available = decimal(available)
            ),
            left < 0.0,
            cx,
        ));
    }
    let title = heading(tr!("Points left"), cx);
    (!lines.is_empty()).then(|| div().v_flex().child(title).children(lines))
}

/// The problems, errors first; a click opens the tab each is on.
fn to_fix(rules: &Rules, problems: Vec<Problem>, cx: &mut Context<Persona>) -> Div {
    let section = div().v_flex().gap_1().child(heading(tr!("To fix"), cx));
    if problems.is_empty() {
        return section.child(muted(tr!("Nothing left to fix."), cx));
    }
    let rows = problems.into_iter().enumerate().map(|(i, problem)| {
        let area = gear_area_of(rules, &problem.area);
        let theme = cx.theme();
        let (icon, color) = if problem.error {
            (IconName::CircleAlert, theme.danger)
        } else {
            (IconName::TriangleAlert, theme.warning)
        };
        let tab = problem.tab;
        // The view of the tab it is fixed in.
        let knowledge = problem.area == Area::Knowledge;
        let powers = problem.area == Area::Powers;
        let text = capitalized(&with_names(rules, &problem.text));
        let content = div()
            .h_flex()
            .items_start()
            .gap_2()
            .w_full()
            .whitespace_normal()
            .child(Icon::new(icon).small().mt_1().text_color(color))
            .child(
                div()
                    .v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(text.clone())
                    .child(muted(tab.name(), cx).text_xs()),
            );
        Button::new(("problem", i))
            .ghost()
            .h_auto()
            .w_full()
            .p_1()
            .accessibility_label(text)
            .child(content)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.tab = tab;
                if tab == Tab::Skills {
                    this.skills.knowledge = knowledge;
                }
                if tab == Tab::Magic {
                    this.show_powers = powers;
                }
                if tab == Tab::Gear
                    && let Some(area) = area
                {
                    this.gear_area = area;
                }
                cx.notify();
            }))
    });
    section.children(rows.collect::<Vec<_>>())
}

/// A core message with the names of the ids it quotes; what has none stays quoted.
pub(super) fn with_names(rules: &Rules, message: &str) -> String {
    let mut shown = String::new();
    let mut rest = message;
    while let Some((before, after)) = rest.split_once('`')
        && let Some((id, after)) = after.split_once('`')
    {
        shown += before;
        shown += &name_of(rules, id).map_or(quoted(id), String::clone);
        rest = after;
    }
    shown + rest
}

/// The name of any entry: its id says what kind it is, so no two share one.
fn name_of<'a>(rules: &'a Rules, id: &str) -> Option<&'a String> {
    let book = rules.books.iter().find(|b| b.id == id).map(|b| &b.name);
    let mut categories = rules.texts["en"].keys();
    book.or_else(|| categories.find_map(|category| Some(&rules.text(*category, id)?.name)))
}

#[cfg(test)]
mod tests;
