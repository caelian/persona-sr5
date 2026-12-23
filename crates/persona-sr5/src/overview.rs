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
    let (level, priorities) = match &character.creation {
        Creation::PointBuy { level } => (*level, None),
        Creation::Priority { level, priorities } | Creation::SumToTen { level, priorities } => {
            (*level, Some(*priorities))
        }
    };
    let method = method_menu(
        "method",
        &character.rules,
        character.creation.method(),
        cx,
        |m| rules_action(move |r, c| set_method(r, c, m)),
    );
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
    basics = basics.child(field("Creation method", narrow(method), cx));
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
            .child(priorities_head(rules, character, priorities, cx))
            .children(
                PRIORITY_COLUMNS
                    .map(|column| priority_row(rules, character, priorities, column, cx)),
            );
    }
    basics = basics.child(field(
        "Karma to nuyen",
        gear_karma(rules, character, cx),
        cx,
    ));
    columns(480.0, basics, checked_stats(rules, character, cx))
}

/// The Karma turned into nuyen, and all nuyen the character has to spend.
fn gear_karma(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let max = character.gear_karma_max(rules);
    let set = |rules: &Rules, c: &mut Character, karma: u8| {
        c.gear_karma = karma.min(c.gear_karma_max(rules));
    };
    let steps = stepper("gear-karma".into(), character.gear_karma, 0..=max, cx, set);
    let total = format!("{} to spend", nuyen(character.nuyen(rules)));
    div().h_flex().gap_3().child(steps).child(note(total, cx))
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

/// What a priority letter gives the character, or why it is not available.
pub(super) type Gives = Result<String, String>;

/// A priority column's title, its letter, and what a letter gives the character.
pub(super) type PriorityColumn = (
    &'static str,
    PriorityField,
    fn(&Rules, &Character, &PriorityRow) -> Gives,
);

pub(super) const PRIORITY_COLUMNS: [PriorityColumn; 5] = [
    ("Metatype", |p| &mut p.metatype, metatype_gives),
    (
        "Attributes",
        |p| &mut p.attributes,
        |_, _, row| Ok(counted(row.attribute_points, "point")),
    ),
    ("Magic", |p| &mut p.magic, magic_gives),
    (
        "Skills",
        |p| &mut p.skills,
        |_, _, row| {
            let groups = counted(row.skill_group_points, "group point");
            Ok(format!(
                "{}, {groups}",
                counted(row.skill_points, "skill point")
            ))
        },
    ),
    (
        "Resources",
        |p| &mut p.resources,
        |_, character, row| {
            let level = character.creation.level().unwrap_or(Level::Standard);
            Ok(nuyen(row.resources[&level]))
        },
    ),
];

/// The title and, under Sum to Ten, the points the letters cost.
fn priorities_head(rules: &Rules, character: &Character, priorities: Priorities, cx: &App) -> Div {
    let head = div()
        .h_flex()
        .mt_4()
        .gap_2p5()
        .child(heading("Priorities", cx));
    if !matches!(character.creation, Creation::SumToTen { .. }) {
        return head;
    }
    let (spent, total) = (
        priorities.sum_to_ten(rules),
        rules.creation.sum_to_ten_total,
    );
    let mut sum = note(format!("{spent} of {total} points spent"), cx);
    if spent > total {
        sum = sum.text_color(cx.theme().danger);
    }
    head.child(sum)
}

/// A column's letter menu and what the chosen letter gives. The menu says it for each
/// letter, greys out those not available, and names the column a letter is swapped with or,
/// under Sum to Ten, its cost and the new total.
fn priority_row(
    rules: &Rules,
    character: &Character,
    mut priorities: Priorities,
    (label, letter_of, gives): PriorityColumn,
    cx: &mut Context<Persona>,
) -> Div {
    let at = |gives: fn(&Rules, &Character, &PriorityRow) -> Gives, letter: Priority| {
        gives(rules, character, &rules.priority[&letter])
    };
    let current = *letter_of(&mut priorities);
    let swaps = matches!(character.creation, Creation::Priority { .. });
    let letters = LETTERS
        .map(|letter| {
            let mut text = match at(gives, letter) {
                Ok(text) => format!("{letter:?}: {text}"),
                Err(problem) => return Node::Disabled(format!("{letter:?}: {problem}")),
            };
            if letter != current
                && swaps
                && let Some((other, _, other_gives)) = column_with(priorities, letter)
            {
                text += &format!(" (swaps with {other}");
                if let Err(problem) = at(other_gives, current) {
                    text += &format!(", {current:?}: {problem}");
                }
                text += ")";
            }
            if !swaps {
                let mut changed = priorities;
                *letter_of(&mut changed) = letter;
                let cost = rules.priority[&letter].sum_to_ten_cost;
                let sum = changed.sum_to_ten(rules);
                let total = rules.creation.sum_to_ten_total;
                text += &format!(" (costs {cost}, total {sum} of {total})");
            }
            let action = rules_action(move |r, c| set_priority(r, c, letter_of, letter));
            Node::Item(text, action)
        })
        .to_vec();
    let given = match at(gives, current) {
        Ok(text) => div().child(text),
        Err(problem) => {
            let fitting: Vec<_> = LETTERS
                .into_iter()
                .filter(|&letter| at(gives, letter).is_ok())
                .map(|letter| format!("{letter:?}"))
                .collect();
            div()
                .text_color(cx.theme().danger)
                .child(format!("{problem}, pick {}", one_of(&fitting)))
        }
    };
    let id = format!("priority-{label}");
    let choice = div()
        .h_flex()
        .gap_3()
        .child(cell(52.0).child(tree_menu(id, format!("{current:?}"), letters, cx)))
        .child(given.flex_1().min_w_0());
    field(label, choice, cx)
}

/// "A, B or C"
fn one_of(names: &[String]) -> String {
    match names {
        [first @ .., last] if !first.is_empty() => format!("{} or {last}", first.join(", ")),
        _ => names.concat(),
    }
}

fn metatype_gives(rules: &Rules, character: &Character, row: &PriorityRow) -> Gives {
    let id = &character.metatype;
    let metatype = display_name(rules, "metatypes", id);
    match row.special_attribute_points.get(id) {
        Some(&points) => Ok(format!("{metatype}, {}", counted(points, "special point"))),
        None => Err(format!("Not available for {metatype}")),
    }
}

fn magic_gives(rules: &Rules, character: &Character, row: &PriorityRow) -> Gives {
    let Some(magic) = &character.magic else {
        return Ok("Nothing without a magic type".into());
    };
    let kind = rules.magic_types.iter().find(|t| t.id == magic.kind);
    let (Some(kind), Some(option)) = (kind, row.magic.get(&magic.kind)) else {
        let name = display_name(rules, "magic-types", &magic.kind);
        return Err(format!("Not available for {name}"));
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
    Ok(gives.join(", "))
}

pub(super) fn counted(count: u16, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

/// The derived values and test pools of the character, or of its dracoform.
pub(super) fn stats(rules: &Rules, character: &Character, cx: &App) -> Div {
    let d = character.derived(rules);
    // Every value that opens a breakdown is named by its label.
    let button = |of: Breakdown, label: &str| of.button(format!("stat-{label}"), cx);
    let explained = |label: &str, total: String, value: Value| {
        let of = Breakdown::value(rules, label.into(), total, &value);
        (label.to_owned(), button(of, label))
    };
    let value = |label: &str, value: Value| explained(label, value.total().to_string(), value);
    let test = |label: &str, t| {
        let of = Breakdown::pool(rules, label.into(), &character.test_pool(rules, t));
        (label.to_owned(), button(of, label))
    };
    let text = |label: &str, value: String| (label.to_owned(), value.into_any_element());
    let initiative = |i: &Initiative| format!("{} + {}D6", i.base, i.dice);
    let mut wounds = format!("-1 per {} boxes", d.wound_interval);
    if d.wound_boxes_ignored > 0 {
        wounds += &format!(", {} ignored", d.wound_boxes_ignored);
    }
    let mut combat = vec![
        explained(
            "Initiative",
            initiative(&d.initiative),
            character.initiative(rules),
        ),
        text("Astral initiative", initiative(&d.astral_initiative)),
        value(
            "Physical monitor",
            character.monitor(rules, Attribute::Body),
        ),
        value(
            "Stun monitor",
            character.monitor(rules, Attribute::Willpower),
        ),
        value("Overflow", character.overflow(rules)),
        text("Wound modifier", wounds),
        test("Damage Resistance", Test::DamageResistance),
        test("Toxin Resistance", Test::ToxinResistance),
        test("Surprise (3)", Test::Surprise),
    ];
    // An adept's tradition gives no spellcasting Drain.
    if character.follows_tradition(rules) && character.tradition(rules).is_some() {
        combat.push(test("Drain", Test::Drain));
    }
    if character
        .magic
        .as_ref()
        .is_some_and(|m| matches!(m.kind.as_str(), ADEPT | MYSTIC_ADEPT))
    {
        combat.push(test("Adept Drain", Test::AdeptDrain));
    }
    let mut armor = d.armor.to_string();
    if d.hardened_armor > 0 {
        armor += &format!(" ({} hardened)", d.hardened_armor);
    }
    let limits = vec![
        value("Physical limit", character.limit(rules, Limit::Physical)),
        value("Mental limit", character.limit(rules, Limit::Mental)),
        value("Social limit", character.limit(rules, Limit::Social)),
    ];
    let mut tests = vec![
        test("Composure", Test::Composure),
        test("Judge Intentions", Test::JudgeIntentions),
        test("Memory", Test::Memory),
    ];
    if character.qualities.iter().any(|q| q.id == "unsteady-hands") {
        tests.push(test("Unsteady Hands (4)", Test::UnsteadyHands));
    }
    if let Some(t) = character.mentor_test(rules) {
        let mentor = t
            .threshold
            .map_or("Mentor".to_owned(), |n| format!("Mentor ({n})"));
        tests.push(test(&mentor, Test::Mentor));
    }
    tests.push(text("Lift / carry", format!("{} / {} kg", d.lift, d.carry)));
    tests.push(text("Walk / run", format!("{} / {} m", d.walk, d.run)));
    tests.push(text("Essence", character.essence(rules).to_string()));
    // What most characters have none of is listed only when there is some.
    if d.armor > 0 {
        combat.push(explained("Armor", armor, character.armor(rules)));
    }
    let some = |(label, stat)| {
        let of = character.stat_value(rules, stat);
        (of.total() > 0).then(|| value(label, of))
    };
    let extras = [
        ("Hardened mystic armor", Stat::HardenedMysticArmor),
        ("Reach", Stat::Reach),
        ("Biofeedback filtering", Stat::BiofeedbackFiltering),
    ];
    combat.extend(extras.into_iter().filter_map(some));
    tests.extend(some(("Notoriety", Stat::Notoriety)));
    let situational = character.situational_dice(rules);
    if !situational.is_empty() {
        let label = "Situational dice";
        let of = Breakdown::situations(rules, label.into(), &situational);
        tests.push((label.into(), button(of, label)));
    }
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
                        .map(|(label, value)| line(label, value, false, cx)),
                )
        }))
}

