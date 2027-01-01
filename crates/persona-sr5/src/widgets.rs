use std::cell::RefCell;

use super::*;

/// For a control of a dialog: changes what is `chosen` there.
pub(super) fn choosing<C: 'static, T, F: Fn(&mut C, &T) + 'static>(
    chosen: &Rc<RefCell<C>>,
    change: F,
) -> impl Fn(&T, &mut Window, &mut App) + use<C, T, F> {
    let chosen = chosen.clone();
    move |to, window, _| {
        change(&mut chosen.borrow_mut(), to);
        window.refresh();
    }
}

/// Dialog with one text input; `button` hands the trimmed text to the character.
pub(super) fn ask_text(
    title: impl Into<SharedString>,
    button: &'static str,
    window: &mut Window,
    cx: &mut Context<Persona>,
    set: impl Fn(&Rules, &mut Character, String) + 'static,
) {
    ask_in(
        title,
        "",
        button,
        |_| None,
        window,
        cx,
        move |this, _, cx, text| edit_with_rules(this, cx, |r, c| set(r, c, text.clone())),
    );
}

/// `ask_text` for an amount of nuyen, written out below while typing. What isn't clearly
/// one stays as typed and isn't accepted: dropping a stray key could make it another amount.
pub(super) fn ask_nuyen(
    title: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut Context<Persona>,
    set: impl Fn(&Rules, &mut Character, u32) + 'static,
) {
    let read = |text: &str| {
        Some(match parse_nuyen(text) {
            _ if text.is_empty() => Ok(String::new()),
            Some(amount) => Ok(nuyen(amount)),
            None => Err(whole_nuyen().to_string()),
        })
    };
    ask_in(
        title,
        "",
        tr!("Apply"),
        read,
        window,
        cx,
        move |this, _, cx, text| {
            if let Some(amount) = parse_nuyen(&text) {
                edit_with_rules(this, cx, |r, c| set(r, c, amount))
            }
        },
    );
}

/// [`ask_fields`] with one text input, `present` in it.
pub(super) fn ask_in(
    title: impl Into<SharedString>,
    present: &str,
    button: &'static str,
    read: impl Fn(&str) -> Option<Result<String, String>> + 'static,
    window: &mut Window,
    cx: &mut Context<Persona>,
    set: impl Fn(&mut Persona, &mut Window, &mut Context<Persona>, String) + 'static,
) {
    ask_fields(
        title,
        (|_, _| None, [("", present)]),
        [button],
        move |[text], _| read(text),
        window,
        cx,
        move |this, window, cx, _, [text]| set(this, window, cx, text),
    );
}

