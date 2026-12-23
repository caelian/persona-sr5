use super::*;
use gpui::{AnyWindowHandle, ClipboardItem, Global};
use persona_sr5_mcp::{Call, Docked, Listener, listen, new_token};
use serde::{Deserialize, Serialize};

/// Always the same, so that agents have to be told only once. Below what systems hand out
/// by themselves.
const PORT: u16 = 21515;

/// Whether agents may work in the app, and the secret that lets them in.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub(super) struct AgentAccess {
    pub(super) on: bool,
    pub(super) token: String,
}

/// The server for agents and the windows it reaches.
pub(super) struct Agents {
    base: SharedRules,
    windows: Vec<(u32, AnyWindowHandle, WeakEntity<Persona>)>,
    /// The number given out last: none is used twice.
    last: u32,
    /// With the token it takes.
    listening: Option<(Listener, String)>,
    /// Why it isn't listening though it should.
    problem: Option<String>,
}

impl Global for Agents {}

impl Agents {
    pub(super) fn new(base: SharedRules) -> Self {
        Agents {
            base,
            windows: Vec::new(),
            last: 0,
            listening: None,
            problem: None,
        }
    }

    /// The number agents know the window by.
    pub(super) fn add_window(&mut self, window: AnyWindowHandle, view: WeakEntity<Persona>) -> u32 {
        self.windows.retain(|(_, _, view)| view.upgrade().is_some());
        self.last += 1;
        self.windows.push((self.last, window, view));
        self.last
    }

    pub(super) fn listening(&self) -> bool {
        self.listening.is_some()
    }

    pub(super) fn problem(&self) -> Option<&String> {
        self.problem.as_ref()
    }
}

/// Starts or stops the server, as the settings say. Nothing of it exists while it is off.
pub(super) fn apply_agents(cx: &mut App) {
    let access = cx.global::<Settings>().agents.clone();
    let wanted = Some(access.token).filter(|token| access.on && !token.is_empty());
    let agents = cx.global_mut::<Agents>();
    if wanted.is_some() && agents.listening.as_ref().map(|(_, token)| token) == wanted.as_ref() {
        return;
    }
    // Before the new one, which needs the port.
    agents.listening = None;
    agents.problem = None;
    let (Some(token), Ok(base)) = (wanted, agents.base.clone()) else {
        return;
    };
    match listen(PORT, &token) {
        Ok((listener, mut calls)) => {
            agents.listening = Some((listener, token));
            cx.spawn(async move |cx| {
                while let Some(call) = calls.recv().await {
                    cx.update(|cx| run(call, &base, cx));
                }
            })
            .detach();
        }
        Err(e) => {
            agents.problem = Some(match e.kind() {
                std::io::ErrorKind::AddrInUse => format!(
                    "Agents can't reach this Persona: port {PORT} is taken, probably by \
                     another one that is running."
                ),
                _ => format!("Agents can't reach Persona: {e}"),
            })
        }
    }
}

/// The saved access where it is not the one in use: another running copy of the app may have
/// switched agents off or made a new token.
fn changed_elsewhere(
    saved: Result<Option<Settings>, String>,
    used: &AgentAccess,
) -> Option<AgentAccess> {
    let saved = saved.ok()??.agents;
    (saved != *used).then_some(saved)
}

/// Runs an agent's call on the characters in the windows.
fn run(call: Call, base: &Arc<Rules>, cx: &mut App) {
    let used = &cx.global::<Settings>().agents;
    if let Some(access) = changed_elsewhere(read_settings(), used) {
        cx.global_mut::<Settings>().agents = access;
        // Takes the caller's connection with it: whoever is still let in has to call again.
        apply_agents(cx);
        return;
    }
    let windows = cx.global::<Agents>().windows.clone();
    let mut docked = Vec::new();
    for (number, window, view) in &windows {
        let read = |this: &mut Persona, window: &mut Window, cx: &mut App| {
            Some(Docked {
                handle: *number,
                character: this.character.clone()?,
                file: this.path.clone(),
                unsaved: this.unsaved(),
                busy: this.busy_for_agents(window, cx),
            })
        };
        // A window that is gone has nothing.
        let read = window.update(cx, |_, window, cx| {
            view.update(cx, |this, cx| read(this, window, cx)).ok()
        });
        docked.extend(read.ok().flatten().flatten());
    }
    for (number, after) in call.run(base, Profiles::load, docked) {
        let Some((_, window, view)) = windows.iter().find(|(other, ..)| *other == number) else {
            continue;
        };
        window
            .update(cx, |_, window, cx| {
                view.update(cx, |this, cx| this.agent_edit(after, window, cx))
            })
            .ok();
    }
}

