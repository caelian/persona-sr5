use super::*;
use std::ops::Range;

/// The width of the column with the looks.
const LOOKS_WIDTH: f32 = 440.0;
/// The most rows a text shows at once.
const ROWS: usize = 60;

/// The size of the portrait.
const PORTRAIT: (f32, f32) = (160.0, 200.0);

/// Who the character is, in the player's own words; no rule goes by it.
pub(super) fn profile(
    portrait: &Option<Arc<Image>>,
    looks: &[Entity<InputState>],
    texts: &[Entity<EditorState>],
    window: &mut Window,
    cx: &mut Context<Persona>,
) -> Div {
    let portrait = portrait_row(portrait, cx);
    let fields = Appearance::ALL.iter().zip(looks);
    let fields = fields.map(|(look, input)| field(look.name(), Input::new(input).small(), cx));
    let left = div()
        .v_flex()
        .gap_2()
        .child(heading(tr!("Portrait"), cx))
        .child(portrait.mb_4())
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

fn portrait_row(portrait: &Option<Arc<Image>>, cx: &mut Context<Persona>) -> Div {
    let frame = div()
        .flex_none()
        .w(px(PORTRAIT.0))
        .h(px(PORTRAIT.1))
        .rounded(cx.theme().radius)
        .overflow_hidden()
        .bg(cx.theme().muted);
    let frame = match portrait {
        Some(image) => frame.child(img(image.clone()).size_full().object_fit(ObjectFit::Cover)),
        None => {
            let nothing = muted(tr!("No image on file"), cx).text_sm();
            frame.h_flex().justify_center().child(nothing)
        }
    };
    let choose = Button::new("choose-portrait")
        .label(tr!("Choose picture…"))
        .small()
        .on_click(cx.listener(|this, _, window, cx| this.choose_portrait(window, cx)));
    let remove = portrait.is_some().then(|| {
        Button::new("remove-portrait")
            .label(tr!("Remove"))
            .small()
            .on_click(cx.listener(|this, _, window, cx| this.set_portrait(None, window, cx)))
    });
    let cut = tr!("Cut to 4:5: a wide picture loses its sides, a tall one its lower part");
    let beside = div()
        .v_flex()
        .flex_1()
        .min_w_0()
        .items_start()
        .gap_2()
        .child(choose)
        .children(remove)
        .child(muted(cut, cx).w_full().text_xs());
    div()
        .h_flex()
        .items_start()
        .gap_4()
        .child(frame)
        .child(beside)
}

pub(super) fn screen_image(portrait: &Portrait) -> Arc<Image> {
    let (format, file) = portrait.picture();
    let format = ImageFormat::from_mime_type(format.to_mime_type());
    Arc::new(Image::from_bytes(format.unwrap_or(ImageFormat::Jpeg), file))
}

impl Persona {
    fn set_portrait(
        &mut self,
        portrait: Option<Portrait>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(cx, |c| c.portrait = portrait);
        self.show_names(window, cx);
    }

    fn choose_portrait(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let number = self.number;
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = paths.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let file = path.clone();
            // A large photo takes a moment.
            let read = cx.background_spawn(async move { Portrait::read(&file) });
            let read = read.await;
            this.update_in(cx, |this, window, cx| match read {
                // Another character may be here by now.
                Ok(_) if this.number != number => {}
                Ok(portrait) => this.set_portrait(Some(portrait), window, cx),
                Err(e) => {
                    let message = tr!("Couldn't open {file}: {e}", file = file_name(&path), e);
                    window.push_notification(Notification::error(message), cx);
                }
            })
            .ok();
        })
        .detach();
    }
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
