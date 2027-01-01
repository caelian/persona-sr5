//! Choosing a `detail`: from what is listed, or as the player's own text.

use super::search_menu::SEARCH_FROM;
use super::*;

/// The `listed` details of the entry `of`, by category and id, that the character may choose:
/// name and id.
pub(super) fn detail_options(
    rules: &Rules,
    character: &Character,
    of: (Category, &str),
    listed: &[&str],
) -> Vec<(String, String)> {
    // The knowledge skills are suggestions, whatever book they are in.
    let open = |id: &str| match detail_list(rules, id) {
        None | Some(Category::KnowledgeSkills) => true,
        Some(list) => allowed(rules, character, list, id),
    };
    let listed = listed.iter().filter(|id| open(id));
    let mut options: Vec<_> = listed
        .map(|id| (detail_name(rules, of, &Picked::listed(*id)), id.to_string()))
        .collect();
    // The entry's own choices are in the order of the books.
    if options
        .iter()
        .all(|(_, id)| detail_list(rules, id).is_some())
    {
        options.sort_by_cached_key(|(name, _)| sort_key(name));
    }
    options
}

/// The listed details to choose from, and a prompt with this title for any other.
pub(super) fn detail_items(
    title: String,
    options: Vec<(String, String)>,
    set: impl Fn(&Rules, &mut Character, Picked) + Clone + 'static,
) -> Vec<(String, MenuAction)> {
    let ask = {
        let set = set.clone();
        ask_action(title, move |r, c, text| set(r, c, Picked::custom(text)))
    };
    let choose = |id: String| {
        let set = set.clone();
        rules_action(move |r, c| set(r, c, Picked::listed(&*id)))
    };
    with_custom(options, choose, ask)
}

pub(super) fn with_custom(
    options: Vec<(String, String)>,
    choose: impl Fn(String) -> MenuAction,
    custom: MenuAction,
) -> Vec<(String, MenuAction)> {
    let options = options.into_iter();
    let mut items: Vec<_> = options.map(|(name, id)| (name, choose(id))).collect();
    // At the end of a long list nobody would see it.
    let end = if items.len() < SEARCH_FROM {
        items.len()
    } else {
        0
    };
    items.insert(end, (tr!("Custom…").into(), custom));
    items
}

/// Button with a menu of the items; a single one it does by itself.
pub(super) fn detail_button(
    id: String,
    label: String,
    mut items: Vec<(String, MenuAction)>,
    cx: &mut Context<Persona>,
) -> AnyElement {
    if items.len() > 1 {
        return menu(id, label, items, cx);
    }
    let only = items.pop();
    Button::new(SharedString::from(id))
        .label(label)
        .small()
        .compact()
        .on_click(cx.listener(move |this, _, window, cx| {
            if let Some((_, action)) = &only {
                action(this, window, cx);
            }
        }))
        .into_any_element()
}

/// The detail of a draft: the listed one that is chosen, or else the `text` typed.
pub(super) fn typed_detail(chosen: &Option<Picked>, text: &str) -> Option<Picked> {
    let text = text.trim();
    let own = || (!text.is_empty()).then(|| Picked::custom(text));
    chosen.clone().or_else(own)
}

/// The lines that choose the detail of a draft: a menu of the listed ones, and unless one of
/// them is `chosen` the field for the player's own `text`.
pub(super) fn draft_detail(
    title: String,
    chosen: Option<&Picked>,
    options: Vec<(String, String)>,
    text: &Entity<InputState>,
    cx: &mut Context<Persona>,
    set: impl Fn(&mut Persona, Option<Picked>) + Clone + 'static,
) -> Vec<Div> {
    let own_text = chosen.is_none().then(|| text_line(title.clone(), text, cx));
    if options.is_empty() {
        return own_text.into_iter().collect();
    }
    let id = chosen.and_then(Picked::id);
    let label = options.iter().find(|(_, listed)| Some(&**listed) == id);
    let label = label.map_or(tr!("Custom…").into(), |(name, _)| name.clone());
    let choose = |id: String| -> MenuAction {
        let set = set.clone();
        Rc::new(move |this, _, cx| {
            set(this, Some(Picked::listed(&*id)));
            cx.notify();
        })
    };
    let (set, field) = (set.clone(), text.clone());
    let custom: MenuAction = Rc::new(move |this, window, cx| {
        set(this, None);
        field.update(cx, |field, cx| field.focus(window, cx));
        cx.notify();
    });
    let items = with_custom(options, choose, custom);
    let listed = menu("draft-detail", label, items, cx);
    let listed = line(title, listed, false, cx);
    std::iter::once(listed).chain(own_text).collect()
}
