use super::*;

/// An entry of a `picker`.
#[derive(Clone)]
pub(super) struct Offer {
    /// Unique in its list.
    pub(super) label: String,
    /// Shown behind the name, such as the price.
    pub(super) note: String,
    /// A mark beside the name and its tooltip.
    pub(super) tag: Option<(&'static str, &'static str)>,
    /// What the list can be narrowed to, such as a spell's category.
    pub(super) group: Option<String>,
    /// Whether the points left pay for it; `None` when it costs none.
    pub(super) affordable: Option<bool>,
    /// An item's availability and the character's limit for it.
    pub(super) avail: Option<(u32, u32)>,
    pub(super) pick: Pick,
}

impl Offer {
    /// One with nothing but its name.
    pub(super) fn new(label: String, pick: Pick) -> Self {
        Offer {
            label,
            note: String::new(),
            tag: None,
            group: None,
            affordable: None,
            avail: None,
            pick,
        }
    }
}

/// What picking an `Offer` does.
#[derive(Clone)]
pub(super) enum Pick {
    Add(MenuAction),
    /// Closes the picker, as the action opens a dialog.
    Ask(MenuAction),
    /// Lists these instead.
    Choose(Vec<Offer>),
}

/// Button that opens a searchable list of the offers, which stays open to add several.
/// `None` without offers.
pub(super) fn picker(
    id: &'static str,
    label: &'static str,
    mut offers: Vec<Offer>,
    cx: &mut Context<Persona>,
) -> Option<AnyElement> {
    if offers.is_empty() {
        return None;
    }
    offers.sort_by_cached_key(|o| o.label.to_lowercase());
    let persona = cx.entity();
    let button = Button::new(id)
        .label(label)
        .small()
        .compact()
        .dropdown_caret(true);
    let popover = Popover::new(format!("{id}-picker"))
        .anchor(Anchor::TopRight)
        .p_2()
        .trigger(button)
        .content(move |_, window, cx| {
            let popover = cx.entity().downgrade();
            // Lives as long as the popover is open, so each opening starts afresh.
            let list = window.use_keyed_state(format!("{id}-list"), cx, |window, cx| {
                let state = PickerList::new(persona.clone(), popover);
                let mut list = ListState::new(state, window, cx).searchable(true);
                list.focus(window, cx);
                list
            });
            list.update(cx, |list, _| {
                let state = list.delegate_mut();
                state.offers = offers.clone();
                state.refresh();
            });
            let filters = filters(&list, cx);
            div()
                .v_flex()
                .w(px(470.0))
                .h(px(400.0))
                .gap_1()
                .text_sm()
                .children(filters)
                .child(
                    List::new(&list)
                        .small()
                        .flex_1()
                        .min_h_0()
                        .search_placeholder("Search"),
                )
        });
    Some(popover.into_any_element())
}

/// The line above the search box: the way back from an offer's choices, or what
/// narrows the list.
fn filters(list: &Entity<ListState<PickerList>>, cx: &App) -> Option<Div> {
    let state = list.read(cx).delegate();
    if let Some(chosen) = state.chosen() {
        let back = Button::new("picker-back")
            .icon(IconName::ChevronLeft)
            .label("Back")
            .ghost()
            .small()
            .on_click({
                let list = list.clone();
                move |_, window, cx| list.update(cx, |list, cx| open(list, None, window, cx))
            });
        let title = div().font_semibold().child(chosen.label.clone());
        return Some(div().h_flex().flex_none().gap_2().child(back).child(title));
    }
    let mut groups: Vec<String> = Vec::new();
    for group in state.offers.iter().filter_map(|o| o.group.as_ref()) {
        if !groups.contains(group) {
            groups.push(group.clone());
        }
    }
    groups.sort();
    let priced = state.offers.iter().any(|o| o.affordable.is_some());
    let limit = state.offers.iter().find_map(|o| Some(o.avail?.1));
    if groups.is_empty() && !priced && limit.is_none() {
        return None;
    }
    let mut row = div()
        .h_flex()
        .flex_none()
        .flex_wrap()
        .gap_2()
        .min_h(px(28.0));
    if !groups.is_empty() {
        groups.insert(0, "All".into());
        let group = state.group.as_ref();
        let current = groups.iter().position(|g| Some(g) == group).unwrap_or(0);
        let list = list.clone();
        // A tab bar doesn't wrap.
        row = if groups.len() > 7 {
            row.child(group_buttons(groups, current, list))
        } else {
            row.child(
                TabBar::new("picker-groups")
                    .segmented()
                    .xsmall()
                    .selected_index(current)
                    .children(groups.iter().map(|g| TabItem::new().label(g.clone())))
                    .on_click(move |&i, window, cx| {
                        let group = (i > 0).then(|| groups[i].clone());
                        narrow(&list, window, cx, |state| state.group = group);
                    }),
            )
        };
    }
    if priced {
        let list = list.clone();
        row = row.child(
            Checkbox::new("picker-affordable")
                .label("Only affordable")
                .checked(state.only_affordable)
                .on_click(move |&on, window, cx| {
                    narrow(&list, window, cx, |state| state.only_affordable = on)
                }),
        );
    }
    if let Some(limit) = limit {
        row = row.child(avail_filter(list, state, limit, cx));
    }
    Some(row)
}