impl Persona {
    /// What in the window is about the character as it is, so that nothing else may change
    /// it: the answer to a dialog, or a menu's rows.
    fn busy_for_agents(&self, window: &mut Window, cx: &mut App) -> Option<&'static str> {
        self.busy(window, cx).or_else(|| {
            GlobalState::is_in_deferred_context(cx).then_some("a menu or a list is open")
        })
    }

    /// Takes over the character an agent's call left, as one step to undo.
    fn agent_edit(&mut self, after: Character, window: &mut Window, cx: &mut Context<Self>) {
        let Some(before) = self.character.clone().filter(|before| *before != after) else {
            return;
        };
        self.edit(cx, |c| *c = after);
        self.show_names(window, cx);
        self.replay(window, cx);
        let (Ok(rules), Some(after)) = (&self.rules, &self.character) else {
            return;
        };
        let lost = losses(rules, &before, after);
        if !lost.is_empty() {
            let message = format!("An agent's edit removed:\n{}", lost.join("\n"));
            window.push_notification(Notification::warning(message), cx);
        }
    }

    /// Dialog that lets agents in, and tells how they get there.
    pub(super) fn agents_dialog(
        &mut self,
        _: &AiAgents,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The menus stay usable under a dialog.
        if window.has_active_dialog(cx) {
            return;
        }
        let entity = cx.entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let body = entity.update(cx, |_, cx| access_settings(cx));
            dialog.w(px(520.0)).title("AI agents").child(body)
        });
    }

    /// Lets agents in with a new token, or with the old one if `keep` is set and there is one.
    fn let_agents_in(&mut self, keep: bool, window: &mut Window, cx: &mut Context<Self>) {
        match new_token() {
            Ok(token) => self.change_settings(window, cx, |s| {
                s.agents.on = true;
                if !keep || s.agents.token.is_empty() {
                    s.agents.token = token;
                }
            }),
            Err(e) => {
                let message = format!("No token can be made: {e}");
                window.push_notification(Notification::error(message), cx)
            }
        }
    }
}

fn access_settings(cx: &mut Context<Persona>) -> Div {
    let access = cx.global::<Settings>().agents.clone();
    let agents = cx.global::<Agents>();
    let (listening, problem) = (agents.listening(), agents.problem.clone());
    let switch = toggle("agents-on".into(), access.on, cx, |this, window, cx, on| {
        if on {
            this.let_agents_in(true, window, cx);
        } else {
            this.change_settings(window, cx, |s| s.agents.on = false);
        }
        window.refresh();
    })
    .label("Let AI agents work in Persona");
    let about = "Agents on this computer can read and edit the characters you have open. \
                 You see each edit, can undo it, and only you save.";
    let body = div()
        .v_flex()
        .gap_3()
        .child(switch)
        .child(muted(about, cx).text_sm())
        .children(problem.map(|problem| div().text_color(cx.theme().danger).child(problem)));
    if !listening {
        return body;
    }
    let copy = add_button("copy-command", "Copy the command", cx, |_, window, cx| {
        let command = register_command(&cx.global::<Settings>().agents.token);
        cx.write_to_clipboard(ClipboardItem::new_string(command));
        window.push_notification(Notification::success("Copied"), cx);
    });
    let renew = add_button("new-token", "New token", cx, |this, window, cx| {
        this.let_agents_in(false, window, cx);
        window.refresh();
    });
    let once = "Run this command once to tell Claude Code how to get in. It contains a secret \
                token. For other agents, take the address and the header from it.";
    let locks_out = "Locks out everyone who has the old one.";
    let row = |button: Div, about: &'static str, cx: &App| {
        div()
            .h_flex()
            .gap_3()
            .child(cell(150.0).child(button))
            .child(muted(about, cx).flex_1().min_w_0().text_sm())
    };
    body.child(row(copy, once, cx))
        .child(row(renew, locks_out, cx))
}

fn register_command(token: &str) -> String {
    format!(
        "claude mcp add --transport http persona-app http://127.0.0.1:{PORT}/mcp \
         --header \"Authorization: Bearer {token}\""
    )
}

#[test]
fn access_follows_the_saved_settings() {
    let [on, off, renewed] = [(true, "a"), (false, "a"), (true, "b")].map(|(on, token)| {
        let token = token.into();
        AgentAccess { on, token }
    });
    let saved = |agents: &AgentAccess| {
        let agents = agents.clone();
        Ok(Some(Settings {
            agents,
            ..Settings::default()
        }))
    };
    assert_eq!(changed_elsewhere(saved(&on), &on), None);
    assert_eq!(changed_elsewhere(saved(&off), &on), Some(off));
    assert_eq!(changed_elsewhere(saved(&renewed), &on), Some(renewed));
    // Nothing is known then.
    assert_eq!(changed_elsewhere(Ok(None), &on), None);
    assert_eq!(changed_elsewhere(Err("broken".into()), &on), None);
}