/// Dialog with a text input for each of `fields`, a label and the present text, and `above` that
/// at a place what else there is to choose, below all if there is no such place. It shows below
/// how the texts are `read`, or why they aren't accepted; each of `buttons` hands its place and the
/// trimmed texts to `set`, Enter those of the first.
pub(super) fn ask_fields<const N: usize, const M: usize>(
    title: impl Into<SharedString>,
    (above, fields): (
        impl Fn(usize, &mut App) -> Option<AnyElement> + 'static,
        [(&'static str, &str); N],
    ),
    buttons: [&'static str; M],
    read: impl Fn(&[String; N], &App) -> Option<Result<String, String>> + 'static,
    window: &mut Window,
    cx: &mut Context<Persona>,
    set: impl Fn(&mut Persona, &mut Window, &mut Context<Persona>, usize, [String; N]) + 'static,
) {
    let inputs = fields.map(|(label, present)| {
        let present = present.to_string();
        let input = cx.new(|cx| InputState::new(window, cx).default_value(present));
        (label, input)
    });
    let entity = cx.entity();
    let (title, set) = (title.into(), Rc::new(set));
    let first = inputs.first().map(|(_, input)| input.clone());
    window.open_dialog(cx, move |dialog, _, cx| {
        let mut rows = Vec::new();
        for (i, (label, input)) in inputs.iter().enumerate() {
            rows.extend(above(i, cx));
            let input = Input::new(input);
            rows.push(match *label {
                "" => input.into_any_element(),
                label => field(label, input, cx).into_any_element(),
            });
        }
        rows.extend(above(N, cx));
        let texts = inputs.each_ref();
        let texts = texts.map(|(_, input)| input.read(cx).value().trim().to_string());
        let read = read(&texts, cx);
        let typed = N == 0 || texts.iter().any(|text| !text.is_empty());
        let accepted = typed && !matches!(read, Some(Err(_)));
        let read = read.map(|read| {
            let line = div().h(px(20.0)).text_sm();
            match read {
                Ok(text) => line.text_color(cx.theme().muted_foreground).child(text),
                Err(text) => line.text_color(cx.theme().danger).child(text),
            }
        });
        let (entity, set) = (entity.clone(), set.clone());
        let submit = Rc::new(move |i: usize, window: &mut Window, cx: &mut App| {
            entity.update(cx, |this, cx| set(this, window, cx, i, texts.clone()));
        });
        let enter = submit.clone();
        let cancel = Button::new("cancel")
            .label(tr!("Cancel"))
            .on_click(|_, window, cx| window.close_dialog(cx));
        // The first at the end, like the main button of `ask`.
        let takes = buttons.into_iter().enumerate().rev().map(|(i, label)| {
            let submit = submit.clone();
            let take = Button::new(label)
                .label(label)
                .disabled(!accepted)
                .on_click(move |_, window, cx| {
                    submit(i, window, cx);
                    window.close_dialog(cx);
                });
            if i == 0 { take.primary() } else { take }
        });
        dialog
            .title(title.clone())
            .child(div().v_flex().gap_2().children(rows))
            .children(read)
            .footer(DialogFooter::new().child(cancel).children(takes))
            // Enter in the text box goes to the dialog, not to the button.
            .on_ok(move |_, window, cx| {
                if accepted {
                    enter(0, window, cx);
                }
                accepted
            })
    });
    // The dialog has given the focus to its first control, which `above` may have put there.
    if let Some(input) = first {
        input.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
    }
}

/// Dialog that asks before an action: a button per action beside `dismiss`, which does
/// nothing. The first action is the main one and starts focused.
pub(super) fn ask(
    title: impl Into<SharedString>,
    detail: Vec<String>,
    actions: Vec<(&'static str, MenuAction)>,
    dismiss: &'static str,
    window: &mut Window,
    cx: &mut Context<Persona>,
) {
    let nothing: MenuAction = Rc::new(|_, _, _| ());
    let choices: Vec<_> = actions
        .into_iter()
        .chain([(dismiss, nothing)])
        .map(|(label, action)| {
            let entity = cx.entity();
            let run = Rc::new(move |window: &mut Window, cx: &mut App| {
                window.close_dialog(cx);
                entity.update(cx, |this, cx| action(this, window, cx));
            });
            (label, cx.focus_handle(), run)
        })
        .collect();
    let main = choices[0].1.clone();
    let title = title.into();
    window.open_dialog(cx, move |dialog, _, _| {
        let buttons = choices.iter().enumerate().rev().map(|(i, choice)| {
            let (label, focus, run) = choice.clone();
            let button = Button::new(label)
                .label(label)
                .track_focus(&focus)
                .on_click(move |_, window, cx| run(window, cx));
            if i == 0 { button.primary() } else { button }
        });
        let footer = DialogFooter::new().children(buttons);
        let choices = choices.clone();
        dialog
            .title(title.clone())
            .close_button(false)
            .overlay_closable(false)
            .children(detail.iter().map(|line| div().child(line.clone())))
            .footer(footer)
            // The dialog takes Enter before its buttons get it.
            .on_ok(move |_, window, cx| {
                if let Some((_, _, run)) = choices.iter().find(|(_, f, _)| f.is_focused(window)) {
                    run(window, cx);
                }
                false
            })
    });
    main.focus(window, cx);
}

/// A section title, in the logo's style under the Persona theme.
pub(super) fn heading(text: impl Into<SharedString>, cx: &App) -> Div {
    let heading = div().font_semibold().child(text.into());
    match cx.global::<Settings>().theme {
        ThemeChoice::Persona => heading.font_family("DINish"),
        ThemeChoice::System => heading,
    }
}

/// A number that stands out.
pub(super) fn figure(text: impl Into<SharedString>, cx: &App) -> Div {
    // As high in a button, which has a line height of its own.
    heading(text, cx).text_2xl().line_height(relative(1.25))
}

/// A form row: the muted label, then its control.
pub(super) fn field(label: impl Into<SharedString>, control: impl IntoElement, cx: &App) -> Div {
    let label = muted(label, cx).flex_none().w(px(160.0));
    div()
        .h_flex()
        .gap_3()
        .text_sm()
        .child(label)
        .child(div().flex_1().min_w_0().child(control))
}

/// What the two `columns` share, so that they fit beside the panel in the default window.
pub(super) const PAGE: f32 = 900.0;

/// A page of two columns, the left one `width` wide; below each other in a narrow window.
pub(super) fn columns(width: f32, left: Div, right: Div) -> Div {
    div()
        .h_flex()
        .flex_wrap()
        .items_start()
        .gap_x_8()
        .gap_y_6()
        .child(left.flex_none().w(px(width)))
        .child(right.flex_none().w(px(PAGE - width)))
}

/// Switches between a tab's views; `set` gets the place of the picked one.
pub(super) fn view_switch(
    id: &'static str,
    views: impl IntoIterator<Item = TabItem>,
    current: usize,
    cx: &mut Context<Persona>,
    set: impl Fn(&mut Persona, usize) + 'static,
) -> TabBar {
    TabBar::new(id)
        .segmented()
        .selected_index(current)
        .children(views)
        .on_click(cx.listener(move |this, i: &usize, _, cx| {
            set(this, *i);
            cx.notify();
        }))
}

/// A list's ruled title line: its name, a note and its Add buttons.
pub(super) fn list_head(
    title: impl Into<SharedString>,
    about: String,
    add: Vec<AnyElement>,
    cx: &App,
) -> Div {
    div()
        .h_flex()
        .min_h(px(34.0))
        .gap_2p5()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(heading(title, cx).flex_none().text_base())
        // A long note wraps instead of pushing the buttons out.
        .child(note(about, cx).flex_1().min_w_0())
        .children(add)
}

/// The width of a `stepper`'s column.
pub(super) const STEPPER: f32 = 84.0;
/// The same for the role of a contact.
pub(super) const ROLE: f32 = 240.0;
/// The same for a `remove_button`.
pub(super) const REMOVE: f32 = 80.0;

/// The muted line of column titles.
pub(super) fn head_row(cx: &App) -> Div {
    div()
        .h_flex()
        .flex_none()
        .h(px(26.0))
        .text_xs()
        .text_color(cx.theme().muted_foreground)
}

/// A row's name and the note after it, in the column that takes the spare width.
pub(super) fn name_cell(name: String, about: String, muted: bool, cx: &App) -> Div {
    // min_w_0 lets a long name wrap instead of running into the next column.
    let cell = div()
        .h_flex()
        .flex_1()
        .min_w(px(160.0))
        .gap_2()
        .child(div().min_w_0().child(name))
        .child(note(about, cx));
    if muted {
        cell.text_color(cx.theme().muted_foreground)
    } else {
        cell
    }
}

/// A table or list row with a line below it.
pub(super) fn ruled_row(cx: &App) -> Div {
    div()
        .h_flex()
        .flex_none()
        .min_h(px(34.0))
        .border_b_1()
        .border_color(cx.theme().border)
}

/// Point-buy pays for attributes and skills with Karma alone, and so does everyone in play.
pub(super) fn has_points(character: &Character) -> bool {
    character.career.is_none() && !matches!(character.creation, Creation::PointBuy { .. })
}

/// The width of a `next_rank`'s column.
pub(super) const NEXT: f32 = 76.0;

/// What the rank above `rating` costs in play, at `rate` times the new rating; nothing at `max`.
pub(super) fn next_rank(price: Option<u32>, cx: &App) -> Div {
    let price = price.map(|karma| muted(tr!("{karma} Karma", karma), cx));
    cell(NEXT).flex_none().children(price)
}

pub(super) fn next_price(rate: u32, rating: u8, max: u8) -> Option<u32> {
    (rating < max).then(|| rate * (u32::from(rating) + 1))
}

/// A label and its value at the ends of a ruled line.
pub(super) fn line(label: String, value: impl IntoElement, bad: bool, cx: &App) -> Div {
    let theme = cx.theme();
    // min_w_0 lets a long value wrap.
    let mut value = div().min_w_0().text_right().child(value);
    if bad {
        value = value.text_color(theme.danger).font_semibold();
    }
    div()
        .h_flex()
        .justify_between()
        .gap_4()
        .py_1()
        .border_b_1()
        .border_color(theme.border)
        .child(muted(label, cx).flex_none())
        .child(value)
}

/// Labelled values as ruled lines under a title.
pub(super) fn titled_lines(
    title: impl Into<SharedString>,
    lines: Vec<(String, AnyElement)>,
    cx: &App,
) -> Div {
    let lines = lines
        .into_iter()
        .map(|(label, value)| line(label, value, false, cx));
    div()
        .v_flex()
        .child(heading(title, cx).text_base())
        .children(lines)
}

pub(super) fn cell(width: f32) -> Div {
    div().w(px(width))
}

/// Text that is not the character's own, such as a hint.
pub(super) fn muted(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}

/// Small muted text after a name.
pub(super) fn note(text: String, cx: &App) -> Div {
    muted(text, cx).flex_none().text_xs()
}

/// Where the entry is printed, as a labelled "Shadowrun, Fifth Edition p. 283".
pub(super) fn source_text(
    rules: &Rules,
    category: Category,
    id: &str,
) -> Option<(&'static str, String)> {
    let text = page_reference(rules, category, id, |book| &book.name)?;
    Some((tr!("Source"), text))
}

pub(super) fn add_button(
    id: &'static str,
    label: &'static str,
    cx: &mut Context<Persona>,
    add: impl Fn(&mut Persona, &mut Window, &mut Context<Persona>) + 'static,
) -> Div {
    div().h_flex().child(
        Button::new(id)
            .label(label)
            .small()
            .on_click(cx.listener(move |this, _, window, cx| add(this, window, cx))),
    )
}

pub(super) fn remove_button(
    id: String,
    cx: &mut Context<Persona>,
    remove: impl Fn(&mut Persona, &mut Window, &mut Context<Persona>) + 'static,
) -> Button {
    Button::new(SharedString::from(id))
        .label(tr!("Remove"))
        .small()
        .compact()
        .on_click(cx.listener(move |this, _, window, cx| remove(this, window, cx)))
}

/// Which list a row input belongs to: its inputs and how to rename row `i`.
pub(super) type RowList<T = InputState> = (
    fn(&Persona) -> &[Entity<T>],
    fn(&mut Character, usize, String),
);

/// What an input for one line and one for a text of any length have in common.
pub(super) trait TextInput: EventEmitter<InputEvent> + Sized {
    fn empty(window: &mut Window, cx: &mut Context<Self>) -> Self;
    fn text(&self) -> SharedString;
    fn set_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>);
}

/// The library has one type for all of these, but doesn't name it.
macro_rules! text_input {
    ($state:ty, $empty:expr) => {
        impl TextInput for $state {
            fn empty(window: &mut Window, cx: &mut Context<Self>) -> Self {
                $empty(window, cx)
            }

            fn text(&self) -> SharedString {
                self.value()
            }

            fn set_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
                self.set_value(text.to_owned(), window, cx);
            }
        }
    };
}

text_input!(InputState, InputState::new);
// Grows with its text.
text_input!(TextareaState, |window: &mut Window, cx: &mut Context<_>| {
    TextareaState::new(window, cx).auto_grow(1, 24)
});
text_input!(EditorState, paragraphs_input);

/// A name input whose edits go to the row it currently sits at in `list`.
pub(super) fn row_input<T: TextInput>(
    (inputs, rename): RowList<T>,
    window: &mut Window,
    cx: &mut Context<Persona>,
) -> Entity<T> {
    let input = cx.new(|cx| T::empty(window, cx));
    cx.subscribe(&input, move |this: &mut Persona, input, event, cx| {
        if let InputEvent::Change = event
            && let Some(i) = inputs(this)
                .iter()
                .position(|e| e.entity_id() == input.entity_id())
        {
            let value = input.read(cx).text().to_string();
            this.edit_from(Some(input.entity_id()), cx, |c| rename(c, i, value));
        }
    })
    .detach();
    input
}

/// The empty name input of a row just added, ready to type in.
pub(super) fn new_row_input(
    list: RowList,
    window: &mut Window,
    cx: &mut Context<Persona>,
) -> Entity<InputState> {
    let input = row_input(list, window, cx);
    input.update(cx, |input, cx| input.focus(window, cx));
    input
}

/// A row's name input, in the column that takes the spare width.
pub(super) fn name_input_cell(input: &Entity<InputState>) -> Div {
    div()
        .flex_1()
        .min_w(px(140.0))
        .child(Input::new(input).small())
}

/// `-` value `+`, each button disabled at its end of `range`, with a tooltip on why.
/// A range of more than 25 steps also gets buttons for ten at once.
pub(super) fn stepper(
    id: String,
    value: u8,
    range: std::ops::RangeInclusive<u8>,
    cx: &mut Context<Persona>,
    set: impl Fn(&Rules, &mut Character, u8) + 'static,
) -> Div {
    priced_stepper(id, value, range, None, cx, set)
}

/// A `stepper` whose `+` has a tooltip with the Karma `price` of the next step.
pub(super) fn priced_stepper(
    id: String,
    value: u8,
    range: std::ops::RangeInclusive<u8>,
    price: Option<u32>,
    cx: &mut Context<Persona>,
    set: impl Fn(&Rules, &mut Character, u8) + 'static,
) -> Div {
    let price = price.map(|karma| tr!("{karma} Karma", karma));
    steps_with(id, value, range, price, cx, move |this, _, cx, to| {
        edit_with_rules(this, cx, |r, c| set(r, c, to))
    })
}

/// A `stepper` that goes by [`rules_action`], for what may cost nuyen in play.
pub(super) fn asking_stepper(
    id: String,
    value: u8,
    range: std::ops::RangeInclusive<u8>,
    cx: &mut Context<Persona>,
    set: impl Fn(&Rules, &mut Character, u8) + 'static,
) -> Div {
    let set = Rc::new(set);
    steps(id, value, range, cx, move |this, window, cx, to| {
        let set = set.clone();
        rules_action(move |r, c| set(r, c, to))(this, window, cx)
    })
}

/// A `stepper` whose clicks hand the new value to `set`.
pub(super) fn steps(
    id: String,
    value: u8,
    range: std::ops::RangeInclusive<u8>,
    cx: &mut Context<Persona>,
    set: impl Fn(&mut Persona, &mut Window, &mut Context<Persona>, u8) + 'static,
) -> Div {
    steps_with(id, value, range, None, cx, set)
}

/// `steps` with a tooltip on the `+`.
pub(super) fn steps_with(
    id: String,
    value: u8,
    range: std::ops::RangeInclusive<u8>,
    up: Option<String>,
    cx: &mut Context<Persona>,
    set: impl Fn(&mut Persona, &mut Window, &mut Context<Persona>, u8) + 'static,
) -> Div {
    let (min, max) = range.into_inner();
    let wide = max.saturating_sub(min) > 25;
    let set = Rc::new(set);
    let button = |label: &'static str, to: u8, enabled: bool, cx: &mut Context<Persona>| {
        let set = set.clone();
        let button = Button::new(SharedString::from(format!("{id}{label}")))
            .label(label)
            .small()
            .compact()
            .disabled(!enabled)
            .on_click(cx.listener(move |this, _, window, cx| set(this, window, cx, to)));
        if let Some(up) = up.clone().filter(|_| enabled && label == "+") {
            return with_tooltip(format!("{id}{label}-price"), up, button).into_any_element();
        }
        let lowers = label.starts_with('-');
        // Nobody wonders why it stops at zero.
        if enabled || (lowers && min == 0) {
            return button.into_any_element();
        }
        let end = if lowers {
            tr!("At least {min}", min)
        } else {
            tr!("At most {max}", max)
        };
        with_tooltip(format!("{id}{label}-end"), end, button).into_any_element()
    };
    div()
        .h_flex()
        .gap_1()
        .children(wide.then(|| {
            let to = value.saturating_sub(10).max(min);
            button("-10", to, value > min, cx)
        }))
        .child(button("-", value.saturating_sub(1), value > min, cx))
        .child(div().w(px(24.0)).text_center().child(value.to_string()))
        .child(button("+", value.saturating_add(1), value < max, cx))
        .children(wide.then(|| {
            let to = value.saturating_add(10).min(max);
            button("+10", to, value < max, cx)
        }))
}

/// Shows `text` while the mouse is over the control.
pub(super) fn with_tooltip(
    id: String,
    text: impl Into<SharedString>,
    control: impl IntoElement,
) -> impl IntoElement {
    let text = text.into();
    div()
        .id(SharedString::from(id))
        .tooltip(move |window, cx| Tooltip::new(text.clone()).build(window, cx))
        .child(control)
}

/// A `toggle` that edits the character.
pub(super) fn checkbox(
    id: String,
    checked: bool,
    cx: &mut Context<Persona>,
    set: impl Fn(&Rules, &mut Character, bool) + 'static,
) -> Checkbox {
    toggle(id, checked, cx, move |this, _, cx, on| {
        edit_with_rules(this, cx, |r, c| set(r, c, on))
    })
}

/// A checkbox whose clicks hand the new state to `set`.
pub(super) fn toggle(
    id: String,
    checked: bool,
    cx: &mut Context<Persona>,
    set: impl Fn(&mut Persona, &mut Window, &mut Context<Persona>, bool) + 'static,
) -> Checkbox {
    let entity = cx.entity();
    Checkbox::new(SharedString::from(id))
        .checked(checked)
        .on_click(move |&on, window, cx| entity.update(cx, |this, cx| set(this, window, cx, on)))
}

pub(super) type MenuAction = Rc<dyn Fn(&mut Persona, &mut Window, &mut Context<Persona>)>;

/// Menu action that asks for a text (`ask_text`) and hands it to `set`.
pub(super) fn ask_action(
    title: String,
    set: impl Fn(&Rules, &mut Character, String) + 'static,
) -> MenuAction {
    let set = Rc::new(set);
    Rc::new(move |_, window, cx| {
        let set = set.clone();
        ask_text(
            title.clone(),
            tr!("Apply"),
            window,
            cx,
            move |r, c, text| set(r, c, text),
        )
    })
}

/// Button with a dropdown of `(label, action)` items, searchable when there are many.
pub(super) fn menu(
    id: impl Into<SharedString>,
    label: String,
    items: Vec<(String, MenuAction)>,
    cx: &mut Context<Persona>,
) -> AnyElement {
    if items.len() > SEARCH_FROM {
        return search_menu(id.into(), label, items, cx);
    }
    let nodes = items.into_iter().map(|(l, a)| Node::Item(l, a)).collect();
    node_menu(id, label, nodes, cx)
}

#[derive(Clone)]
pub(super) enum Node {
    Item(String, MenuAction),
    /// With a check mark.
    Checked(String, MenuAction),
    /// Shown greyed out.
    Disabled(String),
    /// Opens a menu of its own.
    Group(String, Vec<Node>),
}

/// Button with a dropdown of nodes.
pub(super) fn node_menu(
    id: impl Into<SharedString>,
    label: String,
    nodes: Vec<Node>,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let entity = cx.entity();
    Button::new(id.into())
        .label(label)
        .small()
        .compact()
        .dropdown_caret(true)
        .dropdown_menu(move |menu, window, cx| with_nodes(menu, &nodes, &entity, window, cx))
        .into_any_element()
}

fn with_nodes(
    menu: PopupMenu,
    nodes: &[Node],
    entity: &Entity<Persona>,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    // gpui-component caps a menu at half the window only once it is scrollable.
    let menu = menu.scrollable(true);
    nodes.iter().fold(menu, |menu, node| match node {
        Node::Item(label, action) | Node::Checked(label, action) => {
            let (entity, action) = (entity.clone(), action.clone());
            menu.item(
                PopupMenuItem::new(label.clone())
                    .checked(matches!(node, Node::Checked(..)))
                    .on_click(move |_, window, cx| {
                        entity.update(cx, |this, cx| action(this, window, cx))
                    }),
            )
        }
        Node::Disabled(label) => menu.item(PopupMenuItem::new(label.clone()).disabled(true)),
        Node::Group(label, nodes) => {
            let (entity, nodes) = (entity.clone(), nodes.clone());
            menu.submenu(label.clone(), window, cx, move |menu, window, cx| {
                with_nodes(menu, &nodes, &entity, window, cx)
            })
        }
    })
}

/// Button with a dropdown of `(label, value)` options; picking one calls `set`.
pub(super) fn select<T: Clone + 'static>(
    id: impl Into<SharedString>,
    label: String,
    options: Vec<(String, T)>,
    cx: &mut Context<Persona>,
    set: impl Fn(&Rules, &mut Character, T) + 'static,
) -> AnyElement {
    let set = Rc::new(set);
    let items = options
        .into_iter()
        .map(|(label, value)| {
            let set = set.clone();
            let action = rules_action(move |r, c| set(r, c, value.clone()));
            (label, action)
        })
        .collect();
    menu(id, label, items, cx)
}

