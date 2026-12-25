use super::*;

/// Something to fix, and the tab where that is done.
#[derive(Debug, PartialEq)]
pub(super) struct Problem {
    pub(super) tab: Tab,
    /// Otherwise a warning.
    pub(super) error: bool,
    text: String,
}

impl Problem {
    /// Fixed in the Skills tab's knowledge view, not among the active skills.
    fn about_knowledge(&self) -> bool {
        let text = self.text.strip_prefix("unknown ").unwrap_or(&self.text);
        self.tab == Tab::Skills && !text.starts_with("skill")
    }

    /// Fixed among a mystic adept's powers, not beside the tradition.
    fn about_powers(&self) -> bool {
        let text = self.text.strip_prefix("unknown ").unwrap_or(&self.text);
        // Ids such as `powerbolt` have the word in them too.
        let formula = ["spell", "preparation", "ritual"];
        self.tab == Tab::Magic
            && !formula.iter().any(|start| text.starts_with(start))
            && POWER_PARTS.iter().any(|part| text.contains(part))
    }
}

/// What [`Character::problems`] finds, each with its tab.
pub(super) fn problems(rules: &Rules, character: &Character, shown: &[Tab]) -> Vec<Problem> {
    let CreationReport { errors, warnings } = character.problems(rules);
    let problem = |error| {
        move |text: String| Problem {
            tab: problem_tab(rules, &text, shown),
            error,
            text,
        }
    };
    errors
        .into_iter()
        .map(problem(true))
        .chain(warnings.into_iter().map(problem(false)))
        .collect()
}

/// What core messages start with, and the tab they are about; the rest is on the Creation tab.
// shortcut: reads the English message text, give core problems a typed area once messages are translated.
const SUBJECTS: [(&str, Tab); 43] = [
    ("attribute", Tab::Attributes),
    ("special attribute", Tab::Attributes),
    ("only one physical or mental attribute", Tab::Attributes),
    ("Body:", Tab::Attributes),
    ("Agility:", Tab::Attributes),
    ("Reaction:", Tab::Attributes),
    ("Strength:", Tab::Attributes),
    ("Willpower:", Tab::Attributes),
    ("Logic:", Tab::Attributes),
    ("Intuition:", Tab::Attributes),
    ("Charisma:", Tab::Attributes),
    ("Edge:", Tab::Attributes),
    ("Magic:", Tab::Attributes),
    ("Resonance:", Tab::Attributes),
    ("skill", Tab::Skills),
    ("knowledge", Tab::Skills),
    ("free knowledge", Tab::Skills),
    ("native language", Tab::Skills),
    ("no native language", Tab::Skills),
    ("quality", Tab::Qualities),
    ("positive qualities", Tab::Qualities),
    ("negative qualities", Tab::Qualities),
    ("spirit affinity", Tab::Qualities),
    ("only one", Tab::Qualities),
    ("matrix action", Tab::Qualities),
    ("contact", Tab::Contacts),
    ("gear", Tab::Gear),
    ("nuyen", Tab::Gear),
    ("lifestyle", Tab::Lifestyle),
    ("entertainment", Tab::Lifestyle),
    ("Essence", Tab::Gear),
    ("foci:", Tab::Gear),
    ("complex form", Tab::Resonance),
    ("drake", Tab::Drake),
    ("spell", Tab::Magic),
    ("preparation", Tab::Magic),
    ("ritual", Tab::Magic),
    ("tradition", Tab::Magic),
    ("mentor", Tab::Magic),
    ("book", Tab::Rules),
    ("ruleset", Tab::Rules),
    ("option", Tab::Rules),
    ("choice", Tab::Rules),
];

/// Parts of messages about adept powers, which name their subject later on.
const POWER_PARTS: [&str; 3] = ["power", "Power Points", "Way discounts"];
/// The same for the rest of the Magic tab.
const MAGIC_PARTS: [&str; 4] = [
    "needs a tradition",
    "free spells",
    "swapped spells",
    "free skill",
];

/// Parts of quality messages about what another tab sets.
const SET_ELSEWHERE: [(&str, Tab); 6] = [
    ("only one Way", Tab::Magic),
    ("only one mentor", Tab::Magic),
    ("drake type", Tab::Drake),
    ("drake power", Tab::Drake),
    (" element", Tab::Drake),
    ("owes", Tab::Drake),
];

