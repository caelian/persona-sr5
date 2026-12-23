use super::*;

const AS_WRITTEN: &str = "As written";

/// What the character is built by: its profile, the allowed books and the rule options.
pub(super) fn rules_tab(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let own = &character.rules;
    let books = book_list(
        rules,
        |book| {
            let on = own.allows(book);
            let inherited = own.profile_books().iter().any(|b| b == book);
            let about = match (inherited, on) {
                (true, true) => " (from the profile)",
                (true, false) => " (in the profile, off here)",
                (false, _) => "",
            };
            (on, about)
        },
        cx,
        |this, _, cx, book, on| this.edit(cx, |c| c.rules.allow_book(book, on)),
    );
    let options = option_list(
        rules,
        &own.choices,
        own.profile.as_ref(),
        cx,
        |this, _, cx, option, choice| {
            this.edit(cx, |c| set_choice(&mut c.rules.choices, option, choice))
        },
    );
    div()
        .v_flex()
        .gap_6()
        .child(field("Profile", profile_menu(character, cx), cx))
        .child(columns(480.0, books, options))
}

/// The profile the character follows, and the way to the page that edits them.
fn profile_menu(character: &Character, cx: &mut Context<Persona>) -> Div {
    let profiles = cx.global::<Settings>().profiles.clone();
    let names: Vec<_> = profiles.iter().map(|p| p.name.clone()).collect();
    let current = character.rules.profile.as_ref().map(|p| p.name.as_str());
    let label = |name: &str| {
        if names.iter().any(|n| n == name) {
            name.to_string()
        } else {
            format!("{name} (saved copy, not among your profiles)")
        }
    };
    let ids = names.iter().map(String::as_str);
    let pick = none_select("profile", label, ids, current, cx, move |_, c, name| {
        c.rules.profile = name.and_then(|n| profiles.iter().find(|p| p.name == n).cloned());
    });
    let edit = add_button("edit-profiles", "Edit profiles...", cx, |this, _, cx| {
        this.edit_profiles(cx)
    });
    div().h_flex().gap_2().child(pick).child(edit)
}

pub(super) fn set_choice(
    choices: &mut BTreeMap<String, String>,
    option: &str,
    choice: Option<String>,
) {
    match choice {
        Some(choice) => choices.insert(option.to_owned(), choice),
        None => choices.remove(option),
    };
}

/// The name of an option's choice; none is the rules as written.
fn choice_name(rules: &Rules, option: &str, choice: Option<&str>) -> String {
    match choice {
        None | Some(RAW) => AS_WRITTEN.to_string(),
        Some(choice) => rules
            .text("en", "options", option)
            .and_then(|t| t.choices.get(choice))
            .map_or(choice.to_string(), Clone::clone),
    }
}

/// One select per rule option. Under a `profile` an option without a choice follows it.
pub(super) fn option_list(
    rules: &Rules,
    choices: &BTreeMap<String, String>,
    profile: Option<&Profile>,
    cx: &mut Context<Persona>,
    set: impl Fn(&mut Persona, &mut Window, &mut Context<Persona>, &str, Option<String>)
    + Clone
    + 'static,
) -> Div {
    let mut list = div().v_flex().gap_2().child(heading("Rule options", cx));
    for option in &rules.options {
        let id = &option.id;
        let name = |choice: Option<&str>| choice_name(rules, id, choice);
        let unset = match profile {
            Some(p) => format!("Profile: {}", name(p.choices.get(id).map(String::as_str))),
            None => name(None),
        };
        let as_written = profile.map(|_| RAW);
        let ids = as_written
            .into_iter()
            .chain(option.choices.iter().map(|c| c.id.as_str()));
        let items = std::iter::once((unset.clone(), None))
            .chain(ids.map(|c| (name(Some(c)), Some(c.to_owned()))))
            .map(|(label, choice)| {
                let (set, id) = (set.clone(), id.clone());
                let action: MenuAction =
                    Rc::new(move |this, window, cx| set(this, window, cx, &id, choice.clone()));
                (label, action)
            })
            .collect();
        let current = choices.get(id).map_or(unset, |c| name(Some(c)));
        list = list.child(field(
            display_name(rules, "options", id),
            menu(format!("option-{id}"), current, items, cx),
            cx,
        ));
    }
    list
}

/// One checkbox per original book, Core's fixed; translations follow their original.
/// `state` tells whether a book is allowed and what to say after its name.
pub(super) fn book_list(
    rules: &Rules,
    state: impl Fn(&str) -> (bool, &'static str),
    cx: &mut Context<Persona>,
    set: impl Fn(&mut Persona, &mut Window, &mut Context<Persona>, &str, bool) + Clone + 'static,
) -> Div {
    let mut section = div().v_flex().gap_2().child(heading("Allowed books", cx));
    for book in rules.books.iter().filter(|b| b.translation_of.is_none()) {
        let core = book.id == CORE_BOOK;
        let (on, about) = if core {
            (true, " (always on)")
        } else {
            state(&book.id)
        };
        let (set, id) = (set.clone(), book.id.clone());
        let check = toggle(format!("book-{id}"), on, cx, move |this, window, cx, on| {
            set(this, window, cx, &id, on)
        });
        let label = format!("{}{about}", book.name);
        section = section.child(check.label(label).disabled(core));
    }
    section
}

/// What playing by `new` instead of `old` changes, by name.
pub(super) fn rule_changes(rules: &Rules, old: &Character, new: &Character) -> Vec<String> {
    let books = rules.books.iter().filter_map(|book| {
        let on = new.rules.allows(&book.id);
        let state = if on { "allowed" } else { "not allowed" };
        (on != old.rules.allows(&book.id)).then(|| format!("{}: {state}", book.name))
    });
    let [old, new] = [old, new].map(|c| c.rule_choices(rules).unwrap_or_default());
    let options = rules.options.iter().filter_map(|option| {
        let [was, now] = [&old, &new]
            .map(|c| choice_name(rules, &option.id, c.get(&option.id).map(String::as_str)));
        (was != now).then(|| {
            let name = display_name(rules, "options", &option.id);
            format!("{name}: {now}")
        })
    });
    books.chain(options).collect()
}
