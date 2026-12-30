use super::*;
use std::ops::Range;

/// The width of the column with the looks.
const LOOKS_WIDTH: f32 = 440.0;
/// The most rows a text shows at once.
const ROWS: usize = 60;

/// Who the character is, in the player's own words; no rule goes by it.
pub(super) fn profile(
    looks: &[Entity<InputState>],
    texts: &[Entity<EditorState>],
    window: &mut Window,
    cx: &mut Context<Persona>,
) -> Div {
    let fields = Appearance::ALL.iter().zip(looks);
    let fields = fields.map(|(look, input)| field(look.name(), Input::new(input).small(), cx));
    let left = div()
        .v_flex()
        .gap_2()
        .child(heading(tr!("Looks"), cx))
        .children(fields);
    let titles = [tr!("Description"), tr!("Background")];
    let texts = titles.into_iter().zip(texts).map(|(title, input)| {
        let text = div()
            .v_flex()
            .gap_2()
            .child(heading(title, cx))
            .child(paragraphs(input, window, cx));
        text.text_sm()
    });
    let right = div().v_flex().gap_6().children(texts);
    columns(LOOKS_WIDTH, left, right)
}

pub(super) const LOOKS: RowList = (
    |p| &p.looks,
    |c, i, value| set_look(c, Appearance::ALL[i], value),
);

pub(super) const TEXTS: RowList<EditorState> = (
    |p| &p.texts,
    |c, i, value| *[&mut c.description, &mut c.background][i] = value,
);

/// Only an editor can have space between its lines: one without all that is for code.
pub(super) fn paragraphs_input(window: &mut Window, cx: &mut Context<EditorState>) -> EditorState {
    let gaps = Rc::new(Gaps(cx.weak_entity()));
    let mut input = EditorState::new(window, cx)
        .line_number(false)
        .folding(false)
        .indent_guides(false)
        .auto_close(false)
        .smart_indent(false)
        .searchable(false);
    input.set_spacer_provider(Some(gaps), cx);
    input
}

/// The input, as high as its text.
fn paragraphs(
    input: &Entity<EditorState>,
    window: &mut Window,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let rows = |cx: &App| input.read(cx).display_map().display_row_count();
    let shown = rows(cx);
    // How the text wraps, and with it the height, is only known once it is laid out.
    let (view, laid_out) = (cx.weak_entity(), input.clone());
    window.on_next_frame(move |_, cx| {
        if laid_out.read(cx).display_map().display_row_count() != shown {
            view.update(cx, |_, cx| cx.notify()).ok();
        }
    });
    let line = input.read(cx).line_height().unwrap_or(px(21.0));
    Editor::new(input)
        .h(line * shown.clamp(1, ROWS) as f32 + px(20.0))
        .font_family(cx.theme().font_family.clone())
        .text_sm()
        // An editor doesn't show by itself where one types.
        .when(input.focus_handle(cx).is_focused(window), |editor| {
            editor.border_color(cx.theme().ring)
        })
}

/// Sets the paragraphs of a text apart, without a change to the text.
struct Gaps(WeakEntity<EditorState>);

impl SpacerProvider for Gaps {
    fn spacers(&self, _: Range<usize>, cx: &App) -> Vec<Spacer> {
        let text = self.0.read_with(cx, |input, _| input.value());
        let gaps = text.map_or(Vec::new(), |text| gaps(&text));
        gaps.into_iter()
            .map(|line| Spacer::below(line, 1))
            .collect()
    }
}

/// The lines with a gap below: not beside an empty one, which is a gap already.
fn gaps(text: &str) -> Vec<usize> {
    let lines: Vec<_> = text
        .split('\n')
        .map(|line| line.trim().is_empty())
        .collect();
    let pairs = lines.windows(2).enumerate();
    let apart = pairs.filter(|(_, empty)| !empty[0] && !empty[1]);
    apart.map(|(line, _)| line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paragraphs_are_apart_once() {
        assert!(gaps("").is_empty());
        assert!(gaps("One").is_empty());
        assert_eq!(gaps("One\nTwo\nThree"), [0, 1]);
        assert_eq!(gaps("One\n\nTwo\nThree\n"), [2]);
    }
}
