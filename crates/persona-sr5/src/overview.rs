use super::*;

/// One of the five priority columns.
pub(super) type PriorityField = fn(&mut Priorities) -> &mut Priority;

pub(super) fn overview(
    rules: &Rules,
    character: &Character,
    name: &Entity<InputState>,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let metatypes = rules
        .metatypes
        .iter()
        .filter(|m| allowed(rules, character, "metatypes", &m.id))
        .map(|m| (display_name(rules, "metatypes", &m.id), m.id.clone()))
        .collect();
    let (method, level, priorities) = match &character.creation {
        Creation::PointBuy { level } => (POINT_BUY, *level, None),
        Creation::Priority { level, priorities } => (PRIORITY, *level, Some(*priorities)),
        Creation::SumToTen { level, priorities } => (SUM_TO_TEN, *level, Some(*priorities)),
    };
    let every_method = character.rules.every_creation_method();
    let methods = [PRIORITY, SUM_TO_TEN, POINT_BUY]
        .into_iter()
        .filter(|m| every_method || *m == PRIORITY)
        .map(|m| (m.to_string(), rules_action(move |r, c| set_method(r, c, m))))
        .collect();
    let narrow = |menu: AnyElement| cell(220.0).child(menu);
    let mut basics = div()
        .v_flex()
        .gap_2()
        .child(heading("Character", cx))
        .child(field("Name", Input::new(name), cx))
        .child(field(
            "Metatype",
            narrow(select(
                "metatype",
                display_name(rules, "metatypes", &character.metatype),
                metatypes,
                cx,
                set_metatype,
            )),
            cx,
        ))
        .child(field(
            "Magic type",
            narrow(magic_type_menu(rules, character, cx)),
            cx,
        ));
    if let Some(menu) = dracomorphosis_menu(rules, character, cx) {
        basics = basics.child(field("Drake", narrow(menu), cx));
    }
    basics = basics.child(field(
        "Creation method",
        narrow(menu("method", method.into(), methods, cx)),
        cx,
    ));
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
            |_, c, l| *creation_parts(&mut c.creation).0 = (l != Level::Standard).then_some(l),
        );
        basics = basics
            .child(field("Play level", narrow(level), cx))
            .child(heading("Priorities", cx).mt_4())
            .children(
                PRIORITY_COLUMNS
                    .map(|column| priority_row(rules, character, priorities, column, cx)),
            );
    }
    columns(480.0, basics, checked_stats(rules, character, cx))
}

/// The character's `stats`, once its references are valid.
pub(super) fn checked_stats(rules: &Rules, character: &Character, cx: &App) -> Div {
    if character.check(rules).is_empty() {
        return stats(rules, character, cx);
    }
    div()
        .v_flex()
        .gap_1()
        .child(heading("Derived values", cx))
        .child(HIDDEN_BY_ERRORS)
}

/// A priority column's title, its letter, and what a letter gives the character.
type PriorityColumn = (
    &'static str,
    PriorityField,
    fn(&Rules, &Character, &PriorityRow) -> String,
);

const PRIORITY_COLUMNS: [PriorityColumn; 5] = [
    ("Metatype", |p| &mut p.metatype, metatype_gives),
    (
        "Attributes",
        |p| &mut p.attributes,
        |_, _, row| counted(row.attribute_points, "point"),
    ),
    ("Magic", |p| &mut p.magic, magic_gives),
    (
        "Skills",
        |p| &mut p.skills,
        |_, _, row| {
            let groups = counted(row.skill_group_points, "group point");
            format!("{}, {groups}", counted(row.skill_points, "skill point"))
        },
    ),
    // shortcut: the priority table has no nuyen yet, show it once stage 9 (gear) adds it.
    (
        "Resources",
        |p| &mut p.resources,
        |_, _, _| "Nuyen follows with gear".into(),
    ),
];