/// The tab that sets the quality a message starts with, when that is not Qualities.
fn quality_set_on(rules: &Rules, text: &str) -> Option<Tab> {
    let (id, _) = text.strip_prefix("quality `")?.split_once('`')?;
    picked_on(rules, rules.qualities.iter().find(|q| q.id == id)?)
}

fn problem_tab(rules: &Rules, text: &str, shown: &[Tab]) -> Tab {
    let text = text.strip_prefix("unknown ").unwrap_or(text);
    let subject = SUBJECTS.iter().find(|(start, _)| text.starts_with(start));
    let elsewhere = SET_ELSEWHERE
        .iter()
        .find(|(part, tab)| text.contains(part) && shown.contains(tab))
        .map(|(_, tab)| *tab)
        .or_else(|| quality_set_on(rules, text).filter(|tab| shown.contains(tab)));
    let tab = if let (Some((_, Tab::Qualities)), Some(tab)) = (subject, elsewhere) {
        tab
    } else if let Some((_, tab)) = subject {
        *tab
    } else if text.contains("free complex forms") {
        Tab::Resonance
    } else if POWER_PARTS
        .iter()
        .chain(&MAGIC_PARTS)
        .any(|part| text.contains(part))
    {
        // Free skills are chosen on the tab of the character's own attribute.
        if shown.contains(&Tab::Magic) {
            Tab::Magic
        } else {
            Tab::Resonance
        }
    } else {
        Tab::Creation
    };
    if shown.contains(&tab) {
        tab
    } else {
        Tab::Creation
    }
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
                .child(points(rules, character, cx))
                .child(to_fix(rules, problems, cx))
                .overflow_y_scrollbar(),
        )
}

fn karma(rules: &Rules, character: &Character, cx: &App) -> Div {
    let (spent, budget) = character.karma_budget(rules);
    let left = budget - spent;
    let karma = character.karma(rules);
    let contacts = karma
        .contacts
        .saturating_sub(character.free_contact_karma(rules));
    let parts = [
        ("Metatype", karma.metatype),
        ("Magic type", karma.magic_type),
        ("Attributes", karma.attributes),
        ("Active skills", karma.active_skills),
        ("Specializations", karma.specializations),
        ("Knowledge skills", karma.knowledge),
        ("Spells", karma.spells),
        ("Power Points", karma.power_points),
        ("Complex forms", karma.complex_forms),
        ("Contacts", contacts),
        ("Positive qualities", karma.positive_qualities),
        ("Foci", karma.foci),
        ("Nuyen", karma.gear),
    ]
    .map(|(label, karma)| (label, i64::from(karma)));
    let gains = [
        ("Negative qualities", karma.negative_qualities),
        ("Swapped spells", karma.swapped_spells),
    ]
    .map(|(label, karma)| (label, -i64::from(karma)));
    let (number, about) = left_of(left, budget.to_string(), |n| n.to_string());
    gauge("Karma", number, about, spent, budget, cx).children(
        parts
            .into_iter()
            .chain(gains)
            .filter(|(_, karma)| *karma != 0)
            .map(|(label, karma)| line(label.into(), karma.to_string(), false, cx)),
    )
}

