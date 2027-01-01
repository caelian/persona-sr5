mod values;

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf, absolute};
use std::sync::Arc;

use persona_sr5_core::character::{Character, Essence};
use persona_sr5_core::edit::{losses, new_character};
use persona_sr5_core::files::{KnownFile, replace_file};
use persona_sr5_core::names::rule_changes;
use persona_sr5_core::profiles::Profiles;
use persona_sr5_core::rules::Rules;
use persona_sr5_core::wording::changes_in_words;
use serde_json::{Map, Value, json};

use crate::edits::{self, Edit};
use values::values;

pub type ProfileSource = fn() -> Result<Profiles, String>;

/// The rules and the characters that are worked on.
pub struct Desk {
    /// The usual rules.
    base: Arc<Rules>,
    /// Asked each time: the app may have changed them.
    profiles: ProfileSource,
    /// By handle.
    open: BTreeMap<u32, Opened>,
    /// The handle given out last: none is used twice.
    last: u32,
}

struct Opened {
    character: Character,
    /// The rules it plays by.
    played: Arc<Rules>,
    file: Option<KnownFile>,
    unsaved: bool,
    /// Why it can't be edited now.
    busy: Option<&'static str>,
}

/// A character that is open in the app.
pub struct Docked {
    /// Never used for another one.
    pub handle: u32,
    pub character: Character,
    pub file: Option<PathBuf>,
    pub unsaved: bool,
    /// What the window shows that an edit would pull the character away from under.
    pub busy: Option<&'static str>,
}

const NONE_OPEN: &str = "no character is open: one has to be created or opened first";

impl Desk {
    pub fn new(base: Arc<Rules>, profiles: ProfileSource) -> Self {
        Desk {
            base,
            profiles,
            open: BTreeMap::new(),
            last: 0,
        }
    }

    /// With the characters open in the app, for one call.
    pub fn docked(
        base: Arc<Rules>,
        profiles: ProfileSource,
        open: Vec<Docked>,
    ) -> Result<Self, String> {
        let mut desk = Desk::new(base, profiles);
        for docked in open {
            let opened = Opened {
                played: desk.played_by(&docked.character)?,
                character: docked.character,
                // Only the app writes it.
                file: docked.file.map(|path| KnownFile {
                    path,
                    text: String::new(),
                }),
                unsaved: docked.unsaved,
                busy: docked.busy,
            };
            desk.open.insert(docked.handle, opened);
        }
        Ok(desk)
    }

    /// The characters as they are now.
    pub fn into_characters(self) -> impl Iterator<Item = (u32, Character)> {
        let open = self.open.into_iter();
        open.map(|(handle, open)| (handle, open.character))
    }

    /// The character with this handle, or the only one there is.
    fn pick(&self, handle: Option<u32>) -> Result<u32, String> {
        let mut handles = self.open.keys();
        let problem = match (handle, handles.next(), handles.next()) {
            (_, None, _) => return Err(NONE_OPEN.into()),
            (None, Some(&only), None) => return Ok(only),
            (Some(handle), ..) if self.open.contains_key(&handle) => return Ok(handle),
            (Some(handle), ..) => format!("no open character has the handle {handle}"),
            (None, ..) => "several characters are open: give a handle".into(),
        };
        let open = self.open.iter();
        let open: Vec<_> = open
            .map(|(handle, open)| format!("{handle} = {:?}", open.character.name))
            .collect();
        Err(format!("{problem}; open are {}", open.join(", ")))
    }

    /// The rules to look things up in, and the character that plays by them. The usual
    /// while none is open.
    pub fn rules(&self, handle: Option<u32>) -> Result<(&Rules, Option<&Character>), String> {
        if handle.is_none() && self.open.is_empty() {
            return Ok((&self.base, None));
        }
        let open = &self.open[&self.pick(handle)?];
        Ok((&open.played, Some(&open.character)))
    }

    pub fn profiles(&self) -> Result<Profiles, String> {
        (self.profiles)().map_err(|e| format!("Persona's settings can't be read: {e}"))
    }

    /// The rules the character plays by; as usual while its choices don't resolve,
    /// which is among its problems then.
    fn played_by(&self, c: &Character) -> Result<Arc<Rules>, String> {
        let choices = c.rule_choices(&self.base).unwrap_or_default();
        self.base.playing(&choices).map_err(|errors| {
            let errors: Vec<_> = errors.iter().map(ToString::to_string).collect();
            errors.join("\n")
        })
    }

    /// Whether the character may go.
    fn check_saved(&self, handle: u32, discard: bool) -> Result<(), String> {
        if !discard && self.open[&handle].unsaved {
            return Err(format!(
                "character {handle} has unsaved changes: save_character first, or set \
                 discard_changes"
            ));
        }
        Ok(())
    }

