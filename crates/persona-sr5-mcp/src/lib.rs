//! Persona's tools for AI agents, as an MCP server: look up the rules, then build and
//! check a character with the same edits the app makes.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use persona_sr5_core::character::Character;
use persona_sr5_core::rules::Rules;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

mod desk;
mod edits;
mod lookup;

use desk::Desk;
pub use desk::ProfileSource;
use edits::Edit;
use lookup::Search;

const INSTRUCTIONS: &str = "\
Persona builds Shadowrun 5 characters. They are open in memory; only save_character writes a \
file. Several can be open at once: new_character and open_character answer with a `handle`, \
and the other tools take it to know which one is meant. They need it only while several are \
open, but always give it when other agents share this server.

1. Ask the player what they want, then new_character or open_character. New characters \
follow the rule profile the player chose in the app; list_profiles shows all, set-profile \
switches.
2. Look things up before picking them: search_rules finds ids, show_rules has the values, \
requirements and book pages. Every id in a character comes from there. The category `build` \
has the priority table (`priority`), the creation limits (`creation`) and point-buy costs \
(`point-buy`).
3. Use edit_character for what it offers: it also adjusts what depends on the value and \
spends free points first. Set everything else (contacts, spells, play level, allowed books, \
rule options, details of picks) by sending the changed read_character document to \
replace_character.
4. Every change answers with the problems left, the budgets and the `losses`: what the \
character no longer has. dry_run shows the answer without the change. A finished character \
has no errors, and the player knows about the warnings.

Entries marked `unmodelled` have effects that Persona does not work out yet: tell the \
player. Persona does not see changes another program makes to an open file, and the app does \
not see yours.";

pub struct Server {
    desk: Mutex<Desk>,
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

fn json(value: Result<Value, String>) -> Answer {
    value.map(|v| v.to_string())
}

#[tool_router]
impl Server {
    pub fn new(rules: Rules, profiles: ProfileSource) -> Self {
        Server {
            desk: Mutex::new(Desk::new(rules, profiles)),
        }
    }

    fn desk(&self) -> MutexGuard<'_, Desk> {
        // The desk only changes once an edit has worked out.
        self.desk.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Finds entries of the rules by name or id: name, book page and whether the
    /// character's books allow it. Without a category it lists the categories.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    fn search_rules(&self, Parameters(search): Parameters<Search>) -> Answer {
        let desk = self.desk();
        let found = desk.rules(search.handle);
        json(found.and_then(|(rules, character)| lookup::search(rules, character, &search)))
    }

    /// Everything about entries of one category: values, effects, requirements, names and
    /// book pages.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    fn show_rules(&self, Parameters(show): Parameters<Show>) -> Answer {
        let desk = self.desk();
        let rules = desk.rules(show.handle);
        json(rules.and_then(|(rules, _)| lookup::show(rules, &show.category, &show.ids)))
    }

    /// The player's rule profiles, as set in the app: allowed books, rule options and the
    /// creation method new characters start with.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    fn list_profiles(&self) -> Answer {
        json(
            self.desk().profiles().map(
                |p| serde_json::json!({ "new-characters": p.new_characters, "profiles": p.list }),
            ),
        )
    }

    /// Opens a new mundane human under the profile the player set for new characters, by its
    /// creation method. It has no file yet.
    #[tool(annotations(destructive_hint = false, open_world_hint = false))]
    fn new_character(&self, Parameters(new): Parameters<New>) -> Answer {
        json(self.desk().start(new.name, new.books))
    }

    /// Opens a character file. `profile-would-change` lists what playing by its changed
    /// profile would change: ask the player, then open it again with use_profile and
    /// discard_changes if wanted. A file that is open already is read again and keeps its handle.
    #[tool(annotations(destructive_hint = false, open_world_hint = false))]
    fn open_character(&self, Parameters(open): Parameters<Open>) -> Answer {
        json(
            self.desk()
                .open(&open.path, open.use_profile, open.discard_changes),
        )
    }

    /// The character as a document, its problems and budgets, and the values it
    /// leads to: attributes with their range, dice pools, limits, condition monitors.
    #[tool(annotations(read_only_hint = true, open_world_hint = false))]
    fn read_character(&self, Parameters(read): Parameters<Read>) -> Answer {
        json(self.desk().read(read.handle))
    }

    /// Edits the character with what follows from each edit, like the app does.
    /// Answers with the problems, budgets and losses.
    #[tool(annotations(destructive_hint = false, open_world_hint = false))]
    fn edit_character(&self, Parameters(args): Parameters<EditArgs>) -> Answer {
        json(self.desk().edit(args.handle, args.dry_run, &args.edits))
    }

    /// Replaces the character with this whole document, exactly as given. What the
    /// document leaves out, the character no longer has. Answers like edit_character.
    #[tool(annotations(destructive_hint = false, open_world_hint = false))]
    fn replace_character(&self, Parameters(args): Parameters<Replace>) -> Answer {
        json(self.desk().change(args.handle, args.dry_run, |_, c| {
            *c = args.character;
            Ok(())
        }))
    }

    /// Writes the character to a .psr5 file.
    #[tool(annotations(destructive_hint = true, open_world_hint = false))]
    fn save_character(&self, Parameters(save): Parameters<Save>) -> Answer {
        json(self.desk().save(save.handle, save.path, save.overwrite))
    }

    /// Closes the character. Its file stays, its handle is not given out again.
    #[tool(annotations(destructive_hint = true, open_world_hint = false))]
    fn close_character(&self, Parameters(close): Parameters<Close>) -> Answer {
        json(self.desk().close(close.handle, close.discard_changes))
    }
}

#[tool_handler]
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(INSTRUCTIONS)
    }
}

#[cfg(test)]
mod tests;