/// A column's letter menu and what the chosen letter gives; the menu says it for each letter.
fn priority_row(
    rules: &Rules,
    character: &Character,
    mut priorities: Priorities,
    (label, letter_of, gives): PriorityColumn,
    cx: &mut Context<Persona>,
) -> Div {
    let gives = |letter: Priority| {
        let row = rules.priority.get(&letter);
        row.map_or(String::new(), |row| gives(rules, character, row))
    };
    let current = *letter_of(&mut priorities);
    let letters = LETTERS
        .map(|letter| {
            let action = rules_action(move |r, c| set_priority(r, c, letter_of, letter));
            (format!("{letter:?}: {}", gives(letter)), action)
        })
        .to_vec();
    let id = format!("priority-{label}");
    let choice = div()
        .h_flex()
        .gap_3()
        .child(cell(52.0).child(menu(id, format!("{current:?}"), letters, cx)))
        .child(div().flex_1().min_w_0().child(gives(current)));
    field(label, choice, cx)
}

fn metatype_gives(rules: &Rules, character: &Character, row: &PriorityRow) -> String {
    let id = &character.metatype;
    let metatype = display_name(rules, "metatypes", id);
    match row.special_attribute_points.get(id) {
        Some(&points) => format!("{metatype}, {}", counted(points, "special point")),
        None => format!("Not available for {metatype}"),
    }
}

fn magic_gives(rules: &Rules, character: &Character, row: &PriorityRow) -> String {
    let Some(magic) = &character.magic else {
        return "Nothing without a magic type".into();
    };
    let kind = rules.magic_types.iter().find(|t| t.id == magic.kind);
    let (Some(kind), Some(option)) = (kind, row.magic.get(&magic.kind)) else {
        let name = display_name(rules, "magic-types", &magic.kind);
        return format!("Not available for {name}");
    };
    let mut gives = vec![format!("{:?} {}", kind.attribute, option.rating)];
    for (choice, noun) in [
        (&option.free_skills, "skill"),
        (&option.free_skill_groups, "skill group"),
    ] {
        if let Some(choice) = choice {
            let count = counted(choice.count.into(), noun);
            gives.push(format!("{count} at {}", choice.rating));
        }
    }
    for (count, noun) in [
        (option.spells, "spell"),
        (option.complex_forms, "complex form"),
    ] {
        if count > 0 {
            gives.push(counted(count, noun));
        }
    }
    gives.join(", ")
}

