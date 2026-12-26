use super::*;
use std::collections::BTreeSet;

/// Widths of the group column and of the list with and without it: with the
/// details, they fit the narrowest window.
const GROUPS: f32 = 160.0;
const NARROW_LIST: f32 = 425.0;
const LIST: f32 = 470.0;
/// Widths of the first stage and of the ones after it together, as wide as the group
/// column and its list.
const FIRST_STAGE: f32 = 285.0;
const STAGES: f32 = 300.0;
/// Heights that line the later stages up with the search box and the rows of the list.
const STAGE_TITLE: f32 = 25.0;
const STAGE_ROW: f32 = 30.0;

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
    /// The offer it refines, listed in a stage of its own once that one is selected.
    pub(super) under: Option<Under>,
    /// Whether the points left pay for it; `None` when it costs none.
    pub(super) affordable: Option<bool>,
    /// An item's availability and the character's limit for it.
    pub(super) avail: Option<(u32, u32)>,
    /// Why it is listed but can't be taken.
    pub(super) problem: Option<String>,
    /// Labelled lines shown once it is selected.
    pub(super) about: Vec<(&'static str, String)>,
    pub(super) pick: Pick,
}

#[derive(Clone)]
pub(super) struct Under {
    /// The label of the other offer.
    pub(super) parent: String,
    /// What is chosen in this stage.
    pub(super) stage: &'static str,
}

impl Offer {
    /// One with nothing but its name.
    pub(super) fn new(label: String, pick: Pick) -> Self {
        Offer {
            label,
            note: String::new(),
            tag: None,
            group: None,
            under: None,
            affordable: None,
            avail: None,
            problem: None,
            about: Vec::new(),
            pick,
        }
    }
}

