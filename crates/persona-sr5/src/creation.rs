use super::*;

/// The width of the form, for the longest text beside a priority letter.
const CREATION: f32 = 560.0;

/// What the character is made from: metatype, magic type, creation method and priorities, all
/// fixed in play. The career starts here, unless there are `errors`.
pub(super) fn creation(
    rules: &Rules,
    character: &Character,
    name: &Entity<InputState>,
    errors: bool,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let (level, priorities) = match &character.creation {
        Creation::PointBuy { level } => (*level, None),
        Creation::Priority { level, priorities } | Creation::SumToTen { level, priorities } => {
            (*level, Some(*priorities))
        }
    };
    let playing = character.career.is_some();
    let fixed = |text: String| text.into_any_element();
    let method = match character.creation.method() {
        method if playing => fixed(method_name(method).into()),
        method => method_menu("method", &character.rules, method, cx, |m| {
            rules_action(move |r, c| set_method(r, c, m))
        }),
    };
    let magic = character.magic.as_ref();
    let magic = magic.map(|m| display_name(rules, "magic-types", &m.kind));
    let [metatype, magic] = if playing {
        [
            display_name(rules, "metatypes", &character.metatype),
            magic.unwrap_or(tr!("None").into()),
        ]
        .map(fixed)
    } else {
        [
            metatype_chooser(rules, character, cx),
            magic_type_chooser(rules, character, cx),
        ]
    };
    let narrow = |menu: AnyElement| cell(220.0).child(menu);
    let mut basics = div()
        .v_flex()
        .gap_2()
        .child(heading(tr!("Character"), cx))
        .child(field(tr!("Name"), Input::new(name), cx))
        .child(field(tr!("Metatype"), narrow(metatype), cx))
        .child(field(tr!("Magic type"), narrow(magic), cx));
    if let Some(menu) = dracomorphosis_chooser(rules, character, cx) {
        basics = basics.child(field(tr!("Drake"), narrow(menu), cx));
    }
    let hand = select(
        "main-hand",
        side_title(character.first_main_hand(rules)),
        sides(character, rules, LimbPlace::Arm),
        cx,
        set_main_hand,
    );
    basics = basics.child(field(tr!("Main hand"), narrow(hand), cx));
    basics = basics.child(field(tr!("Creation method"), narrow(method), cx));
    // Point-buy has neither play levels nor priorities.
    if let Some(priorities) = priorities {
        let current = level_name(level.unwrap_or(Level::Standard)).to_owned();
        let level = if playing {
            fixed(current)
        } else {
            let levels = [Level::Street, Level::Standard, Level::Prime]
                .map(|l| (level_name(l).to_owned(), l))
                .to_vec();
            select("level", current, levels, cx, |_, c, l| {
                *creation_parts(&mut c.creation).0 = (l != Level::Standard).then_some(l)
            })
        };
        basics = basics
            .child(field(tr!("Play level"), narrow(level), cx))
            .child(priorities_head(rules, character, priorities, cx))
            .children(
                PRIORITY_COLUMNS
                    .map(|column| priority_row(rules, character, priorities, column, cx)),
            );
    }
    let career = career_section(character, errors, cx);
    basics.child(career).w_full().max_w(px(CREATION))
}

/// What a priority letter gives the character, or why it is not available.
pub(super) type Gives = Result<String, String>;

/// A priority column's title in English, its letter, and what a letter gives the character.
pub(super) type PriorityColumn = (
    &'static str,
    PriorityField,
    fn(&Rules, &Character, &PriorityRow) -> Gives,
);