    /// Opens the character, in place of the one with this handle.
    fn put(
        &mut self,
        handle: Option<u32>,
        mut character: Character,
        file: Option<KnownFile>,
        unsaved: bool,
    ) -> Result<Value, String> {
        let played = self.played_by(&character)?;
        character.settle_groups(&played);
        let opened = Opened {
            played,
            character,
            file,
            unsaved,
            busy: None,
        };
        let handle = handle.unwrap_or(self.last + 1);
        self.last = self.last.max(handle);
        self.open.insert(handle, opened);
        self.read(Some(handle))
    }

    pub fn start(&mut self, name: String, books: Vec<String>) -> Result<Value, String> {
        let profile = self.profiles()?.starting().cloned();
        let character = new_character(&self.base, profile);
        let mut character = character.ok_or("the rules have no human")?;
        character.name = name;
        for book in &books {
            character.rules.allow_book(book, true);
        }
        self.put(None, character, None, true)
    }

    /// A file that is open already is read again, under the same handle.
    pub fn open(&mut self, path: &Path, use_profile: bool, discard: bool) -> Result<Value, String> {
        let path = absolute(path).map_err(|e| e.to_string())?;
        let has_it = |open: &Opened| {
            open.file
                .as_ref()
                .is_some_and(|f| same_file(&f.path, &path))
        };
        let again = self.open.iter().find(|(_, open)| has_it(open));
        let again = again.map(|(&handle, _)| handle);
        if let Some(handle) = again {
            self.check_saved(handle, discard)?;
        }
        let failed = |e: String| format!("couldn't open {}: {e}", path.display());
        let text = std::fs::read_to_string(&path).map_err(|e| failed(e.to_string()))?;
        let mut character = Character::parse(&text).map_err(failed)?;
        character.update_choices(&self.base);
        let profile = match &character.rules.profile {
            Some(copy) => self.profiles()?.changed(copy).cloned(),
            None => None,
        };
        let followed = profile.and_then(|p| character.meet_profile(&self.base, p));
        let mut changes = Vec::new();
        let unsaved = followed.is_some();
        if let Some(rules) = followed {
            let using = Character {
                rules,
                ..character.clone()
            };
            if use_profile {
                character = using;
            } else {
                changes = rule_changes(&self.base, &character, &using);
            }
        }
        let mut answer = self.put(again, character, Some(KnownFile { path, text }), unsaved)?;
        if !changes.is_empty() {
            answer["profile-would-change"] = json!(changes);
        }
        Ok(answer)
    }

    pub fn close(&mut self, handle: Option<u32>, discard: bool) -> Result<Value, String> {
        let handle = self.pick(handle)?;
        self.check_saved(handle, discard)?;
        self.open.remove(&handle);
        Ok(json!({ "closed": handle }))
    }

    pub fn read(&self, handle: Option<u32>) -> Result<Value, String> {
        let handle = self.pick(handle)?;
        let open = &self.open[&handle];
        let (rules, c) = (&open.played, &open.character);
        let mut answer = state(rules, c);
        answer.insert("handle".into(), handle.into());
        answer.insert("revision".into(), revision(c).into());
        // Too long to read, and nothing an agent could see.
        answer.insert("character".into(), json!(c.without_portrait()));
        answer.insert("has-portrait".into(), c.portrait.is_some().into());
        answer.insert("file".into(), json!(open.file.as_ref().map(|f| &f.path)));
        answer.insert("unsaved".into(), open.unsaved.into());
        // They assume valid references.
        if c.check(rules).is_empty() {
            answer.insert("values".into(), values(rules, c));
        }
        Ok(answer.into())
    }

    pub fn edit(
        &mut self,
        handle: Option<u32>,
        revision: &str,
        dry_run: bool,
        edits: &[Edit],
    ) -> Result<Value, String> {
        self.check_revision(handle, revision)?;
        // Broken settings stop only the edits that need them.
        let profiles = self.profiles();
        self.change(handle, dry_run, |rules, c| {
            edits::apply(rules, &profiles, c, edits)
        })
    }

    pub fn replace(
        &mut self,
        handle: Option<u32>,
        revision: &str,
        dry_run: bool,
        mut character: Character,
    ) -> Result<Value, String> {
        self.check_revision(handle, revision)?;
        self.change(handle, dry_run, |rules, c| {
            if c.career.is_none() && character.career.is_some() {
                return Err("a career only starts with the edit start-career".into());
            }
            // The document an agent gets leaves it out.
            character.portrait.clone_from(&c.portrait);
            let before = std::mem::replace(c, character);
            c.settle(&before, rules);
            Ok(())
        })
    }

    /// Whether the character is still the one the agent has seen: the player may have edited
    /// it, or have started the app again, where the handle can be another character's.
    fn check_revision(&self, handle: Option<u32>, seen: &str) -> Result<(), String> {
        if revision(&self.open[&self.pick(handle)?].character) != seen {
            return Err(format!(
                "the character is not at revision {seen} (any more): read_character shows how \
                 it is now"
            ));
        }
        Ok(())
    }

