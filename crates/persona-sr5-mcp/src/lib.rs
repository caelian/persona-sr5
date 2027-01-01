//! Persona's tools for AI agents, as an MCP server: look up the rules, then build and
//! check a character with the same edits the app makes.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use persona_sr5_core::character::Character;
use persona_sr5_core::language::Language;
use persona_sr5_core::rules::Rules;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::oneshot;

mod desk;
mod edits;
mod http;
mod lookup;

use desk::Desk;
pub use desk::{Docked, ProfileSource};
use edits::Edit;
pub use http::{Listener, listen, new_token};
use lookup::Search;

const HEADLESS: &str = "\
Persona builds Shadowrun 5 characters. They are open in memory; only save_character writes a \
file. Several can be open at once: new_character and open_character answer with a `handle`, \
and the other tools take it to know which one is meant. They need it only while several are \
open, but always give it when other agents share this server.

1. Ask the player what they want, then new_character or open_character. New characters \
follow the rule profile the player chose in the app; list_profiles shows all, set-profile \
switches.";

const DOCKED: &str = "\
Persona builds Shadowrun 5 characters. You work on those the player has open in the app, \
who sees every change. Each has a `handle`, the number after # in its window's title bar: give it \
always, the player may open another window any time. A wrong one answers with what is open.

1. Ask the player what they want, then read_character. Only the player creates, opens, \
saves and closes characters, and can undo each of your calls. list_profiles shows the \
player's rule profiles, set-profile switches.";

/// What is the same wherever the characters are open.
const STEPS: &str = "\
2. Look things up before picking them: search_rules finds ids, show_rules has the values, \
requirements and book pages. Every id in a character comes from there. The category `build` \
has the priority table (`priority`), the creation limits (`creation`) and point-buy costs \
(`point-buy`).
3. Use edit_character: it has an edit for everything the player can change in the app, adjusts \
what depends on the value and spends free points first. replace_character is only for a whole \
document at once; it adjusts nothing but which skills of a point-buy character are a group.
4. Every change answers with the `changes` in words, the problems left, the budgets and the \
`losses`: what the character no longer has. dry_run shows the answer without the change. A \
finished character has no errors, and the player knows about the warnings.
5. The `revision` in an answer names the state the character is in. Give the last one you \
got with every change. It is refused when the character has changed since: read it again \
then, and see that it is still the one you mean.

Entries marked `unmodelled` have effects that Persona does not work out yet: tell the \
player. The `notes` in an entry's texts are rules that no value shows.";

const HEADLESS_END: &str = " Persona does not see changes another program makes to an open \
file, and the app does not see yours.";

type Job = Box<dyn FnOnce(&mut Desk) -> Result<Value, String> + Send>;

/// Does the work of a tool. A bug in one must neither leave the agent without an answer nor take
/// the unsaved characters with it.
fn guarded<T>(work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(work))
        .unwrap_or_else(|_| Err("Persona failed at this and changed nothing".into()))
}

/// A tool call for the characters open in the app.
pub struct Call {
    job: Job,
    answer: oneshot::Sender<Result<Value, String>>,
}

impl Call {
    /// Answers it from the characters that are open, and returns them as they are after it.
    pub fn run(
        self,
        base: &Arc<Rules>,
        profiles: ProfileSource,
        open: Vec<Docked>,
    ) -> Vec<(u32, Character)> {
        // Whoever asked has given up: nobody would hear what was changed.
        if self.answer.is_closed() {
            return Vec::new();
        }
        let work = || {
            let mut desk = Desk::docked(base.clone(), profiles, open)?;
            Ok(((self.job)(&mut desk), desk.into_characters().collect()))
        };
        // An agent goes by the English texts, whatever the player reads.
        let done = guarded(|| Language::English.during(work));
        let (result, characters) = done.unwrap_or_else(|e| (Err(e), Vec::new()));
        self.answer.send(result).ok();
        characters
    }
}

/// Where the characters are.
#[derive(Clone)]
enum Place {
    Here(Arc<Mutex<Desk>>),
    App(UnboundedSender<Call>),
}