pub(super) fn method_name(method: CreationMethod) -> &'static str {
    match method {
        CreationMethod::Priority => "Priority",
        CreationMethod::SumToTen => "Sum to Ten",
        CreationMethod::PointBuy => "Point-buy",
    }
}

/// Menu of the creation methods the books of `rules` have.
pub(super) fn method_menu(
    id: &'static str,
    rules: &RuleChoices,
    current: CreationMethod,
    cx: &mut Context<Persona>,
    action: impl Fn(CreationMethod) -> MenuAction,
) -> AnyElement {
    let methods = [
        CreationMethod::Priority,
        CreationMethod::SumToTen,
        CreationMethod::PointBuy,
    ]
    .into_iter()
    .filter(|&m| rules.allows_method(m))
    .map(|m| (method_name(m).to_string(), action(m)))
    .collect();
    menu(id, method_name(current).into(), methods, cx)
}

pub(super) fn creation_parts(
    creation: &mut Creation,
) -> (&mut Option<Level>, Option<&mut Priorities>) {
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
pub(super) fn set_method(rules: &Rules, c: &mut Character, method: CreationMethod) {
    let (Creation::Priority { level, priorities } | Creation::SumToTen { level, priorities }) =
        c.creation
    else {
        if method != CreationMethod::PointBuy {
            c.convert_from_point_buy(rules, method == CreationMethod::SumToTen);
        }
        return;
    };
    refit(rules, c, |c| {
        c.creation = match method {
            CreationMethod::Priority => Creation::Priority { level, priorities },
            CreationMethod::SumToTen => Creation::SumToTen { level, priorities },
            CreationMethod::PointBuy => {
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
    if method == CreationMethod::PointBuy {
        c.pay_gear_with_karma(rules);
    }
}

/// The column that has the letter.
fn column_with(mut priorities: Priorities, letter: Priority) -> Option<PriorityColumn> {
    PRIORITY_COLUMNS
        .into_iter()
        .find(|(_, letter_of, _)| *letter_of(&mut priorities) == letter)
}

/// The Priority method uses each letter once, so the column that had the letter takes
/// the old one. A new magic letter brings a new magic option, whose free skills are
/// chosen anew.
pub(super) fn set_priority(
    rules: &Rules,
    c: &mut Character,
    field: PriorityField,
    letter: Priority,
) {
    if matches!(c.creation, Creation::PointBuy { .. }) {
        return;
    }
    let swaps = matches!(c.creation, Creation::Priority { .. });
    refit(rules, c, |c| {
        let (_, Some(p)) = creation_parts(&mut c.creation) else {
            return;
        };
        let magic = p.magic;
        let old = *field(p);
        if swaps && let Some((_, other, _)) = column_with(*p, letter) {
            *other(p) = old;
        }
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
            PRIORITY_COLUMNS.map(|(_, _, gives)| {
                gives(&rules, c, &rules.priority[&letter]).unwrap_or_else(|problem| problem)
            })
        };
        let [metatype, attributes, magic, skills, resources] = gives(&c, Priority::A);
        assert_eq!(metatype, "Human, 9 special points");
        assert_eq!(attributes, "24 points");
        assert_eq!(magic, "Nothing without a magic type");
        assert_eq!(skills, "46 skill points, 10 group points");
        assert_eq!(resources, "450,000¥");
        assert_eq!(gives(&c, Priority::E)[4], "6,000¥");
        assert_eq!(
            (nuyen(0), nuyen(1_000_000)),
            ("0¥".into(), "1,000,000¥".into())
        );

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

    #[test]
    fn a_priority_letter_swaps_columns() {
        let (rules, mut c) = rules_and_human();
        let mut letters = Priorities {
            metatype: Priority::D,
            attributes: Priority::A,
            magic: Priority::E,
            skills: Priority::B,
            resources: Priority::C,
        };
        let creation = |priorities| Creation::Priority {
            level: None,
            priorities,
        };
        c.creation = creation(letters);
        set_priority(&rules, &mut c, |p| &mut p.metatype, Priority::B);
        (letters.metatype, letters.skills) = (Priority::B, Priority::D);
        assert_eq!(c.creation, creation(letters));
        // The same letter again changes nothing.
        set_priority(&rules, &mut c, |p| &mut p.metatype, Priority::B);
        assert_eq!(c.creation, creation(letters));

        // Sum to Ten may repeat letters.
        let creation = |priorities| Creation::SumToTen {
            level: None,
            priorities,
        };
        c.creation = creation(letters);
        set_priority(&rules, &mut c, |p| &mut p.magic, Priority::B);
        letters.magic = Priority::B;
        assert_eq!(c.creation, creation(letters));
    }
}