pub(super) fn counted(count: u16, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

/// The derived values and test pools of the character, or of its dracoform.
pub(super) fn stats(rules: &Rules, character: &Character, cx: &App) -> Div {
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
    let mut combat = vec![
        ("Initiative", initiative(&d.initiative)),
        ("Astral initiative", initiative(&d.astral_initiative)),
        (
            "Physical / stun monitor",
            format!("{} / {}", d.physical_monitor, d.stun_monitor),
        ),
        ("Overflow", d.overflow.to_string()),
        ("Wound modifier", wounds),
        ("Damage Resistance", test(Test::DamageResistance)),
        ("Toxin Resistance", test(Test::ToxinResistance)),
        ("Surprise (3)", test(Test::Surprise)),
    ];
    // An adept's tradition gives no spellcasting Drain.
    if character.follows_tradition(rules) && character.tradition(rules).is_some() {
        combat.push(("Drain", test(Test::Drain)));
    }
    if character
        .magic
        .as_ref()
        .is_some_and(|m| matches!(m.kind.as_str(), ADEPT | MYSTIC_ADEPT))
    {
        combat.push(("Adept Drain", test(Test::AdeptDrain)));
    }
    let mut armor = d.armor.to_string();
    if d.hardened_armor > 0 {
        armor += &format!(" ({} hardened)", d.hardened_armor);
    }
    if d.hardened_mystic_armor > 0 {
        armor += &format!("; {} hardened mystic", d.hardened_mystic_armor);
    }
    let limits = vec![
        ("Physical", d.physical_limit.to_string()),
        ("Mental", d.mental_limit.to_string()),
        ("Social", d.social_limit.to_string()),
    ];
    let mut tests = vec![
        ("Composure", test(Test::Composure)),
        ("Judge Intentions", test(Test::JudgeIntentions)),
        ("Memory", test(Test::Memory)),
    ];
    if character.qualities.iter().any(|q| q.id == "unsteady-hands") {
        tests.push(("Unsteady Hands (4)", test(Test::UnsteadyHands)));
    }
    let mentor;
    if let Some(t) = character.mentor_test(rules) {
        mentor = t
            .threshold
            .map_or("Mentor".to_owned(), |n| format!("Mentor ({n})"));
        tests.push((&mentor, test(Test::Mentor)));
    }
    tests.push(("Lift / carry", format!("{} / {} kg", d.lift, d.carry)));
    tests.push(("Walk / run", format!("{} / {} m", d.walk, d.run)));
    // What most characters have none of is listed only when there is some.
    let some = |(_, value): &(&str, String)| !matches!(&**value, "" | "0");
    let biofeedback = d.biofeedback_filtering.to_string();
    let extras = [
        ("Armor", armor),
        ("Reach", d.reach.to_string()),
        ("Biofeedback filtering", biofeedback),
    ];
    combat.extend(extras.into_iter().filter(some));
    let extras = [
        ("Notoriety", d.notoriety.to_string()),
        ("Situational dice", situational),
    ];
    tests.extend(extras.into_iter().filter(some));
    let sections = [
        ("Combat", combat),
        ("Limits", limits),
        ("Tests and movement", tests),
    ];
    div()
        .v_flex()
        .gap_5()
        .text_sm()
        .children(sections.map(|(title, lines)| {
            div()
                .v_flex()
                .child(heading(title, cx).text_base())
                .children(
                    lines
                        .into_iter()
                        .map(|(label, value)| line(label.into(), value, false, cx)),
                )
        }))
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
pub(super) fn set_method(rules: &Rules, c: &mut Character, method: &str) {
    let (Creation::Priority { level, priorities } | Creation::SumToTen { level, priorities }) =
        c.creation
    else {
        if method != POINT_BUY {
            c.convert_from_point_buy(rules, method == SUM_TO_TEN);
        }
        return;
    };
    refit(rules, c, |c| {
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
        }
    });
}

/// A new magic letter brings a new magic option, whose free skills are chosen anew.
pub(super) fn set_priority(
    rules: &Rules,
    c: &mut Character,
    field: PriorityField,
    letter: Priority,
) {
    if matches!(c.creation, Creation::PointBuy { .. }) {
        return;
    }
    refit(rules, c, |c| {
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
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_say_what_they_give() {
        let (rules, mut c) = rules_and_human();
        let gives = |c: &Character, letter: Priority| {
            PRIORITY_COLUMNS.map(|(_, _, gives)| gives(&rules, c, &rules.priority[&letter]))
        };
        let [metatype, attributes, magic, skills, _] = gives(&c, Priority::A);
        assert_eq!(metatype, "Human, 9 special points");
        assert_eq!(attributes, "24 points");
        assert_eq!(magic, "Nothing without a magic type");
        assert_eq!(skills, "46 skill points, 10 group points");

        c.metatype = "dwarf".into();
        assert_eq!(gives(&c, Priority::C)[0], "Dwarf, 1 special point");
        assert_eq!(gives(&c, Priority::E)[0], "Not available for Dwarf");

        for (kind, letter, expected) in [
            ("magician", Priority::A, "Magic 6, 2 skills at 5, 10 spells"),
            (
                "aspected-magician",
                Priority::B,
                "Magic 5, 1 skill group at 4",
            ),
            (
                "technomancer",
                Priority::C,
                "Resonance 3, 3 skills at 2, 3 complex forms",
            ),
            ("magician", Priority::E, "Not available for Magician"),
        ] {
            c.magic = Some(Magic {
                kind: kind.into(),
                ..Magic::default()
            });
            assert_eq!(gives(&c, letter)[2], expected);
        }
    }
}
