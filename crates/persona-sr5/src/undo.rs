use super::*;
use persona_sr5_core::changes::Changes;
use persona_sr5_core::wording::{changes_in_words, losses_and_changes};

/// How many steps can be undone.
const STEPS: usize = 1000;

/// How many changes a notification lists.
const TOLD: usize = 8;

/// Marks the notification of an undo or redo: the next one takes its place.
struct Stepped;

/// The steps that led to the open character, and those taken back.
#[derive(Default)]
pub(super) struct Trail {
    done: Vec<Changes>,
    undone: Vec<Changes>,
    /// The input whose typing made the last step; more of it is the same step.
    typing: Option<EntityId>,
}

impl Trail {
    fn record(&mut self, before: &Character, after: &Character, typing: Option<EntityId>) {
        if before == after {
            return;
        }
        self.undone.clear();
        let same = self
            .done
            .last()
            .filter(|_| typing.is_some() && typing == self.typing);
        let start = same.and_then(|step| step.back(before));
        if start.is_some() {
            self.done.pop();
        }
        self.typing = typing;
        let start = start.as_ref().unwrap_or(before);
        if start == after {
            // Typed back to how it was.
            self.typing = None;
            return;
        }
        if self.done.len() == STEPS {
            self.done.remove(0);
        }
        self.done.push(Changes::between(start, after));
    }

    fn back(&mut self, character: &Character) -> Option<Character> {
        self.typing = None;
        let before = self.done.last()?.back(character)?;
        self.undone.extend(self.done.pop());
        Some(before)
    }

    fn forward(&mut self, character: &Character) -> Option<Character> {
        self.typing = None;
        let after = self.undone.last()?.forward(character)?;
        self.done.extend(self.undone.pop());
        Some(after)
    }
}

impl Persona {
    pub(super) fn edit(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Character)) {
        self.edit_from(None, cx, change);
    }

    /// `edit` by typing in `input`: one step to undo until something else is edited.
    pub(super) fn edit_from(
        &mut self,
        input: Option<EntityId>,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Character),
    ) {
        if let Some(character) = &mut self.character {
            let before = character.clone();
            change(character);
            if let Ok(rules) = &self.rules {
                character.settle(&before, rules);
            }
            self.trail.record(&before, character, input);
            cx.notify();
        }
    }

    pub(super) fn undo(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        self.step(tr!("Undo"), Trail::back, window, cx);
    }

    pub(super) fn redo(&mut self, _: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        self.step(tr!("Redo"), Trail::forward, window, cx);
    }

    fn step(
        &mut self,
        name: &str,
        to: fn(&mut Trail, &Character) -> Option<Character>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The menus stay usable under a dialog.
        if self.busy(window, cx).is_some() {
            return;
        }
        let Some(before) = self.character.clone() else {
            return;
        };
        let Some(character) = to(&mut self.trail, &before) else {
            return;
        };
        self.character = Some(character);
        self.follow_profile(cx);
        if let Some(told) = self.changes_since(name, &before, false) {
            window.push_notification(told.id::<Stepped>(), cx);
        }
        self.show_names(window, cx);
        cx.notify();
    }

    /// Tells what `by` made of the character, as a warning when `warn` is set and something
    /// was lost; `None` when nothing the player sees changed.
    pub(super) fn changes_since(
        &self,
        by: &str,
        before: &Character,
        warn: bool,
    ) -> Option<Notification> {
        let (Ok(rules), Some(after)) = (&self.rules, &self.character) else {
            return None;
        };
        let [lost, changes] = if warn {
            losses_and_changes(rules, before, after)
        } else {
            [Vec::new(), changes_in_words(rules, before, after)]
        };
        let text = message(changes, &lost);
        let note = if lost.is_empty() {
            Notification::info(text.clone())
        } else {
            Notification::warning(text.clone())
        };
        (!text.is_empty()).then(|| note.title(by.to_owned()))
    }

    /// What keeps the character from being changed behind it: a dialog's answer is about
    /// the character as it is, the page of profiles hides it.
    pub(super) fn busy(&self, window: &mut Window, cx: &mut App) -> Option<&'static str> {
        if window.has_active_dialog(cx) {
            Some("a dialog is open")
        } else if self.editing_profile.is_some() {
            Some("the page of rule profiles is open")
        } else {
            None
        }
    }

    /// Takes over the followed profile as the settings have it now; no step to undo.
    pub(super) fn follow_profile(&mut self, cx: &App) {
        if let Some(profile) = self.changed_profile(cx)
            && let Some(character) = &mut self.character
        {
            character.rules.profile = Some(profile);
        }
    }

    /// Whether the character differs from its file, or from how it was created.
    pub(super) fn unsaved(&self) -> bool {
        self.character != self.saved
    }

    fn typing_name(&self, window: &Window, cx: &App) -> bool {
        let lines = [&self.contact_names, &self.looks].into_iter().flatten();
        let lines = std::iter::once(&self.name).chain(lines);
        let notes = self
            .contact_notes
            .iter()
            .map(|input| input.focus_handle(cx));
        let texts = self.texts.iter().map(|input| input.focus_handle(cx));
        let mut inputs = lines
            .map(|input| input.focus_handle(cx))
            .chain(notes)
            .chain(texts);
        inputs.any(|input| input.is_focused(window))
    }

    /// Makes the name and text inputs, and the portrait, show what the character has.
    pub(super) fn show_names(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = &self.character else {
            return;
        };
        show_text(&self.name, &c.name, window, cx);
        self.portrait = c.portrait.as_ref().map(screen_image);
        self.contact_order = contact_order(c);
        let names = c.contacts.iter().map(|k| k.name.as_str());
        self.contact_names = row_inputs(&self.contact_names, names, CONTACT_NAME, window, cx);
        let notes = c.contacts.iter().map(|k| k.notes.as_str());
        self.contact_notes = row_inputs(&self.contact_notes, notes, CONTACT_NOTES, window, cx);
        let looks = Appearance::ALL.map(|look| c.looks.get(&look).map_or("", String::as_str));
        self.looks = row_inputs(&self.looks, looks.into_iter(), LOOKS, window, cx);
        let texts = [&*c.description, &*c.background];
        self.texts = row_inputs(&self.texts, texts.into_iter(), TEXTS, window, cx);
    }
}