#[derive(Clone)]
pub struct Server {
    place: Place,
    tools: ToolRouter<Self>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Show {
    /// Of the character whose rule options count. Not needed while only one is open.
    handle: Option<u32>,
    category: String,
    ids: Vec<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct New {
    name: String,
    /// Ids of the original books allowed besides Core and the profile's, from the category `books`.
    #[serde(default)]
    books: Vec<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Open {
    /// Full path of a .psr5 file.
    path: PathBuf,
    /// When the character's profile was changed since it was saved, play by the profile
    /// instead of keeping the character's rules.
    #[serde(default)]
    use_profile: bool,
    /// When the file is open already, drop its unsaved changes.
    #[serde(default)]
    discard_changes: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct EditArgs {
    /// Of the character. Not needed while only one is open.
    handle: Option<u32>,
    /// The `revision` the edits are for, from the last answer about the character.
    revision: String,
    /// Made in this order; when one fails, none is made.
    edits: Vec<Edit>,
    /// Only answer what would come of it.
    #[serde(default)]
    dry_run: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Replace {
    /// Of the character. Not needed while only one is open.
    handle: Option<u32>,
    /// The `revision` of the document this one is made from.
    revision: String,
    character: Character,
    /// Only answer what would come of it.
    #[serde(default)]
    dry_run: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Save {
    /// Of the character. Not needed while only one is open.
    handle: Option<u32>,
    /// Full path of a .psr5 file; absent for the file the character is from.
    path: Option<PathBuf>,
    /// Replace a file that is not the one opened or saved last, or was changed since.
    #[serde(default)]
    overwrite: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Read {
    /// Of the character. Not needed while only one is open.
    handle: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Close {
    /// Of the character. Not needed while only one is open.
    handle: Option<u32>,
    /// Drop its unsaved changes.
    #[serde(default)]
    discard_changes: bool,
}

/// JSON text, or why the tool did nothing.
type Answer = Result<String, String>;

impl Server {
    /// With characters of its own, from files.
    pub fn new(rules: Arc<Rules>, profiles: ProfileSource) -> Self {
        let desk = Mutex::new(Desk::new(rules, profiles));
        Server {
            place: Place::Here(Arc::new(desk)),
            tools: Self::character_tools() + Self::file_tools(),
        }
    }

    /// For the characters open in the app, which runs the `calls`.
    fn docked(calls: UnboundedSender<Call>) -> Self {
        Server {
            place: Place::App(calls),
            tools: Self::character_tools(),
        }
    }

    async fn at_desk(
        &self,
        job: impl FnOnce(&mut Desk) -> Result<Value, String> + Send + 'static,
    ) -> Answer {
        let result = match &self.place {
            // The desk only changes once an edit has worked out.
            Place::Here(desk) => {
                guarded(|| job(&mut desk.lock().unwrap_or_else(PoisonError::into_inner)))
            }
            Place::App(calls) => {
                let (answer, answered) = oneshot::channel();
                let job = Box::new(job);
                // Without the app the answer is dropped.
                calls.send(Call { job, answer }).ok();
                answered
                    .await
                    .unwrap_or_else(|_| Err("Persona was closed".into()))
            }
        };
        result.map(|v| v.to_string())
    }
}

#[tool_router(router = character_tools)]
impl Server {
    /// Finds entries of the rules by name or id: name, book page and whether the
    /// character's books allow it. Without a category it lists the categories.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    async fn search_rules(&self, Parameters(search): Parameters<Search>) -> Answer {
        self.at_desk(move |desk| {
            let (rules, character) = desk.rules(search.handle)?;
            lookup::search(rules, character, &search)
        })
        .await
    }

    /// Everything about entries of one category: values, effects, requirements, names and
    /// book pages.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    async fn show_rules(&self, Parameters(show): Parameters<Show>) -> Answer {
        self.at_desk(move |desk| {
            let (rules, _) = desk.rules(show.handle)?;
            lookup::show(rules, &show.category, &show.ids)
        })
        .await
    }

    /// The player's rule profiles, as set in the app: allowed books, rule options and the
    /// creation method new characters start with.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    async fn list_profiles(&self) -> Answer {
        self.at_desk(|desk| {
            let p = desk.profiles()?;
            Ok(serde_json::json!({ "new-characters": p.new_characters, "profiles": p.list }))
        })
        .await
    }

    /// The character as a document, its problems and budgets, and the values it
    /// leads to: attributes with their range, dice pools, limits, condition monitors.
    /// Pools, limits and other values have their `total`, worked out from their `base` and the
    /// bonuses `in-total` (D6 for Initiative, beside the one everybody has; 5D6 at most).
    /// A pool with more has it `not-in-total`: what depends on a situation or specialization
    /// (`when`; always without it), or changes something else than the dice (`to`,
    /// `opposed` = dice the opponent gets). `situational` belongs to no pool given here.
    /// The lists in `values` are sorted by name, languages before other knowledge. The places
    /// that edits ask for count in the lists of the document, or are given as `place` and `item`.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    async fn read_character(&self, Parameters(read): Parameters<Read>) -> Answer {
        self.at_desk(move |desk| desk.read(read.handle)).await
    }

    /// Edits the character with what follows from each edit, like the app does.
    /// Answers with the changes, problems, budgets and losses.
    #[tool(annotations(destructive_hint = false, open_world_hint = false))]
    async fn edit_character(&self, Parameters(args): Parameters<EditArgs>) -> Answer {
        self.at_desk(move |desk| desk.edit(args.handle, &args.revision, args.dry_run, &args.edits))
            .await
    }

    /// Replaces the character with this whole document, exactly as given. What the
    /// document leaves out, the character no longer has, but the portrait stays. Answers like edit_character.
    #[tool(annotations(destructive_hint = false, open_world_hint = false))]
    async fn replace_character(&self, Parameters(args): Parameters<Replace>) -> Answer {
        self.at_desk(move |desk| {
            desk.replace(args.handle, &args.revision, args.dry_run, args.character)
        })
        .await
    }
}

/// Not for the app, where characters are created, opened, saved and closed by the player.
#[tool_router(router = file_tools)]
impl Server {
    /// Opens a new mundane human under the profile the player set for new characters, by its
    /// creation method. It has no file yet.
    #[tool(annotations(destructive_hint = false, open_world_hint = false))]
    async fn new_character(&self, Parameters(new): Parameters<New>) -> Answer {
        self.at_desk(move |desk| desk.start(new.name, new.books))
            .await
    }

    /// Opens a character file. `profile-would-change` lists what playing by its changed
    /// profile would change: ask the player, then open it again with use_profile and
    /// discard_changes if wanted. A file that is open already is read again and keeps its handle.
    #[tool(annotations(destructive_hint = false, open_world_hint = false))]
    async fn open_character(&self, Parameters(open): Parameters<Open>) -> Answer {
        self.at_desk(move |desk| desk.open(&open.path, open.use_profile, open.discard_changes))
            .await
    }

    /// Writes the character to a .psr5 file.
    #[tool(annotations(destructive_hint = true, open_world_hint = false))]
    async fn save_character(&self, Parameters(save): Parameters<Save>) -> Answer {
        self.at_desk(move |desk| desk.save(save.handle, save.path, save.overwrite))
            .await
    }

    /// Closes the character. Its file stays, its handle is not given out again.
    #[tool(annotations(destructive_hint = true, open_world_hint = false))]
    async fn close_character(&self, Parameters(close): Parameters<Close>) -> Answer {
        self.at_desk(move |desk| desk.close(close.handle, close.discard_changes))
            .await
    }
}

#[tool_handler(router = self.tools)]
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        let (start, end) = match self.place {
            Place::Here(_) => (HEADLESS, HEADLESS_END),
            Place::App(_) => (DOCKED, ""),
        };
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(format!("{start}\n{STEPS}{end}"))
    }
}

#[cfg(test)]
mod tests;