    /// Changes the character, or with `dry_run` only says what would come of it.
    pub fn change(
        &mut self,
        handle: Option<u32>,
        dry_run: bool,
        change: impl FnOnce(&Rules, &mut Character) -> Result<(), String>,
    ) -> Result<Value, String> {
        let handle = self.pick(handle)?;
        let open = &self.open[&handle];
        if let Some(busy) = open.busy.filter(|_| !dry_run) {
            return Err(format!(
                "character {handle} can't be edited now, {busy}: try again once the player is \
                 done there"
            ));
        }
        let mut after = open.character.clone();
        change(&open.played, &mut after)?;
        let played = self.played_by(&after)?;
        after.settle_groups(&played);
        let mut answer = state(&played, &after);
        let changes = changes_in_words(&played, &open.character, &after);
        answer.insert("changes".into(), json!(changes));
        let losses = losses(&played, &open.character, &after);
        answer.insert("losses".into(), json!(losses));
        let now = if dry_run { &open.character } else { &after };
        answer.insert("handle".into(), handle.into());
        answer.insert("name".into(), json!(now.name));
        answer.insert("revision".into(), revision(now).into());
        if let Some(open) = self.open.get_mut(&handle).filter(|_| !dry_run) {
            open.unsaved |= open.character != after;
            open.character = after;
            open.played = played;
        }
        Ok(answer.into())
    }

    pub fn save(
        &mut self,
        handle: Option<u32>,
        path: Option<PathBuf>,
        overwrite: bool,
    ) -> Result<Value, String> {
        let handle = self.pick(handle)?;
        let open = self.open.get_mut(&handle).ok_or(NONE_OPEN)?;
        let own = open.file.as_ref();
        let path = match path {
            Some(path) => absolute(path).map_err(|e| e.to_string())?,
            None => own
                .map(|f| f.path.clone())
                .ok_or("the character has no file yet: give a path")?,
        };
        if path.extension().is_none_or(|e| e != "psr5") {
            return Err("the file name must end in .psr5".into());
        }
        let failed = |e: std::io::Error| format!("couldn't save {}: {e}", path.display());
        if !overwrite && path.try_exists().map_err(failed)? {
            let known = own.filter(|f| same_file(&f.path, &path));
            let known = known.ok_or("there is a file already: set overwrite to replace it")?;
            if known.changed().map_err(failed)? {
                return Err(
                    "the file was changed since: open_character reads it again, overwrite \
                     replaces it"
                        .into(),
                );
            }
        }
        let text = open.character.to_toml().map_err(|e| e.to_string())?;
        replace_file(&path, &text, false).map_err(failed)?;
        let answer = json!({ "file": path });
        open.file = Some(KnownFile { path, text });
        open.unsaved = false;
        Ok(answer)
    }
}

/// Whether both paths lead to one file, however they are written.
fn same_file(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// Tells one state of the character from another. As text: not every JSON reader keeps all
/// digits of a large number.
fn revision(c: &Character) -> String {
    let mut hasher = DefaultHasher::new();
    format!("{c:?}").hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// What is wrong with the character and what it has left.
fn state(rules: &Rules, c: &Character) -> Map<String, Value> {
    let (karma, karma_budget) = c.karma_budget(rules);
    let (power_points, power_points_available) = c.power_points(rules);
    let mut budgets = json!({
        "karma": {
            "spent": karma,
            "available": karma_budget,
            "left": karma_budget - karma,
        },
        "power-points": { "spent": power_points, "available": power_points_available },
        "nuyen": { "spent": c.nuyen_spent(rules), "available": c.nuyen(rules) },
        "essence-left": c.essence(rules).as_f64(),
    });
    let hole = c.essence_hole(rules);
    if hole > Essence::default() {
        // New implants use it up before they cost more.
        budgets["essence-hole"] = json!(hole);
    }
    let money = c.career.iter().flat_map(|career| career.currencies());
    let money = money.map(|(currency, left)| json!({ "currency": currency, "left": left }));
    let money: Vec<_> = money.collect();
    if !money.is_empty() {
        budgets["other-currencies"] = json!(money);
    }
    if c.career.is_none() {
        let free = c.free_of_karma(rules).into_iter();
        let free =
            free.map(|(name, free, used)| json!({ "name": name, "free": free, "used": used }));
        budgets["free-of-karma"] = free.collect();
        budgets["points"] = json!(c.pools(rules));
        budgets["karma"]["by-line"] = json!(c.karma(rules));
    }
    Map::from_iter([
        ("problems".into(), json!(c.problems(rules))),
        ("budgets".into(), budgets),
    ])
}