/// What adds an `Offer`, once it is selected and set up in the pane beside the list.
#[derive(Clone)]
pub(super) enum Pick {
    Add(MenuAction),
    /// After choosing one of the labelled versions, which the title names.
    Choose(&'static str, Vec<(String, MenuAction)>),
    /// After typing a text, which the title names.
    Name(String, SetText),
    /// Has a pane of its own.
    Show {
        /// Starts what `details` shows and changes.
        select: MenuAction,
        details: ShowDetails,
    },
}

pub(super) type SetText = Rc<dyn Fn(&mut Persona, &mut Context<Persona>, String)>;

/// What a picker shows beside its list about the selected offer.
pub(super) struct Details {
    pub(super) body: AnyElement,
    pub(super) button: &'static str,
    /// What the button does, or why it can't yet.
    pub(super) action: Result<MenuAction, String>,
}

/// Builds them with the pane's text input, which each selection empties.
pub(super) type ShowDetails =
    Rc<dyn Fn(&Persona, &Entity<InputState>, &mut Context<Persona>) -> Option<Details>>;

/// Button that opens a searchable list of the offers, which stays open to add several.
/// The selected offer is set up and added in a pane beside it. `None` without offers.
pub(super) fn picker(
    id: impl Into<SharedString>,
    label: &'static str,
    mut offers: Vec<Offer>,
    cx: &mut Context<Persona>,
) -> Option<AnyElement> {
    if offers.is_empty() {
        return None;
    }
    offers.sort_by_cached_key(|o| sort_key(&o.label));
    let popover = popover(id.into(), label.into(), offers, None, cx);
    Some(popover.anchor(Anchor::TopRight).into_any_element())
}

/// A picker that sets one choice, labelled with the `chosen` one, and closes once it is
/// made. "None" comes first and does `clear`, if there may be no choice.
pub(super) fn chooser(
    id: impl Into<SharedString>,
    chosen: Option<String>,
    mut offers: Vec<Offer>,
    clear: Option<MenuAction>,
    cx: &mut Context<Persona>,
) -> AnyElement {
    offers.sort_by_cached_key(|o| sort_key(&o.label));
    if let Some(clear) = clear {
        offers.insert(0, Offer::new(tr!("None").into(), Pick::Add(clear)));
    }
    let chosen = chosen.unwrap_or(tr!("None").into());
    for offer in offers.iter_mut().filter(|o| o.label == chosen) {
        offer.tag = Some((tr!("Chosen"), tr!("The current choice")));
    }
    // As wide as the dropdowns beside it.
    let label = path(&offers, &chosen).join(" › ");
    popover(id.into(), label, offers, Some(chosen), cx)
        .trigger_style(StyleRefinement::default().w_full())
        .into_any_element()
}

/// The button and what it opens. With a `chosen` label, it sets that one choice.
fn popover(
    id: SharedString,
    label: String,
    offers: Vec<Offer>,
    chosen: Option<String>,
    cx: &mut Context<Persona>,
) -> Popover {
    let persona = cx.entity();
    let button = Button::new(id.clone())
        .label(label)
        .small()
        .compact()
        .when(chosen.is_some(), |button| button.w_full())
        .dropdown_caret(true);
    Popover::new(format!("{id}-picker"))
        .p_2()
        .trigger(button)
        .content(move |_, window, cx| {
            // Lives as long as the popover is open, so each opening starts afresh.
            let list = window.use_keyed_state(format!("{id}-list"), cx, |window, cx| {
                let state = PickerList::new(persona.clone(), window, cx);
                let mut list = ListState::new(state, window, cx).searchable(true);
                list.focus(window, cx);
                if let Some(chosen) = &chosen {
                    let state = list.delegate_mut();
                    state.offers = offers.clone();
                    state.refresh();
                    show(&mut list, chosen, window, cx);
                    list.scroll_to_selected_item(window, cx);
                }
                list
            });
            list.update(cx, |list, _| {
                let state = list.delegate_mut();
                state.offers = offers.clone();
                state.refresh();
            });
            let groups = groups(&list.read(cx).delegate().offers);
            let column = (!groups.is_empty()).then(|| group_column(groups, &list, cx));
            let staged = offers.iter().any(|o| o.under.is_some());
            let stages = staged.then(|| stage_columns(&list, cx));
            let filters = filters(&list, cx);
            let closes = chosen.is_some().then(|| cx.entity());
            let pane = pane(&list, &persona, chosen.as_deref(), closes, cx);
            let offers = div()
                .v_flex()
                .w(px(match (&stages, &column) {
                    (Some(_), _) => FIRST_STAGE,
                    (_, Some(_)) => NARROW_LIST,
                    _ => LIST,
                }))
                .h_full()
                .gap_1()
                .children(filters)
                .child(
                    List::new(&list)
                        .small()
                        .flex_1()
                        .min_h_0()
                        .search_placeholder(tr!("Search")),
                )
                .children(above_text(list.read(cx).delegate()).map(|text| note(text, cx).px_2()));
            div()
                .h_flex()
                .items_stretch()
                .h(px(400.0))
                .gap_3()
                .text_sm()
                .children(column)
                .child(offers)
                .children(stages)
                .child(pane)
        })
}

/// The details of the selected offer above the button that adds it, or that chooses it
/// instead of the `chosen` one and `closes` the picker.
fn pane(
    list: &Entity<ListState<PickerList>>,
    persona: &Entity<Persona>,
    chosen: Option<&str>,
    closes: Option<Entity<PopoverState>>,
    cx: &mut App,
) -> Div {
    let pane = div()
        .v_flex()
        .w(px(300.0))
        .h_full()
        .pl_3()
        .border_l_1()
        .border_color(cx.theme().border);
    let state = list.read(cx).delegate();
    let (offer, text) = (state.shown_offer().cloned(), state.text.clone());
    let version = state.version.clone();
    let problem = offer.as_ref().and_then(|o| o.problem.clone());
    let already = chosen.is_some() && state.selected.as_deref() == chosen;
    let details = offer.and_then(|offer| {
        persona.update(cx, |this, cx| match &offer.pick {
            Pick::Show { details, .. } => details(this, &text, cx),
            _ => Some(plain_details(list, &offer, version, &text, cx)),
        })
    });
    let Some(mut details) = details else {
        let hint = muted(tr!("Select an entry to see its details"), cx);
        return pane.items_center().justify_center().child(hint);
    };
    if chosen.is_some() {
        details.button = tr!("Choose");
    }
    if let Some(problem) = problem {
        details.action = Err(problem);
    }
    if already {
        details.action = Err(tr!("The current choice").into());
    }
    let missing = details.action.as_ref().err().cloned().unwrap_or_default();
    let (list, persona) = (list.clone(), persona.clone());
    let button = Button::new("picker-take")
        .label(details.button)
        .primary()
        .small()
        .disabled(details.action.is_err())
        .on_click(move |_, window, cx| {
            let Ok(action) = &details.action else {
                return;
            };
            // First, as it gives the focus back that a dialog of the action takes.
            if let Some(popover) = &closes {
                popover.update(cx, |popover, cx| popover.dismiss(window, cx));
            }
            persona.update(cx, |this, cx| action(this, window, cx));
            if closes.is_some() {
                return;
            }
            // The next row may have moved up.
            narrow(&list, window, cx, |_| {});
        });
    let body = div()
        .id("picker-details")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(details.body);
    let foot = div()
        .h_flex()
        .flex_none()
        .justify_between()
        .gap_2()
        .pt_2()
        .child(muted(missing, cx).min_w_0().text_xs())
        .child(button);
    pane.child(body).child(foot)
}

/// The details of an offer without a pane of its own.
fn plain_details(
    list: &Entity<ListState<PickerList>>,
    offer: &Offer,
    version: Option<String>,
    text: &Entity<InputState>,
    cx: &mut Context<Persona>,
) -> Details {
    let title = div().font_semibold().child(offer.label.clone());
    let about = offer.about.iter();
    let about = about.map(|(label, value)| line(label.to_string(), value.clone(), false, cx));
    let mut body = div().v_flex().child(title).children(about);
    let action = match &offer.pick {
        Pick::Add(action) => Ok(action.clone()),
        Pick::Choose(title, versions) => {
            let items = versions.iter().map(|(label, _)| {
                let (list, version) = (list.clone(), label.clone());
                let set: MenuAction = Rc::new(move |_, _, cx| {
                    list.update(cx, |list, cx| {
                        list.delegate_mut().version = Some(version.clone());
                        cx.notify();
                    })
                });
                (label.clone(), set)
            });
            let label = version.clone().unwrap_or(tr!("Choose…").into());
            let choice = menu("picker-version", label, items.collect(), cx);
            body = body.child(line(title.to_string(), choice, false, cx));
            let chosen = versions.iter().find(|(l, _)| Some(l) == version.as_ref());
            chosen
                .map(|(_, action)| action.clone())
                .ok_or_else(|| not_chosen(title))
        }
        Pick::Name(title, set) => {
            body = body.child(text_line(title.to_string(), text, cx));
            let (typed, set) = (text.read(cx).value().trim().to_string(), set.clone());
            if typed.is_empty() {
                Err(not_typed(title))
            } else {
                Ok(Rc::new(
                    move |this: &mut Persona, _: &mut Window, cx: &mut Context<Persona>| {
                        set(this, cx, typed.clone())
                    },
                ) as MenuAction)
            }
        }
        Pick::Show { .. } => unreachable!("has details of its own"),
    };
    Details {
        body: body.into_any_element(),
        button: tr!("Add"),
        action,
    }
}

/// Why an offer can't be added before the text its title asks for is typed.
pub(super) fn not_typed(title: &str) -> String {
    tr!("Enter the {title}", title = in_sentence(title))
}

/// The same for a choice, by its title.
pub(super) fn not_chosen(title: &str) -> String {
    tr!("Choose the {title}", title = in_sentence(title))
}

/// The pane's text input under its label.
pub(super) fn text_line(label: String, text: &Entity<InputState>, cx: &App) -> Div {
    div()
        .v_flex()
        .gap_1()
        .py_1()
        .child(muted(label, cx))
        .child(Input::new(text).small())
}

/// The groups of the offers in name order.
fn groups(offers: &[Offer]) -> Vec<String> {
    let groups: BTreeSet<_> = offers.iter().filter_map(|o| o.group.clone()).collect();
    groups.into_iter().collect()
}

/// The line above the search box: what narrows the list besides its group.
fn filters(list: &Entity<ListState<PickerList>>, cx: &App) -> Option<Div> {
    let state = list.read(cx).delegate();
    let priced = state.offers.iter().any(|o| o.affordable.is_some());
    let limit = state.offers.iter().find_map(|o| Some(o.avail?.1));
    if !priced && limit.is_none() {
        return None;
    }
    let mut row = div()
        .h_flex()
        .flex_none()
        .flex_wrap()
        .gap_2()
        .min_h(px(28.0));
    if priced {
        let list = list.clone();
        row = row.child(
            Checkbox::new("picker-affordable")
                .label(tr!("Only affordable"))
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

/// The groups below each other, scrolling on their own.
fn group_column(
    groups: Vec<String>,
    list: &Entity<ListState<PickerList>>,
    cx: &App,
) -> impl IntoElement + use<> {
    let current = list.read(cx).delegate().group.clone();
    let groups = std::iter::once(None).chain(groups.into_iter().map(Some));
    let buttons = groups.enumerate().map(|(i, group)| {
        let list = list.clone();
        let label = group.clone().unwrap_or(tr!("All").into());
        Button::new(("picker-group", i))
            .accessibility_label(label.clone())
            // A label of the button's own would be centered.
            .child(div().w_full().child(label))
            .xsmall()
            .ghost()
            .selected(group == current)
            .on_click(move |_, window, cx| {
                narrow(&list, window, cx, |state| state.group = group.clone());
            })
    });
    div()
        .id("picker-groups")
        .v_flex()
        .flex_none()
        .w(px(GROUPS))
        .h_full()
        .children(buttons)
        .overflow_y_scrollbar()
}

/// The labels from the first stage to the offer of this one.
fn path(offers: &[Offer], label: &str) -> Vec<String> {
    let offer = offers.iter().find(|o| o.label == label);
    let mut path = match offer.and_then(|o| o.under.as_ref()) {
        Some(under) => path(offers, &under.parent),
        None => Vec::new(),
    };
    path.push(label.into());
    path
}

/// Selects the offer in its stage, and in the list the first one of its path it shows.
fn show(
    list: &mut ListState<PickerList>,
    label: &str,
    window: &mut Window,
    cx: &mut Context<ListState<PickerList>>,
) {
    let state = list.delegate();
    let path = path(&state.offers, label);
    let row = state.shown.iter().position(|o| path.contains(&o.label));
    let offer = state.offers.iter().find(|o| o.label == label).cloned();
    list.set_selected_index(row.map(IndexPath::new), window, cx);
    list.delegate_mut().select(offer, window, cx);
}

/// The stages after the list: what refines each offer on the way to the selected one.
fn stage_columns(list: &Entity<ListState<PickerList>>, cx: &App) -> Div {
    let state = list.read(cx).delegate();
    let path = match &state.selected {
        Some(selected) => path(&state.offers, selected),
        None => Vec::new(),
    };
    let stages = path.iter().filter_map(|parent| {
        let of = |o: &&Offer| o.under.as_ref().is_some_and(|u| u.parent == *parent);
        let offers: Vec<_> = state.offers.iter().filter(of).collect();
        let title = offers.first()?.under.as_ref()?.stage;
        let buttons = offers.into_iter().map(|offer| {
            let (list, chosen) = (list.clone(), offer.label.clone());
            let row = div()
                .h_flex()
                .w_full()
                .gap_2()
                .justify_between()
                .child(offer.label.clone())
                .child(note(offer.note.clone(), cx));
            Button::new(SharedString::from(format!("picker-stage-{}", offer.label)))
                .accessibility_label(format!("{} {}", offer.label, offer.note))
                .child(row)
                .small()
                .h(px(STAGE_ROW))
                .ghost()
                .selected(path.contains(&offer.label))
                .on_click(move |_, window, cx| {
                    list.update(cx, |list, cx| {
                        show(list, &chosen, window, cx);
                        cx.notify();
                    })
                })
        });
        let column = div()
            .id(SharedString::from(format!("picker-stage-of-{parent}")))
            .v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(muted(title, cx).flex_none().h(px(STAGE_TITLE)).px_2())
            .children(buttons)
            .overflow_y_scrollbar();
        Some(column)
    });
    div()
        .h_flex()
        .items_stretch()
        .flex_none()
        .w(px(STAGES))
        .h_full()
        .gap_3()
        .children(stages)
}

/// "1 more above availability 12": what a search finds but the filter leaves out.
fn above_text(state: &PickerList) -> Option<String> {
    let limit = state.offers.iter().find_map(|o| Some(o.avail?.1))?;
    let max = state.max_avail.unwrap_or(limit);
    (state.above > 0).then(|| {
        tr!(
            "{above} more above availability {max}",
            above = state.above,
            max
        )
    })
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
        .child(note(tr!("Availability up to").into(), cx))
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

struct PickerList {
    persona: Entity<Persona>,
    offers: Vec<Offer>,
    /// The offers the search and the filters let through.
    shown: Vec<Offer>,
    /// How many more a search finds above the highest availability listed.
    above: usize,
    query: String,
    group: Option<String>,
    only_affordable: bool,
    /// Instead of the limit the offers name.
    max_avail: Option<u32>,
    /// The label of the selected offer.
    selected: Option<String>,
    /// The chosen version of a `Pick::Choose`.
    version: Option<String>,
    text: Entity<InputState>,
}

impl PickerList {
    fn new(
        persona: Entity<Persona>,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Self {
        let text = cx.new(|cx| InputState::new(window, cx));
        cx.observe(&text, |_, _, cx| cx.notify()).detach();
        PickerList {
            persona,
            offers: Vec::new(),
            shown: Vec::new(),
            above: 0,
            query: String::new(),
            group: None,
            only_affordable: false,
            max_avail: None,
            selected: None,
            version: None,
            text,
        }
    }

    fn select(
        &mut self,
        offer: Option<Offer>,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
        let label = offer.as_ref().map(|o| o.label.clone());
        // Selecting it again keeps what was set up.
        if self.selected == label {
            return;
        }
        self.selected = label;
        self.version = None;
        self.text
            .update(cx, |text, cx| text.set_value("", window, cx));
        if let Some(Pick::Show { select, .. }) = offer.map(|o| o.pick) {
            self.persona.update(cx, |this, cx| select(this, window, cx));
        }
    }

    fn shown_offer(&self) -> Option<&Offer> {
        let label = self.selected.as_ref()?;
        self.offers.iter().find(|o| o.label == *label)
    }

    fn refresh(&mut self) {
        let found = |max_avail| {
            narrowed(
                &self.offers,
                &self.query,
                self.group.as_deref(),
                self.only_affordable,
                max_avail,
            )
        };
        let shown = found(self.max_avail);
        self.above = if self.query.is_empty() {
            0
        } else {
            found(Some(u32::MAX)).len() - shown.len()
        };
        self.shown = shown;
    }
}

/// What the list shows behind the name: for a later stage's offer, which one it refines.
fn row_note(offer: &Offer) -> String {
    let under = offer.under.as_ref();
    under.map_or(&offer.note, |u| &u.parent).clone()
}

/// The offers whose name contains `query`, those starting with it first, of the `group`
/// if one is given, and of no higher availability than `max_avail` or else their limit.
/// Those of later stages only turn up in a search.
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
        .filter(|o| o.under.is_none() || !query.is_empty())
        .filter(|o| group.is_none() || o.group.as_deref() == group)
        .filter(|o| !only_affordable || o.affordable != Some(false))
        .filter(|o| {
            o.avail
                .is_none_or(|(avail, limit)| avail <= max_avail.unwrap_or(limit))
        })
        .cloned()
        .collect();
    // Typing selects the first.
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
        let mut name = div().min_w_0().truncate().child(offer.label.clone());
        if offer.affordable == Some(false) || offer.problem.is_some() {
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
            .child(note(row_note(offer), cx).flex_none());
        Some(ListItem::new(ix.row).rounded(cx.theme().radius).child(row))
    }

    fn item_accessibility_label(&self, ix: IndexPath, _: &App) -> Option<SharedString> {
        let offer = self.shown.get(ix.row)?;
        Some(format!("{} {}", offer.label, row_note(offer)).into())
    }

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        muted(tr!("Nothing found"), cx).p_2()
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
        let offer = ix.and_then(|ix| self.shown.get(ix.row)).cloned();
        self.select(offer, window, cx);
    }
}

#[test]
fn later_stages_only_turn_up_in_a_search() {
    let offer = |label: &str, parent: Option<&str>| Offer {
        under: parent.map(|parent| Under {
            parent: parent.into(),
            stage: "Metavariant",
        }),
        note: "0 Karma".into(),
        ..Offer::new(label.into(), Pick::Choose("Version", Vec::new()))
    };
    let offers = [
        offer("Metahuman", None),
        offer("Ork", Some("Metahuman")),
        offer("Oni", Some("Ork")),
    ];
    let notes = |query: &str| -> Vec<String> {
        let shown = narrowed(&offers, query, None, false, None);
        shown.iter().map(row_note).collect()
    };
    assert_eq!(notes(""), ["0 Karma"]);
    assert_eq!(notes("on"), ["Ork"]);
    assert_eq!(path(&offers, "Oni"), ["Metahuman", "Ork", "Oni"]);
    assert_eq!(path(&offers, "None"), ["None"]);
}

#[test]
fn offers_narrow_by_name_group_and_price() {
    let offer = |label: &str, group: &str, affordable| Offer {
        group: Some(group.into()),
        affordable,
        ..Offer::new(label.into(), Pick::Choose("Version", Vec::new()))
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
fn groups_are_listed_once_in_name_order() {
    let offers = ["Tasers", "Bows", "Tasers"].map(|group| Offer {
        group: Some(group.into()),
        ..Offer::new(group.into(), Pick::Choose("Version", Vec::new()))
    });
    assert_eq!(groups(&offers), ["Bows", "Tasers"]);
}

#[test]
fn offers_narrow_by_availability() {
    let offers = [("Deck", 15), ("Link", 6), ("Paper", 0)].map(|(label, avail)| Offer {
        avail: Some((avail, 12)),
        ..Offer::new(label.into(), Pick::Choose("Version", Vec::new()))
    });
    let shown = |max| narrowed(&offers, "", None, false, max).len();
    assert_eq!(
        [None, Some(15), Some(5), Some(u32::MAX)].map(shown),
        [2, 3, 1, 3]
    );
}