/// A `select` of "None" and the ids, shown by `name`, labelled with the current id.
pub(super) fn none_select<'a>(
    id: impl Into<SharedString>,
    name: impl Fn(&str) -> String,
    ids: impl IntoIterator<Item = &'a str>,
    current: Option<&str>,
    cx: &mut Context<Persona>,
    set: impl Fn(&Rules, &mut Character, Option<String>) + 'static,
) -> AnyElement {
    let options = std::iter::once((tr!("None").to_string(), None))
        .chain(ids.into_iter().map(|id| (name(id), Some(id.to_owned()))))
        .collect();
    let label = current.map_or(tr!("None").to_string(), &name);
    select(id, label, options, cx, set)
}

/// A menu action that edits the character, asking first how that came about in play, where
/// this makes a difference, and if it drops anything else.
pub(super) fn rules_action(set: impl Fn(&Rules, &mut Character) + 'static) -> MenuAction {
    played_action(Free::Never, set)
}

/// `rules_action` for something that is settled in play already.
pub(super) fn settled_action(set: impl Fn(&Rules, &mut Character) + 'static) -> MenuAction {
    try_settled_action(move |r, c| {
        set(r, c);
        Ok(())
    })
}

/// `settled_action` for an edit that can fail.
pub(super) fn try_settled_action(
    set: impl Fn(&Rules, &mut Character) -> Result<(), String> + 'static,
) -> MenuAction {
    let set = Rc::new(set);
    Rc::new(move |this, window, cx| {
        let (trial, apply) = (set.clone(), set.clone());
        // What fails loses nothing, and is told when it is applied.
        let trial = move |r: &Rules, c: &mut Character| {
            if let Ok(after) = edited(r, c, &*trial) {
                *c = after;
            }
        };
        confirm_losses(this, window, cx, trial, move |this, window, cx| {
            try_edit(this, window, cx, &*apply);
            // A contact may have come or gone.
            this.show_names(window, cx);
        })
    })
}