/// A budget's number and what it says: ("5", "left of 25") or ("3", "over 25").
pub(super) fn left_of(left: i64, budget: String, show: fn(u64) -> String) -> (String, String) {
    let about = if left < 0 { "over" } else { "left of" };
    (show(left.unsigned_abs()), format!("{about} {budget}"))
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

/// The creation pools, then what the character gets free of Karma.
fn points(rules: &Rules, character: &Character, cx: &App) -> Div {
    let mut section = div().v_flex().child(heading("Points left", cx));
    for pool in character.pools(rules) {
        let left = i64::from(pool.available) - i64::from(pool.used);
        let bad = left < 0 || (pool.exact && left > 0);
        // "attribute points" -> "Attributes"
        let name = pool.name.trim_end_matches(" points");
        let plural = if name.ends_with("knowledge") { "" } else { "s" };
        let label = capitalized(name) + plural;
        section = section.child(line(
            label,
            match left {
                0.. => format!("{left} of {}", pool.available),
                _ => format!("{} over {}", -left, pool.available),
            },
            bad,
            cx,
        ));
    }
    let free = character.free_of_karma(rules);
    for (label, free, used) in free.into_iter().filter(|(_, free, _)| *free > 0) {
        let left = free.saturating_sub(used);
        section = section.child(line(label.into(), format!("{left} of {free}"), false, cx));
    }
    let (spent, available) = character.power_points(rules);
    if spent > 0.0 || available > 0.0 {
        let left = available - spent;
        section = section.child(line(
            "Power Points".into(),
            format!("{left} of {available}"),
            left < 0.0,
            cx,
        ));
    }
    section
}

/// The problems, errors first; a click opens the tab each is on.
fn to_fix(rules: &Rules, problems: Vec<Problem>, cx: &mut Context<Persona>) -> Div {
    let section = div().v_flex().gap_1().child(heading("To fix", cx));
    if problems.is_empty() {
        return section.child(muted("Nothing left to fix.", cx));
    }
    let rows = problems.into_iter().enumerate().map(|(i, problem)| {
        let area = gear_named_in(rules, &problem.text);
        let theme = cx.theme();
        let (icon, color) = if problem.error {
            (IconName::CircleAlert, theme.danger)
        } else {
            (IconName::TriangleAlert, theme.warning)
        };
        let tab = problem.tab;
        let knowledge = problem.about_knowledge();
        let powers = problem.about_powers();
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
                    .child(muted(format!("{tab:?}"), cx).text_xs()),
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

/// What stands before a quoted id in core messages, and the category of its name; the
/// longer of two endings comes first.
const NAMED: [(&str, &str); 29] = [
    ("metatype", "metatypes"),
    ("magic type", "magic-types"),
    ("tradition", "traditions"),
    ("spell", "spells"),
    ("preparation", "spells"),
    ("ritual", "rituals"),
    ("complex form", "complex-forms"),
    ("drake power", "drake-powers"),
    ("drake type has", "drake-powers"),
    ("power", "adept-powers"),
    ("drake type", "drake-types"),
    ("element", "elements"),
    ("group", "skill-groups"),
    ("aspect", "skill-groups"),
    ("skill", "skills"),
    ("quality", "qualities"),
    ("ruled out by", "qualities"),
    ("mentor", "mentor-spirits"),
    ("atrix action", "matrix-actions"),
    ("spirit type", "spirits"),
    ("lifestyle option", "lifestyle-options"),
    ("entertainment", "entertainments"),
    ("lifestyle", "lifestyles"),
    ("option", "options"),
    ("gear", "gear"),
    ("into", "gear"),
    ("needs", "gear"),
    ("too high for", "gear"),
    ("for", "skills"),
];

/// A core message with the names of the ids it quotes; what has none stays quoted.
pub(super) fn with_names(rules: &Rules, message: &str) -> String {
    let mut shown = String::new();
    let mut rest = message;
    while let Some((before, quoted)) = rest.split_once('`')
        && let Some((id, after)) = quoted.split_once('`')
    {
        let kind = before.trim_end();
        let category = NAMED.iter().find(|(end, _)| kind.ends_with(end));
        // A part is named without its kind, after the item it is in.
        let category = category.map(|(_, category)| *category);
        let category = category.or(message.starts_with("gear").then_some("gear"));
        let book = kind.ends_with("book");
        let book = rules.books.iter().find(|b| book && b.id == id);
        let text = category.and_then(|category| rules.text("en", category, id));
        let name = book.map(|b| &b.name).or(text.map(|t| &t.name));
        shown += before;
        shown += &name.map_or(format!("\"{id}\""), String::clone);
        rest = after;
    }
    shown + rest
}

pub(super) fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use persona_sr5_core::character::{EntertainmentPick, LifestylePick};

    const ALL: [Tab; 12] = [
        Tab::Overview,
        Tab::Creation,
        Tab::Attributes,
        Tab::Skills,
        Tab::Qualities,
        Tab::Contacts,
        Tab::Gear,
        Tab::Lifestyle,
        Tab::Magic,
        Tab::Resonance,
        Tab::Drake,
        Tab::Rules,
    ];

    /// The tabs of the problems the character has after `edit`.
    #[track_caller]
    fn assert_tab(edit: impl FnOnce(&mut Character), message: &str, tab: Tab) {
        let (rules, mut c) = rules_and_human();
        edit(&mut c);
        let problems = problems(&rules, &c, &ALL);
        let found = problems.iter().find(|p| p.text.contains(message));
        assert_eq!(found.map(|p| p.tab), Some(tab), "{message}: {problems:#?}");
    }

    fn type_of(c: &mut Character, kind: &str) {
        let (rules, _) = rules_and_human();
        natural(c);
        set_magic_type(&rules, c, Some(kind.into()));
    }

    /// The human minimums, so that only the creation report has something to say.
    fn natural(c: &mut Character) {
        c.attributes = NATURAL.map(|a| (a, 1)).into();
        c.attributes.insert(Attribute::Edge, 2);
    }

    #[test]
    fn problems_open_the_tab_they_are_on() {
        assert_tab(|_| (), "Body: missing", Tab::Attributes);
        assert_tab(natural, "no native language", Tab::Skills);
        assert_tab(natural, "Karma:", Tab::Creation);
        let book = |c: &mut Character| c.rules.books.push("x".into());
        assert_tab(book, "unknown book", Tab::Rules);
        let option = |c: &mut Character| {
            c.rules.choices.insert("x".into(), "y".into());
        };
        assert_tab(option, "unknown option", Tab::Rules);
        let above = |c: &mut Character| {
            natural(c);
            c.attributes.insert(Attribute::Logic, 9);
        };
        assert_tab(above, "Logic: above", Tab::Attributes);
        let skill = |c: &mut Character| {
            natural(c);
            c.skills.push(SkillPick {
                id: "guns".into(),
                ..Default::default()
            });
        };
        assert_tab(skill, "unknown skill `guns`", Tab::Skills);
        let quality = |c: &mut Character| {
            natural(c);
            c.qualities.push(QualityPick {
                id: "lucky-socks".into(),
                ..Default::default()
            });
        };
        assert_tab(quality, "unknown quality", Tab::Qualities);
        let mentor = |c: &mut Character| {
            type_of(c, "magician");
            c.qualities.push(QualityPick {
                id: MENTOR_SPIRIT.into(),
                ..Default::default()
            });
        };
        assert_tab(mentor, "needs a mentor", Tab::Magic);
        let ways = |c: &mut Character| {
            type_of(c, ADEPT);
            c.rules.books.push("sg".into());
            let (rules, _) = rules_and_human();
            let ways = rules.qualities.iter().filter(|q| q.way.is_some()).take(2);
            c.qualities.extend(ways.map(|q| QualityPick {
                id: q.id.clone(),
                ..Default::default()
            }));
        };
        assert_tab(ways, "only one Way", Tab::Magic);
        assert_tab(|c| type_of(c, "magician"), "needs a tradition", Tab::Magic);
        assert_tab(|c| type_of(c, ADEPT), "Power Points:", Tab::Magic);
        let priority = |c: &mut Character| {
            natural(c);
            c.creation = Creation::Priority {
                level: None,
                priorities: Priorities {
                    metatype: Priority::D,
                    attributes: Priority::A,
                    magic: Priority::C,
                    skills: Priority::B,
                    resources: Priority::E,
                },
            };
        };
        assert_tab(priority, "attribute points: 0 spent", Tab::Attributes);
        assert_tab(priority, "skill group points: 0 spent", Tab::Skills);
        assert_tab(priority, "special attribute points", Tab::Attributes);
        let forms = |c: &mut Character| {
            priority(c);
            type_of(c, "technomancer");
        };
        let gear = |c: &mut Character| {
            natural(c);
            c.gear_karma = 10;
        };
        assert_tab(gear, "nuyen unspent", Tab::Gear);
        assert_tab(natural, "lifestyle: none chosen", Tab::Lifestyle);
        let gym = |c: &mut Character| {
            natural(c);
            let mut home = LifestylePick::new("street".into());
            home.entertainments = vec![EntertainmentPick::new("gym".into())];
            c.lifestyles = vec![home];
        };
        assert_tab(
            gym,
            "entertainment `gym`: not in the allowed",
            Tab::Lifestyle,
        );
        let converted = |c: &mut Character| {
            natural(c);
            c.gear_karma = u8::MAX;
        };
        assert_tab(converted, "Karma converted", Tab::Gear);
        assert_tab(forms, "free complex forms chosen", Tab::Resonance);
    }

    #[test]
    fn skill_problems_open_their_view() {
        let (rules, _) = rules_and_human();
        let view = |text: &str| {
            Problem {
                tab: problem_tab(&rules, text, &ALL),
                error: true,
                text: text.into(),
            }
            .about_knowledge()
        };
        assert!(view("no native language"));
        assert!(view("knowledge `Law`: above 6"));
        assert!(view("free knowledge points: 0 spent"));
        assert!(!view("unknown skill `guns`"));
        assert!(!view("skill group points: 0 spent"));
        assert!(!view("Logic: above 6"));
    }

    #[test]
    fn magic_problems_open_their_view() {
        let (rules, _) = rules_and_human();
        let view = |text: &str| {
            Problem {
                tab: problem_tab(&rules, text, &ALL),
                error: true,
                text: text.into(),
            }
            .about_powers()
        };
        assert!(view("Power Points: 1 unspent"));
        assert!(view("Way discounts: 4, at most 3"));
        assert!(view("mentor: free power `killing-hands` not picked"));
        assert!(!view("magician: needs a tradition"));
        assert!(!view("spell `powerbolt`: listed twice"));
        assert!(!view("unknown preparation `powerball`"));
    }

    #[test]
    fn quality_ids_and_hidden_tabs_do_not_mislead() {
        let (rules, _) = rules_and_human();
        assert_eq!(
            problem_tab(&rules, "drake: owed", &[Tab::Creation]),
            Tab::Creation
        );
        let named = "quality `elemental-focus`: requirements not met";
        assert_eq!(problem_tab(&rules, named, &ALL), Tab::Qualities);
        let element = "quality `drake`: unknown element `x`";
        assert_eq!(problem_tab(&rules, element, &ALL), Tab::Drake);
        // The mentor's skill is chosen beside it; without a Magic tab only Qualities has it.
        let mentor = "quality `mentor-spirit`: needs a skill";
        assert_eq!(problem_tab(&rules, mentor, &ALL), Tab::Magic);
        assert_eq!(
            problem_tab(&rules, mentor, &[Tab::Qualities]),
            Tab::Qualities
        );
        let drake = "quality `drake`: requirements not met";
        assert_eq!(problem_tab(&rules, drake, &ALL), Tab::Creation);
        let shown = [Tab::Creation, Tab::Resonance];
        assert_eq!(
            problem_tab(&rules, "free skill `x`", &shown),
            Tab::Resonance
        );
    }

    #[test]
    fn messages_show_names_for_ids() {
        let (rules, _) = rules_and_human();
        for (message, shown) in [
            (
                "magic type `mystic-adept`: not available at priority E",
                "magic type Mystic Adept: not available at priority E",
            ),
            ("unknown metatype `dragon`", "unknown metatype \"dragon\""),
            ("knowledge `Law`: above 6", "knowledge \"Law\": above 6"),
            ("book `sg`: x", "book Street Grimoire: x"),
            (
                "gear `vision/contacts`: `vision/smartlink` is not at its rating",
                "gear Contacts: Smartlink is not at its rating",
            ),
            (
                "power `improved-ability`: level 3, at most 2 for `pistols` rated 4",
                "power Improved Ability (Skill): level 3, at most 2 for Pistols rated 4",
            ),
            (
                "the drake type has `dual-natured` already",
                "the drake type has Dual Natured already",
            ),
            ("a lone ` stays", "a lone ` stays"),
        ] {
            assert_eq!(with_names(&rules, message), shown);
        }
    }

    #[test]
    fn a_budget_says_what_is_left_or_over() {
        let shown = |left| left_of(left, "25".into(), |n| n.to_string());
        assert_eq!(shown(5), ("5".into(), "left of 25".into()));
        assert_eq!(shown(-3), ("3".into(), "over 25".into()));
    }

    #[test]
    fn gauge_stays_on_its_scale() {
        for (spent, budget, ticks) in [
            (-5, 25, 0),
            (0, 25, 0),
            (8, 25, 8),
            (40, 25, 25),
            (3, 800, 1),
            (400, 800, 12),
        ] {
            assert_eq!(gauge_ticks(spent, budget), ticks, "{spent} of {budget}");
        }
    }
}