/// In the order of `PRIORITY_FIELDS`.
pub(super) const PRIORITY_COLUMNS: [PriorityColumn; 5] = [
    ("Metatype", PRIORITY_FIELDS[0], metatype_gives),
    ("Attributes", PRIORITY_FIELDS[1], |_, _, row| {
        Ok(counted(row.attribute_points, tr!("point"), tr!("points")))
    }),
    ("Magic", PRIORITY_FIELDS[2], magic_gives),
    ("Skills", PRIORITY_FIELDS[3], |_, _, row| {
        let groups = counted(
            row.skill_group_points,
            tr!("group point"),
            tr!("group points"),
        );
        Ok(format!(
            "{}, {groups}",
            counted(row.skill_points, tr!("skill point"), tr!("skill points"))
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
        .child(heading(tr!("Priorities"), cx));
    if !matches!(character.creation, Creation::SumToTen { .. }) {
        return head;
    }
    let (spent, total) = (
        priorities.sum_to_ten(rules),
        rules.creation.sum_to_ten_total,
    );
    let mut sum = note(tr!("{spent} of {total} points spent", spent, total), cx);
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
            let mut entry = match at(gives, letter) {
                Ok(text) => format!("{letter:?}: {text}"),
                Err(problem) => return Node::Disabled(format!("{letter:?}: {problem}")),
            };
            if letter != current
                && swaps
                && let Some(other) = column_with(priorities, letter)
            {
                let (other, _, other_gives) = PRIORITY_COLUMNS[other];
                entry += &tr!(" (swaps with {other}", other = text(other));
                if let Err(problem) = at(other_gives, current) {
                    entry += &format!(", {current:?}: {problem}");
                }
                entry += ")";
            }
            if !swaps {
                let mut changed = priorities;
                *letter_of(&mut changed) = letter;
                let cost = rules.priority[&letter].sum_to_ten_cost;
                let sum = changed.sum_to_ten(rules);
                let total = rules.creation.sum_to_ten_total;
                entry += &tr!(" (costs {cost}, total {sum} of {total})", cost, sum, total);
            }
            let action = rules_action(move |r, c| set_priority(r, c, letter_of, letter));
            Node::Item(entry, action)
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
            div().text_color(cx.theme().danger).child(tr!(
                "{problem}, pick {letters}",
                problem,
                letters = one_of(&fitting)
            ))
        }
    };
    let letter = format!("{current:?}");
    let letter = match character.career {
        Some(_) => letter.into_any_element(),
        None => node_menu(format!("priority-{label}"), letter, letters, cx),
    };
    let choice = div()
        .h_flex()
        .gap_3()
        .child(cell(52.0).child(letter))
        .child(given.flex_1().min_w_0());
    field(text(label), choice, cx)
}

/// "A, B or C"
fn one_of(names: &[String]) -> String {
    match names {
        [first @ .., last] if !first.is_empty() => {
            format!("{}{}{last}", first.join(", "), tr!(" or "))
        }
        _ => names.concat(),
    }
}

fn metatype_gives(rules: &Rules, character: &Character, row: &PriorityRow) -> Gives {
    let id = &character.metatype;
    let metatype = display_name(rules, "metatypes", id);
    match metatype_points(rules, row, id) {
        Some(points) => Ok(format!("{metatype}, {points}")),
        None => Err(tr!("Not available for {name}", name = metatype)),
    }
}

fn magic_gives(rules: &Rules, character: &Character, row: &PriorityRow) -> Gives {
    let Some(magic) = &character.magic else {
        return Ok(tr!("Nothing without a magic type").into());
    };
    let kind = rules.magic_types.iter().find(|t| t.id == magic.kind);
    let (Some(kind), Some(option)) = (kind, row.magic.get(&magic.kind)) else {
        let name = display_name(rules, "magic-types", &magic.kind);
        return Err(tr!("Not available for {name}", name));
    };
    Ok(magic_option_text(kind, option))
}

/// "Magic 6, 2 skills at 5, 10 spells".
pub(super) fn magic_option_text(kind: &MagicType, option: &MagicOption) -> String {
    let mut gives = vec![format!(
        "{} {}",
        attribute_name(kind.attribute),
        option.rating
    )];
    for (choice, one, many) in [
        (&option.free_skills, tr!("skill"), tr!("skills")),
        (
            &option.free_skill_groups,
            tr!("skill group"),
            tr!("skill groups"),
        ),
    ] {
        if let Some(choice) = choice {
            let count = counted(choice.count.into(), one, many);
            gives.push(tr!("{count} at {rating}", count, rating = choice.rating));
        }
    }
    for (count, one, many) in [
        (option.spells, tr!("spell"), tr!("spells")),
        (
            option.complex_forms,
            tr!("complex form"),
            tr!("complex forms"),
        ),
    ] {
        if count > 0 {
            gives.push(counted(count, one, many));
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

        c.metatype = "metatype/dwarf".into();
        assert_eq!(gives(&c, Priority::C)[0], "Dwarf, 1 special point");
        assert_eq!(gives(&c, Priority::E)[0], "Not available for Dwarf");

        for (kind, letter, expected) in [
            (
                "magic-type/magician",
                Priority::A,
                "Magic 6, 2 skills at 5, 10 spells",
            ),
            (
                "magic-type/aspected-magician",
                Priority::B,
                "Magic 5, 1 skill group at 4",
            ),
            (
                "magic-type/technomancer",
                Priority::C,
                "Resonance 3, 3 skills at 2, 3 complex forms",
            ),
            (
                "magic-type/magician",
                Priority::E,
                "Not available for Magician",
            ),
        ] {
            c.magic = Some(Magic {
                kind: kind.into(),
                ..Magic::default()
            });
            assert_eq!(gives(&c, letter)[2], expected);
        }
    }
}