/// Edits the character with the rules at hand.
pub(super) fn edit_with_rules(
    this: &mut Persona,
    cx: &mut Context<Persona>,
    set: impl Fn(&Rules, &mut Character),
) {
    let rules = this.rules.clone();
    if let Ok(rules) = &rules {
        this.edit(cx, |c| set(rules, c));
    }
}

/// `edit_with_rules` for an edit that can fail: then the character stays as it was, and the
/// player and the log are told why. Was it made?
pub(super) fn try_edit(
    this: &mut Persona,
    window: &mut Window,
    cx: &mut Context<Persona>,
    set: impl FnOnce(&Rules, &mut Character) -> Result<(), String>,
) -> bool {
    let (Ok(rules), Some(character)) = (&this.rules, &this.character) else {
        return false;
    };
    match edited(rules, character, set) {
        Ok(after) => {
            this.edit(cx, |c| *c = after);
            true
        }
        Err(why) => {
            log::error!("an edit failed: {why}");
            let message = tr!("The change was not made: {why}", why);
            window.push_notification(Notification::error(message), cx);
            false
        }
    }
}

/// The character after the edit; one that fails may have changed a part already.
fn edited(
    rules: &Rules,
    character: &Character,
    set: impl FnOnce(&Rules, &mut Character) -> Result<(), String>,
) -> Result<Character, String> {
    let mut after = character.clone();
    set(rules, &mut after)?;
    Ok(after)
}

/// The whole amount typed, digits only: a point or comma could be thousands or decimals.
pub(super) fn parse_nuyen(text: &str) -> Option<u32> {
    let digits = text.chars().all(|c| c.is_ascii_digit());
    digits.then(|| text.parse().ok()).flatten()
}

/// A number with a point or comma for its decimals.
pub(super) fn parse_decimal(text: &str) -> Option<f64> {
    let text = text.replace(',', ".");
    let digits = text.chars().all(|c| c.is_ascii_digit() || c == '.');
    digits.then(|| text.parse().ok()).flatten()
}

#[cfg(test)]
mod tests;