/// A small button per group, over as many lines as they need.
fn group_buttons(groups: Vec<String>, current: usize, list: Entity<ListState<PickerList>>) -> Div {
    let buttons = groups.into_iter().enumerate().map(|(i, group)| {
        let list = list.clone();
        Button::new(("picker-group", i))
            .label(group.clone())
            .xsmall()
            .ghost()
            .selected(i == current)
            .on_click(move |_, window, cx| {
                let group = (i > 0).then(|| group.clone());
                narrow(&list, window, cx, |state| state.group = group);
            })
    });
    div().h_flex().flex_wrap().gap_1().children(buttons)
}

/// Steps the highest availability listed, from the character's `limit`.
fn avail_filter(
    list: &Entity<ListState<PickerList>>,
    state: &PickerList,
    limit: u32,
    cx: &App,
) -> Div {
    let max = state.max_avail.unwrap_or(limit);
    let highest = state.offers.iter().filter_map(|o| Some(o.avail?.0)).max();
    let step = |label: &'static str, to: u32, enabled: bool| {
        let list = list.clone();
        Button::new(label)
            .label(label)
            .xsmall()
            .compact()
            .disabled(!enabled)
            .on_click(move |_, window, cx| {
                narrow(&list, window, cx, |state| state.max_avail = Some(to))
            })
    };
    div()
        .h_flex()
        .gap_1()
        .child(note("Availability up to".into(), cx))
        .child(step("-", max.saturating_sub(1), max > 0))
        .child(div().w(px(24.0)).text_center().child(max.to_string()))
        .child(step("+", max + 1, highest.is_some_and(|h| max < h)))
}

/// Changes a filter; the selected row may be another one after it.
fn narrow(
    list: &Entity<ListState<PickerList>>,
    window: &mut Window,
    cx: &mut App,
    change: impl FnOnce(&mut PickerList),
) {
    list.update(cx, |list, cx| {
        change(list.delegate_mut());
        list.set_selected_index(None, window, cx);
        // Typing goes on searching.
        list.focus(window, cx);
        cx.notify();
    });
}

/// Shows the choices of the offer `label`, or all offers again, with an empty search box.
fn open(
    list: &mut ListState<PickerList>,
    label: Option<String>,
    window: &mut Window,
    cx: &mut Context<ListState<PickerList>>,
) {
    list.delegate_mut().open = label;
    list.set_query("", window, cx);
    list.set_selected_index(None, window, cx);
    list.focus(window, cx);
}

struct PickerList {
    persona: Entity<Persona>,
    popover: WeakEntity<PopoverState>,
    offers: Vec<Offer>,
    /// The offers the search and the filters let through.
    shown: Vec<Offer>,
    /// The offer whose choices are listed.
    open: Option<String>,
    query: String,
    group: Option<String>,
    only_affordable: bool,
    /// Instead of the limit the offers name.
    max_avail: Option<u32>,
    selected: Option<IndexPath>,
}

impl PickerList {
    fn new(persona: Entity<Persona>, popover: WeakEntity<PopoverState>) -> Self {
        PickerList {
            persona,
            popover,
            offers: Vec::new(),
            shown: Vec::new(),
            open: None,
            query: String::new(),
            group: None,
            only_affordable: false,
            max_avail: None,
            selected: None,
        }
    }

    fn chosen(&self) -> Option<&Offer> {
        let label = self.open.as_ref()?;
        self.offers.iter().find(|o| o.label == *label)
    }

    fn refresh(&mut self) {
        let group = self.group.as_deref();
        let (offers, group) = match self.chosen().map(|o| &o.pick) {
            Some(Pick::Choose(choices)) => (choices, None),
            _ => (&self.offers, group),
        };
        self.shown = narrowed(
            offers,
            &self.query,
            group,
            self.only_affordable,
            self.max_avail,
        );
    }
}

