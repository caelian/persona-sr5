use super::*;

/// One of the five priority columns.
pub(super) type PriorityField = fn(&mut Priorities) -> &mut Priority;

pub(super) fn overview(
    rules: &Rules,
    character: &Character,
    name: &Entity<InputState>,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let check = character.check(rules);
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
                |_, c, id| c.metatype = id,
            ),
            1,
        )
        .item("Magic type", magic_type_menu(rules, character, cx), 1);
    if let Some(menu) = dracomorphosis_menu(rules, character, cx) {
        basics = basics.item("Drake", menu, 1);
    }
    basics = basics.item(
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
            |_, c, l| *creation_parts(&mut c.creation).0 = (l != Level::Standard).then_some(l),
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
    if !rules.options.is_empty() {
        page = page.child(
            div()
                .v_flex()
                .gap_1()
                .child(div().font_semibold().child("Rules"))
                .child(rule_options(rules, character, cx)),
        );
    }
    page = page.children(allowed_books(rules, character, cx));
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
    page.child(
        DescriptionList::new()
            .columns(2)
            .item("Metatype Karma", karma.metatype.to_string(), 1)
            .item("Magic type", karma.magic_type.to_string(), 1)
            .item("Spells", karma.spells.to_string(), 1)
            .item("Power Points", karma.power_points.to_string(), 1)
            .item("Complex forms", karma.complex_forms.to_string(), 1)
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
            .item(
                "Karma from swapped spells",
                format!("-{}", karma.swapped_spells),
                1,
            )
            .item("Karma spent", format!("{spent} / {available}"), 2),
    )
    .child(stats(rules, character))
}

/// The derived values and test pools of the character, or of its dracoform.
pub(super) fn stats(rules: &Rules, character: &Character) -> DescriptionList {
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
    if let Some(t) = character.mentor_test(rules) {
        let label = t
            .threshold
            .map_or("Mentor".to_owned(), |n| format!("Mentor ({n})"));
        stats = stats.item(label, test(Test::Mentor), 1);
    }
    // An adept's tradition gives no spellcasting Drain.
    if character.follows_tradition(rules) && character.tradition(rules).is_some() {
        stats = stats.item("Drain", test(Test::Drain), 1);
    }
    if character
        .magic
        .as_ref()
        .is_some_and(|m| matches!(m.kind.as_str(), ADEPT | MYSTIC_ADEPT))
    {
        stats = stats.item("Adept Drain", test(Test::AdeptDrain), 1);
    }
    let mut armor = d.armor.to_string();
    if d.hardened_armor > 0 {
        armor += &format!(" ({} hardened)", d.hardened_armor);
    }
    if d.hardened_mystic_armor > 0 {
        armor += &format!("; {} hardened mystic", d.hardened_mystic_armor);
    }
    stats
        .item("Lift / carry", format!("{} / {} kg", d.lift, d.carry), 1)
        .item("Walk / run", format!("{} / {} m", d.walk, d.run), 1)
        .item("Armor", armor, 1)
        .item("Reach", d.reach.to_string(), 1)
        .item(
            "Biofeedback filtering",
            d.biofeedback_filtering.to_string(),
            1,
        )
        .item("Wound modifier", wounds, 1)
        .item("Notoriety", d.notoriety.to_string(), 1)
        .item("Situational dice", situational, 3)
}

/// One select per rule option; "As written" removes the character's choice.
fn rule_options(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> DescriptionList {
    let mut list = DescriptionList::new().columns(1);
    for option in &rules.options {
        let text = rules.text("en", "options", &option.id);
        let choice_name = |choice: &str| {
            text.and_then(|t| t.choices.get(choice))
                .map_or(choice.to_string(), Clone::clone)
        };
        let mut choices = vec![(AS_WRITTEN.to_string(), None)];
        choices.extend(
            option
                .choices
                .iter()
                .map(|c| (choice_name(&c.id), Some(c.id.clone()))),
        );
        let current = character
            .rules
            .choices
            .get(&option.id)
            .map_or(AS_WRITTEN.to_string(), |c| choice_name(c));
        let id = option.id.clone();
        list = list.item(
            display_name(rules, "options", &id),
            select(
                format!("option-{id}"),
                current,
                choices,
                cx,
                move |_, c, choice| {
                    match choice {
                        Some(choice) => c.rules.choices.insert(id.clone(), choice),
                        None => c.rules.choices.remove(&id),
                    };
                },
            ),
            1,
        );
    }
    list
}

/// One checkbox per original book besides Core; translations follow their original.
fn allowed_books(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Option<Div> {
    let books: Vec<_> = rules
        .books
        .iter()
        .filter(|b| b.translation_of.is_none() && b.id != CORE_BOOK)
        .collect();
    if books.is_empty() {
        return None;
    }
    let mut section = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child("Allowed books"));
    for book in books {
        let id = book.id.clone();
        let on = character.rules.books.contains(&id);
        let toggle = checkbox(format!("book-{id}"), on, cx, move |c, on| {
            c.rules.books.retain(|b| *b != id);
            if on {
                c.rules.books.push(id.clone());
            }
        });
        section = section.child(toggle.label(book.name.clone()));
    }
    Some(section)
}

const AS_WRITTEN: &str = "As written";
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
