use super::*;

const AS_WRITTEN: &str = "As written";

/// What the character is built by: the allowed books and the rule options.
pub(super) fn rules_tab(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let books = allowed_books(rules, character, cx);
    let options = rule_options(rules, character, cx);
    columns(480.0, books, options)
}

/// One select per rule option; "As written" removes the character's choice.
fn rule_options(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let mut list = div().v_flex().gap_2().child(heading("Rule options", cx));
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
        list = list.child(field(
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
            cx,
        ));
    }
    list
}

/// One checkbox per original book, Core's fixed; translations follow their original.
fn allowed_books(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let mut section = div().v_flex().gap_2().child(heading("Allowed books", cx));
    for book in rules.books.iter().filter(|b| b.translation_of.is_none()) {
        let id = book.id.clone();
        let core = id == CORE_BOOK;
        let on = core || character.rules.books.contains(&id);
        let toggle = checkbox(format!("book-{id}"), on, cx, move |_, c, on| {
            c.rules.books.retain(|b| *b != id);
            if on {
                c.rules.books.push(id.clone());
            }
        });
        let label = if core {
            format!("{} (always on)", book.name)
        } else {
            book.name.clone()
        };
        section = section.child(toggle.label(label).disabled(core));
    }
    section
}
