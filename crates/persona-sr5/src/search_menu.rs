use super::*;

/// A menu of more options than this is a `search_menu`.
pub(super) const SEARCH_FROM: usize = 12;

/// Button with a searchable list of `(label, action)` items; picking one closes it.
pub(super) fn search_menu(
    id: SharedString,
    label: String,
    items: Vec<(String, MenuAction)>,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let persona = cx.entity();
    let button = Button::new(id.clone())
        .label(label)
        .small()
        .compact()
        .dropdown_caret(true);
    Popover::new(format!("{id}-search"))
        .p_2()
        .trigger(button)
        .content(move |_, window, cx| {
            let popover = cx.entity();
            // Lives as long as the popover is open, so each opening starts afresh.
            let list = window.use_keyed_state(format!("{id}-list"), cx, |window, cx| {
                let state = SearchList {
                    persona: persona.clone(),
                    popover,
                    items: Vec::new(),
                    query: String::new(),
                    selected: None,
                };
                let mut list = ListState::new(state, window, cx).searchable(true);
                list.focus(window, cx);
                list
            });
            list.update(cx, |list, _| list.delegate_mut().items = items.clone());
            let list = List::new(&list).small().search_placeholder(tr!("Search"));
            div().w(px(260.0)).h(px(320.0)).text_sm().child(list)
        })
        .into_any_element()
}

struct SearchList {
    persona: Entity<Persona>,
    popover: Entity<PopoverState>,
    items: Vec<(String, MenuAction)>,
    query: String,
    selected: Option<usize>,
}

impl SearchList {
    fn shown(&self) -> impl Iterator<Item = &(String, MenuAction)> {
        let query = self.query.to_lowercase();
        let items = self.items.iter();
        items.filter(move |(label, _)| label.to_lowercase().contains(&query))
    }
}

impl ListDelegate for SearchList {
    type Item = ListItem;

    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        self.query = query.into();
        Task::ready(())
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.shown().count()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        let (label, _) = self.shown().nth(ix.row)?;
        let label = div().text_sm().child(label.clone());
        Some(
            ListItem::new(ix.row)
                .rounded(cx.theme().radius)
                .child(label),
        )
    }

    fn item_accessibility_label(&self, ix: IndexPath, _: &App) -> Option<SharedString> {
        let (label, _) = self.shown().nth(ix.row)?;
        Some(label.clone().into())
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
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.selected = ix.map(|ix| ix.row);
    }

    fn confirm(&mut self, _: bool, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        let Some((_, action)) = self.selected.and_then(|row| self.shown().nth(row)) else {
            return;
        };
        let action = action.clone();
        // Closed first: the action may open a dialog, which takes the focus.
        self.popover
            .update(cx, |popover, cx| popover.dismiss(window, cx));
        self.persona.update(cx, |this, cx| action(this, window, cx));
    }
}
