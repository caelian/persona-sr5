use super::*;

/// A titled part of an entry's details: what it affects and how much, empty where the
/// label says it all.
#[derive(Debug, PartialEq)]
pub(super) struct Section {
    pub(super) title: &'static str,
    pub(super) lines: Vec<(String, String)>,
}

pub(super) fn section(title: &'static str, lines: Vec<(String, String)>) -> Section {
    Section { title, lines }
}

/// What a details pane shows about an entry.
pub(super) struct Entry<'a> {
    pub(super) category: &'static str,
    pub(super) id: &'a str,
    pub(super) sections: Vec<Section>,
    pub(super) unmodelled: bool,
}

/// An offer whose details `entry` gathers once it is selected; `free` as for a `played_action`.
pub(super) fn offer(
    free: Free,
    rules: &Rules,
    category: &'static str,
    id: &str,
    set: impl Fn(&Rules, &mut Character, &str) + 'static,
    entry: impl for<'a> Fn(&'a Rules, &Character, &str) -> Option<Entry<'a>> + 'static,
) -> Offer {
    let (chosen, shown) = (id.to_owned(), id.to_owned());
    let action = played_action(free, move |r, c| set(r, c, &chosen));
    Offer::new(
        display_name(rules, category, id),
        Pick::Show {
            select: Rc::new(|_, _, _| ()),
            details: Rc::new(move |this, _, cx| {
                let (rules, character) = (this.rules.as_ref().ok()?, this.character.as_ref()?);
                let entry = entry(rules, character, &shown)?;
                Some(Details {
                    body: entry_body(rules, entry, cx).into_any_element(),
                    button: tr!("Choose"),
                    action: Ok(action.clone()),
                })
            }),
        },
    )
}

fn entry_body(rules: &Rules, entry: Entry, cx: &App) -> Div {
    let name = display_name(rules, entry.category, entry.id);
    let sections = entry.sections.into_iter().filter(|s| !s.lines.is_empty());
    let sections = sections.map(|section| {
        let lines = section.lines.into_iter();
        div()
            .v_flex()
            .pt_2()
            .child(div().font_semibold().child(section.title))
            .children(lines.map(|(label, value)| long_line(label, value, cx)))
    });
    let more = notes_or_flag(rules, entry.category, entry.id, entry.unmodelled, cx);
    let source = source_text(rules, entry.category, entry.id);
    div()
        .v_flex()
        .child(heading(name, cx).text_base())
        .children(sections)
        .children(more)
        .children(source.map(|(label, s)| line(label.into(), s, false, cx).pt_2()))
}

/// The rules no value shows, or where nobody wrote them down yet, that there are some.
pub(super) fn notes_or_flag(
    rules: &Rules,
    category: &str,
    id: &str,
    unmodelled: bool,
    cx: &App,
) -> Option<Div> {
    let notes = notes(rules, category, id);
    if notes.is_empty() {
        return unmodelled.then(|| muted(tr!("Does more, not calculated by the app"), cx).pt_2());
    }
    Some(notes_block(tr!("Also"), notes, cx).pt_2())
}

pub(super) fn notes_block(title: impl Into<SharedString>, notes: &[String], cx: &App) -> Div {
    let lines = notes.iter();
    let lines = lines.map(|note| long_line(note.clone(), String::new(), cx));
    div()
        .v_flex()
        .child(div().font_semibold().child(title.into()))
        .children(lines)
}

/// The section's lines as "label: value".
#[cfg(test)]
pub(super) fn lines(entry: &Entry, title: &str) -> Vec<String> {
    let sections = entry.sections.iter().filter(|s| s.title == title);
    let lines = sections.flat_map(|s| &s.lines);
    lines.map(|(label, by)| format!("{label}: {by}")).collect()
}