/// Every loss first, then the changes.
fn message(changes: Vec<String>, lost: &[String]) -> String {
    let changes = shortened(changes);
    if lost.is_empty() {
        return changes.join("\n");
    }
    let lost = tr!("Lost: {lost}", lost = lost.join(", "));
    std::iter::once(lost)
        .chain(changes)
        .collect::<Vec<_>>()
        .join("\n")
}

/// As many lines as fit a notification, the last one counts the rest.
fn shortened(mut lines: Vec<String>) -> Vec<String> {
    if lines.len() > TOLD {
        let rest = lines.split_off(TOLD - 1).len();
        lines.push(tr!("and {rest} more", rest));
    }
    lines
}

/// `step`, taken from a focused name input: its own undo would add steps to the character
/// instead of taking them back.
pub(super) fn before_name_input<A>(
    step: fn(&mut Persona, &A, &mut Window, &mut Context<Persona>),
) -> impl Fn(&mut Persona, &A, &mut Window, &mut Context<Persona>) {
    move |this, action, window, cx| {
        if this.typing_name(window, cx) {
            step(this, action, window, cx);
            cx.stop_propagation();
        }
    }
}

/// One input per name, the `present` ones first.
fn row_inputs<'a, T: TextInput>(
    present: &[Entity<T>],
    names: impl Iterator<Item = &'a str>,
    list: RowList<T>,
    window: &mut Window,
    cx: &mut Context<Persona>,
) -> Vec<Entity<T>> {
    let mut present = present.iter();
    names
        .map(|name| {
            let input = match present.next() {
                Some(input) => input.clone(),
                None => row_input(list, window, cx),
            };
            show_text(&input, name, window, cx);
            input
        })
        .collect()
}

/// Leaves an input that shows it already alone: setting the text moves the cursor.
fn show_text<T: TextInput>(input: &Entity<T>, text: &str, window: &mut Window, cx: &mut App) {
    input.update(cx, |input, cx| {
        if input.text() != text {
            input.set_text(text, window, cx);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> Character {
        let (_, mut c) = rules_and_human();
        c.name = name.into();
        c
    }

    #[test]
    fn steps_go_back_and_forward_and_typing_is_one() {
        let mut trail = Trail::default();
        let input = Some(EntityId::from(1));
        let [a, b, c, d] = ["A", "B", "C", "D"].map(named);
        trail.record(&a, &a, None);
        assert_eq!(trail.back(&a), None);

        trail.record(&a, &b, None);
        trail.record(&b, &c, input);
        trail.record(&c, &d, input);
        assert_eq!(trail.back(&d), Some(b.clone()));
        assert_eq!(trail.back(&b), Some(a.clone()));
        assert_eq!(trail.back(&a), None);
        assert_eq!(trail.forward(&a), Some(b.clone()));
        assert_eq!(trail.forward(&b), Some(d.clone()));

        // Typing on after an undo is a new step, and drops what was undone.
        assert_eq!(trail.back(&d), Some(b.clone()));
        trail.record(&b, &c, input);
        assert_eq!(trail.forward(&c), None);
        assert_eq!(trail.back(&c), Some(b.clone()));

        // Typing back to how it was leaves no step, and the one before alone.
        trail.record(&b, &c, input);
        trail.record(&c, &b, input);
        trail.record(&b, &d, input);
        assert_eq!(trail.back(&d), Some(b.clone()));
        assert_eq!(trail.back(&b), Some(a));
    }

    #[test]
    fn a_notification_counts_what_it_leaves_out() {
        let lines = |n: usize| (0..n).map(|i| i.to_string()).collect::<Vec<_>>();
        assert_eq!(shortened(lines(TOLD)), lines(TOLD));
        let short = shortened(lines(TOLD + 1));
        assert_eq!((short.len(), &*short[TOLD - 1]), (TOLD, "and 2 more"));

        // Losses are never left out.
        let lost = lines(TOLD + 5);
        let changes = vec!["Body 3 → 4".into()];
        let text = format!("Lost: {}\nBody 3 → 4", lost.join(", "));
        assert_eq!(message(changes, &lost), text);
    }

    #[test]
    fn a_change_that_was_no_step_stays() {
        let mut trail = Trail::default();
        let a = named("A");
        let mut b = named("B");
        trail.record(&a, &b, None);
        b.rules.profile = Some(Profile::default());
        let undone = trail.back(&b).unwrap();
        assert_eq!((undone.name, undone.rules), (a.name, b.rules));
    }

    #[test]
    fn the_oldest_steps_go_first() {
        let mut trail = Trail::default();
        let first = named("");
        let names: Vec<_> = (0..STEPS + 2)
            .map(|i| Character {
                name: i.to_string(),
                ..first.clone()
            })
            .collect();
        for pair in names.windows(2) {
            trail.record(&pair[0], &pair[1], None);
        }
        let mut now = names.last().cloned().unwrap();
        while let Some(before) = trail.back(&now) {
            now = before;
        }
        assert_eq!(now.name, "1");
    }
}
