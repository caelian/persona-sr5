use super::*;
use gpui_component::history::History;

/// The states an open character went through, the current one last.
#[derive(Default)]
pub(super) struct Trail {
    states: History<Character>,
    /// The input whose typing made the last state; more of it is the same step.
    typing: Option<EntityId>,
}

impl Trail {
    fn record(&mut self, before: Character, after: &Character, typing: Option<EntityId>) {
        if before == *after {
            return;
        }
        if typing.is_none() || typing != self.typing {
            // Not always the last state: following a changed profile is no step.
            self.states.replace_current(before);
            self.states.push(after.clone());
        } else {
            self.states.replace_current(after.clone());
        }
        self.typing = typing;
    }

    fn back(&mut self) -> Option<Character> {
        self.typing = None;
        self.states.back()
    }

    fn forward(&mut self) -> Option<Character> {
        self.typing = None;
        self.states.forward()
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
            self.trail.record(before, character, input);
            cx.notify();
        }
    }

    pub(super) fn undo(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        self.step(Trail::back, window, cx);
    }

    pub(super) fn redo(&mut self, _: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        self.step(Trail::forward, window, cx);
    }

    fn step(
        &mut self,
        to: fn(&mut Trail) -> Option<Character>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The menus stay usable under a dialog, whose answer is about the character as it
        // is; the page of profiles hides the character.
        if window.has_active_dialog(cx) || self.editing_profile.is_some() {
            return;
        }
        let Some(character) = to(&mut self.trail) else {
            return;
        };
        self.character = Some(character);
        self.follow_profile(cx);
        self.show_names(window, cx);
        cx.notify();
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
        std::iter::once(&self.name)
            .chain(&self.knowledge_names)
            .chain(&self.contact_names)
            .any(|input| input.focus_handle(cx).is_focused(window))
    }

    /// Makes the name inputs show the character's names.
    pub(super) fn show_names(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = &self.character else {
            return;
        };
        show_text(&self.name, &c.name, window, cx);
        let knowledge = c.knowledge.iter().map(|k| k.name.as_str());
        let contacts = c.contacts.iter().map(|k| k.name.as_str());
        let knowledge = row_inputs(&self.knowledge_names, knowledge, KNOWLEDGE_NAME, window, cx);
        let contacts = row_inputs(&self.contact_names, contacts, CONTACT_NAME, window, cx);
        (self.knowledge_names, self.contact_names) = (knowledge, contacts);
    }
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
fn row_inputs<'a>(
    present: &[Entity<InputState>],
    names: impl Iterator<Item = &'a str>,
    list: RowList,
    window: &mut Window,
    cx: &mut Context<Persona>,
) -> Vec<Entity<InputState>> {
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
fn show_text(input: &Entity<InputState>, text: &str, window: &mut Window, cx: &mut App) {
    input.update(cx, |input, cx| {
        if input.value() != text {
            input.set_value(text.to_string(), window, cx);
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
        assert_eq!(trail.back(), None);
        trail.record(a.clone(), &a, None);
        assert_eq!(trail.back(), None);

        trail.record(a.clone(), &b, None);
        trail.record(b.clone(), &c, input);
        trail.record(c.clone(), &d, input);
        assert_eq!(trail.back(), Some(b.clone()));
        assert_eq!(trail.back(), Some(a.clone()));
        assert_eq!(trail.back(), None);
        assert_eq!(trail.forward(), Some(b.clone()));
        assert_eq!(trail.forward(), Some(d));

        // Typing on after an undo is a new step, and drops what was undone.
        assert_eq!(trail.back(), Some(b.clone()));
        trail.record(b.clone(), &c, input);
        assert_eq!(trail.forward(), None);
        assert_eq!(trail.back(), Some(b));
    }

    #[test]
    fn a_change_that_was_no_step_stays() {
        let mut trail = Trail::default();
        let [a, b, followed, c] = ["A", "B", "F", "C"].map(named);
        trail.record(a, &b, None);
        trail.record(followed.clone(), &c, None);
        assert_eq!(trail.back(), Some(followed));
    }
}