/// The offers whose name contains `query`, those starting with it first, of the `group`
/// if one is given, and of no higher availability than `max_avail` or else their limit.
fn narrowed(
    offers: &[Offer],
    query: &str,
    group: Option<&str>,
    only_affordable: bool,
    max_avail: Option<u32>,
) -> Vec<Offer> {
    let query = query.to_lowercase();
    let mut shown: Vec<Offer> = offers
        .iter()
        .filter(|o| o.label.to_lowercase().contains(&query))
        .filter(|o| group.is_none() || o.group.as_deref() == group)
        .filter(|o| !only_affordable || o.affordable != Some(false))
        .filter(|o| {
            o.avail
                .is_none_or(|(avail, limit)| avail <= max_avail.unwrap_or(limit))
        })
        .cloned()
        .collect();
    // Enter takes the first.
    shown.sort_by_key(|o| !o.label.to_lowercase().starts_with(&query));
    shown
}

impl ListDelegate for PickerList {
    type Item = ListItem;

    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        self.query = query.into();
        self.refresh();
        Task::ready(())
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.shown.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        let offer = self.shown.get(ix.row)?;
        let mut name = div().child(offer.label.clone());
        if offer.affordable == Some(false) {
            name = name.text_color(cx.theme().muted_foreground);
        }
        let mut row = div().h_flex().gap_2().h(px(22.0)).text_sm().child(name);
        if let Some((tag, about)) = offer.tag {
            let mark = div()
                .px_1()
                .rounded(cx.theme().radius)
                .border_1()
                .border_color(cx.theme().border)
                .child(note(tag.into(), cx));
            row = row.child(with_tooltip(format!("offer-tag-{}", ix.row), about, mark));
        }
        row = row
            .child(div().flex_1())
            .child(note(offer.note.clone(), cx));
        if let Pick::Choose(_) = offer.pick {
            row = row.child(Icon::new(IconName::ChevronRight).small());
        }
        Some(ListItem::new(ix.row).rounded(cx.theme().radius).child(row))
    }

    fn item_accessibility_label(&self, ix: IndexPath, _: &App) -> Option<SharedString> {
        let offer = self.shown.get(ix.row)?;
        Some(format!("{} {}", offer.label, offer.note).into())
    }

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        muted("Nothing found", cx).p_2()
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.selected = ix;
    }

    fn confirm(&mut self, _: bool, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        let offer = self.selected.and_then(|ix| self.shown.get(ix.row));
        let Some(Offer { label, pick, .. }) = offer.cloned() else {
            return;
        };
        let run = |action: MenuAction, window: &mut Window, cx: &mut App| {
            self.persona.update(cx, |this, cx| action(this, window, cx))
        };
        match pick {
            Pick::Choose(_) => cx.defer_in(window, |list, window, cx| {
                open(list, Some(label), window, cx)
            }),
            Pick::Ask(action) => {
                // First, as closing gives the focus back.
                self.popover
                    .update(cx, |popover, cx| popover.dismiss(window, cx))
                    .ok();
                run(action, window, cx);
            }
            Pick::Add(action) => {
                run(action, window, cx);
                let chosen = self.open.is_some();
                cx.defer_in(window, move |list, window, cx| {
                    if chosen {
                        open(list, None, window, cx);
                    } else {
                        // The next row moved up; Enter must not add it unasked.
                        list.set_selected_index(None, window, cx);
                    }
                });
            }
        }
    }
}

#[test]
fn offers_narrow_by_name_group_and_price() {
    let offer = |label: &str, group: &str, affordable| Offer {
        group: Some(group.into()),
        affordable,
        ..Offer::new(label.into(), Pick::Choose(Vec::new()))
    };
    let offers = [
        offer("Camouflage", "Illusion", None),
        offer("Fireball", "Combat", Some(true)),
        offer("Flamestrike", "Combat", Some(false)),
        offer("Fire Meat", "Health", None),
    ];
    let names = |query: &str, group, only_affordable| -> Vec<String> {
        let shown = narrowed(&offers, query, group, only_affordable, None);
        shown.into_iter().map(|o| o.label).collect()
    };
    assert_eq!(names("fla", None, false), ["Flamestrike", "Camouflage"]);
    assert_eq!(names("FIRE", None, false), ["Fireball", "Fire Meat"]);
    assert_eq!(
        names("", Some("Combat"), false),
        ["Fireball", "Flamestrike"]
    );
    assert_eq!(
        names("", None, true),
        ["Camouflage", "Fireball", "Fire Meat"]
    );
}

#[test]
fn offers_narrow_by_availability() {
    let offers = [("Deck", 15), ("Link", 6), ("Paper", 0)].map(|(label, avail)| Offer {
        avail: Some((avail, 12)),
        ..Offer::new(label.into(), Pick::Choose(Vec::new()))
    });
    let shown = |max| narrowed(&offers, "", None, false, max).len();
    assert_eq!([None, Some(15), Some(5)].map(shown), [2, 3, 1]);
}
