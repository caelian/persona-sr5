//! The character on paper: a PDF to print or to have on a tablet at the table.
//!
//! `sheet` is what there is to show; how it looks is up to the layout in `data/play-sheet`.

use super::*;
use gpui_component::checkbox::Checkbox;
use gpui_component::spinner::Spinner;
use persona_sr5_core::language::translated;
use persona_sr5_core::rules::CardSection;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;

mod archetype;
#[cfg(test)]
mod contrast;
mod gear;
mod matrix;
mod profile;
mod rule_cards;
mod sheet;
mod spirits;
mod sprites;
use sheet::Sheet;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Paper {
    #[default]
    A4,
    Letter,
    Legal,
}

impl Paper {
    pub(super) const ALL: [Paper; 3] = [Paper::A4, Paper::Letter, Paper::Legal];

    pub(super) fn choices() -> Vec<(Paper, SharedString)> {
        Self::ALL.map(|p| (p, format!("{p:?}").into())).into()
    }

    /// In points.
    fn size(self) -> (f32, f32) {
        match self {
            Paper::A4 => (595.0, 842.0),
            Paper::Letter => (612.0, 792.0),
            Paper::Legal => (612.0, 1008.0),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Look {
    #[default]
    Day,
    Night,
    /// Only grays, for e-paper and printers without colors.
    Ink,
}

impl Look {
    pub(super) fn choices() -> Vec<(Look, SharedString)> {
        vec![
            (Look::Day, tr!("Day").into()),
            (Look::Night, tr!("Night").into()),
            (Look::Ink, tr!("Grayscale").into()),
        ]
    }
}

/// What is asked for each print.
#[derive(Debug, Clone, Copy)]
struct PrintChoice {
    language: Language,
    paper: Paper,
    look: Look,
    archetype: &'static str,
    how_to_roll: bool,
    called_shots: bool,
}

/// What the layout is given.
#[derive(Serialize)]
struct Given<'a> {
    sheet: &'a Sheet,
    trade: &'static str,
    look: Look,
    /// Width and height in points.
    paper: (f32, f32),
    /// Chapters that are only there if asked for.
    extras: Vec<&'static str>,
}

fn layout_folder() -> PathBuf {
    data_dir().join("play-sheet")
}

/// The sheet, whose texts are in the language already, as a PDF.
fn pdf(sheet: &Sheet, choice: PrintChoice) -> Result<Vec<u8>, String> {
    let extras = [
        (choice.how_to_roll, "how-to-roll"),
        (choice.called_shots, "called-shots"),
    ];
    let extras = extras.into_iter().filter(|(asked, _)| *asked);
    let given = Given {
        sheet,
        trade: choice.archetype,
        look: choice.look,
        paper: choice.paper.size(),
        extras: extras.map(|(_, name)| name).collect(),
    };
    let translate = |english: &str| translated(english).unwrap_or(english).to_owned();
    let grey = choice.look == Look::Ink;
    choice
        .language
        .during(|| persona_sr5_print::draw(&layout_folder(), &given, translate, sheet.name(), grey))
}

/// Whether the books of the character have rules for them.
fn has_called_shots(rules: &Rules, character: &Character) -> bool {
    let mut parts = rules.rule_cards.iter();
    parts.any(|card| {
        card.section == CardSection::BodyParts
            && allowed(rules, character, Category::RuleCards, &card.id)
    })
}

fn archetype_menu(
    chosen: &Rc<RefCell<PrintChoice>>,
    entity: &Entity<Persona>,
    cx: &mut App,
) -> AnyElement {
    let names = archetype::names();
    let current = chosen.borrow().archetype;
    let label = names.iter().find(|(id, _)| *id == current);
    let label = label.map_or(current, |(_, name)| name).to_owned();
    let items = names.into_iter().map(|(id, name)| {
        let choose = choosing(chosen, move |c: &mut PrintChoice, _: &()| c.archetype = id);
        let action: MenuAction = Rc::new(move |_, window, cx| choose(&(), window, cx));
        (name.to_owned(), action)
    });
    let items = items.collect();
    entity.update(cx, |_, cx| menu("print-archetype", label, items, cx))
}

impl Persona {
    /// Asks how this one print is to be, starting with the settings and the likely archetype.
    pub(super) fn print(&mut self, _: &Print, window: &mut Window, cx: &mut Context<Self>) {
        // The menus stay usable under a dialog.
        if self.printing || window.has_active_dialog(cx) {
            return;
        }
        let (Ok(rules), Some(character)) = (&self.rules, &self.character) else {
            return;
        };
        let settings = cx.global::<Settings>();
        let chosen = Rc::new(RefCell::new(PrintChoice {
            language: Language::in_use(),
            paper: settings.paper,
            look: settings.look,
            archetype: archetype::archetype(rules, character),
            how_to_roll: false,
            called_shots: false,
        }));
        let has_called_shots = has_called_shots(rules, character);
        let entity = cx.entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let choice = *chosen.borrow();
            let languages = radio_row(
                "print-language",
                Language::ALL.map(|l| (l, l.name().into())).into(),
                choice.language,
                choosing(&chosen, |c: &mut PrintChoice, language| {
                    c.language = *language
                }),
            );
            let papers = radio_row(
                "print-paper",
                Paper::choices(),
                choice.paper,
                choosing(&chosen, |c: &mut PrintChoice, paper| c.paper = *paper),
            );
            let looks = radio_row(
                "print-look",
                Look::choices(),
                choice.look,
                choosing(&chosen, |c: &mut PrintChoice, look| c.look = *look),
            );
            let archetypes = archetype_menu(&chosen, &entity, cx);
            let extras = div()
                .v_flex()
                .gap_2()
                .child(
                    Checkbox::new("print-how-to-roll")
                        .label(tr!("How to roll"))
                        .checked(choice.how_to_roll)
                        .on_click(choosing(&chosen, |c: &mut PrintChoice, on| {
                            c.how_to_roll = *on
                        })),
                )
                .child(
                    Checkbox::new("print-called-shots")
                        .label(if has_called_shots {
                            tr!("Called shots")
                        } else {
                            tr!("Called shots (needs Run & Gun)")
                        })
                        .checked(choice.called_shots)
                        .disabled(!has_called_shots)
                        .on_click(choosing(&chosen, |c: &mut PrintChoice, on| {
                            c.called_shots = *on
                        })),
                );
            let choices = div()
                .v_flex()
                .gap_3()
                .child(field(tr!("Language"), languages, cx))
                .child(field(tr!("Paper"), papers, cx))
                .child(field(tr!("Look"), looks, cx))
                .child(field(tr!("Archetype"), archetypes, cx))
                .child(field(tr!("Extra chapters"), extras, cx));
            let entity = entity.clone();
            let print = Rc::new(move |window: &mut Window, cx: &mut App| {
                entity.update(cx, |this, cx| this.write_print(choice, window, cx));
            });
            let enter = print.clone();
            let cancel = Button::new("cancel")
                .label(tr!("Cancel"))
                .on_click(|_, window, cx| window.close_dialog(cx));
            let save = Button::new("save")
                .label(tr!("Save as…"))
                .primary()
                .on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    print(window, cx);
                });
            dialog
                .w(px(480.0))
                .title(tr!("Print to PDF"))
                .child(choices)
                .footer(DialogFooter::new().child(cancel).child(save))
                .on_ok(move |_, window, cx| {
                    enter(window, cx);
                    true
                })
        });
    }

    /// Asks where to, writes the PDF there and opens it in the system's viewer, which prints.
    /// The sheet shows the character as it is now, whatever is changed meanwhile.
    fn write_print(&mut self, choice: PrintChoice, window: &mut Window, cx: &mut Context<Self>) {
        let (Ok(rules), Some(character), false) = (&self.rules, &self.character, self.printing)
        else {
            return;
        };
        let sheet = choice.language.during(|| Sheet::of(rules, character));
        let suggested = match &self.file {
            Some(file) => file.path.with_extension("pdf"),
            None => file_named(&character.name, ".pdf"),
        };
        self.printing = true;
        cx.spawn_in(window, async move |this, cx| {
            if let Some(path) = ask_path(suggested, ".pdf", cx).await {
                write_sheet(sheet, choice, path, cx).await;
            }
            this.update(cx, |this, _| this.printing = false).ok();
        })
        .detach();
    }
}

/// Tells that it is at work, as that may take a second.
async fn write_sheet(
    sheet: Sheet,
    choice: PrintChoice,
    path: PathBuf,
    cx: &mut AsyncWindowContext,
) {
    struct Generating;
    let told = Notification::new()
        .id::<Generating>()
        .autohide(false)
        .content(|_, _, _| {
            let row = div().h_flex().gap_3().text_sm();
            row.child(Spinner::new())
                .child(tr!("Generating play sheet"))
                .into_any_element()
        });
    cx.update(|window, cx| window.push_notification(told, cx))
        .ok();
    let file = path.clone();
    let made = cx.background_spawn(async move {
        let pdf = pdf(&sheet, choice)?;
        replace_file(&file, pdf, false).map_err(|e| e.to_string())
    });
    let made = made.await;
    cx.update(|window, cx| {
        window.remove_notification::<Generating>(cx);
        match made {
            Ok(()) => cx.open_with_system(&path),
            Err(e) => {
                let message = tr!("Couldn't write {file}: {e}", file = file_name(&path), e);
                window.push_notification(Notification::error(message), cx);
            }
        }
    })
    .ok();
}

#[cfg(test)]
mod tests;
