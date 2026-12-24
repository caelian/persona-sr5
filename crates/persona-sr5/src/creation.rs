use super::*;

/// The width of the form, for the longest text beside a priority letter.
const CREATION: f32 = 560.0;

/// What the character is made from: metatype, magic type, creation method and priorities.
pub(super) fn creation(
    rules: &Rules,
    character: &Character,
    name: &Entity<InputState>,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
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
            narrow(metatype_chooser(rules, character, cx)),
            cx,
        ))
        .child(field(
            "Magic type",
            narrow(magic_type_chooser(rules, character, cx)),
            cx,
        ));
    if let Some(menu) = dracomorphosis_chooser(rules, character, cx) {
        basics = basics.child(field("Drake", narrow(menu), cx));
    }
    let hand = select(
        "main-hand",
        side_title(character.main_hand),
        sides(),
        cx,
        |_, c, side| c.main_hand = side,
    );
    basics = basics.child(field("Main hand", narrow(hand), cx));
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
    basics.w_full().max_w(px(CREATION))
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

/// What a priority letter gives the character, or why it is not available.
pub(super) type Gives = Result<String, String>;

/// A priority column's title, its letter, and what a letter gives the character.
pub(super) type PriorityColumn = (
    &'static str,
    PriorityField,
    fn(&Rules, &Character, &PriorityRow) -> Gives,
);

/// In the order of `PRIORITY_FIELDS`.
pub(super) const PRIORITY_COLUMNS: [PriorityColumn; 5] = [
    ("Metatype", PRIORITY_FIELDS[0], metatype_gives),
    ("Attributes", PRIORITY_FIELDS[1], |_, _, row| {
        Ok(counted(row.attribute_points, "point"))
    }),
    ("Magic", PRIORITY_FIELDS[2], magic_gives),
    ("Skills", PRIORITY_FIELDS[3], |_, _, row| {
        let groups = counted(row.skill_group_points, "group point");
        Ok(format!(
            "{}, {groups}",
            counted(row.skill_points, "skill point")
        ))
    }),
    ("Resources", PRIORITY_FIELDS[4], |_, character, row| {
        let level = character.creation.level().unwrap_or(Level::Standard);
        Ok(nuyen(row.resources[&level]))
    }),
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
                && let Some(other) = column_with(priorities, letter)
            {
                let (other, _, other_gives) = PRIORITY_COLUMNS[other];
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
        .child(cell(52.0).child(node_menu(id, format!("{current:?}"), letters, cx)))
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
    Ok(magic_option_text(kind, option))
}

/// "Magic 6, 2 skills at 5, 10 spells".
pub(super) fn magic_option_text(kind: &MagicType, option: &MagicOption) -> String {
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
}
