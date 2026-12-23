use std::collections::BTreeMap;
use std::path::{Path, PathBuf, absolute};
use std::sync::Arc;

use persona_sr5_core::character::{Character, NATURAL, SkillKey};
use persona_sr5_core::edit::{attribute_range, attribute_start, losses, new_character};
use persona_sr5_core::names::{rule_changes, skill_label};
use persona_sr5_core::profiles::Profiles;
use persona_sr5_core::rules::{Attribute, Rules};
use serde_json::{Map, Value, json};

use crate::edits::{self, Edit};

pub type ProfileSource = fn() -> Result<Profiles, String>;

/// The rules and the characters that are worked on.
pub struct Desk {
    /// The rules as written.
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
    played: Played,
    file: Option<File>,
    unsaved: bool,
}

/// The choices a character plays by, and the rules with them applied.
type Played = (BTreeMap<String, String>, Arc<Rules>);

struct File {
    path: PathBuf,
    /// What it had when it was read or written here.
    text: String,
}

const SPECIAL: [Attribute; 2] = [Attribute::Magic, Attribute::Resonance];

const NONE_OPEN: &str = "no character is open: use new_character or open_character";

impl Desk {
    pub fn new(rules: Rules, profiles: ProfileSource) -> Self {
        Desk {
            base: Arc::new(rules),
            profiles,
            open: BTreeMap::new(),
            last: 0,
        }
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

    /// The rules to look things up in, and the character that plays by them. As written
    /// while none is open.
    pub fn rules(&self, handle: Option<u32>) -> Result<(&Rules, Option<&Character>), String> {
        if handle.is_none() && self.open.is_empty() {
            return Ok((&self.base, None));
        }
        let open = &self.open[&self.pick(handle)?];
        Ok((&open.played.1, Some(&open.character)))
    }

    pub fn profiles(&self) -> Result<Profiles, String> {
        (self.profiles)().map_err(|e| format!("Persona's settings can't be read: {e}"))
    }

    /// The rules the character plays by; as written while its choices don't resolve,
    /// which is among its problems then.
    fn played_by(&self, c: &Character) -> Result<Played, String> {
        let choices = c.rule_choices(&self.base).unwrap_or_default();
        if choices.is_empty() {
            return Ok((choices, self.base.clone()));
        }
        let mut played = self.open.values().map(|open| &open.played);
        if let Some(same) = played.find(|played| played.0 == choices) {
            return Ok(same.clone());
        }
        let rules = self.base.with_choices(&choices).map_err(|errors| {
            let errors: Vec<_> = errors.iter().map(ToString::to_string).collect();
            errors.join("\n")
        })?;
        Ok((choices, Arc::new(rules)))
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
        character: Character,
        file: Option<File>,
        unsaved: bool,
    ) -> Result<Value, String> {
        let opened = Opened {
            played: self.played_by(&character)?,
            character,
            file,
            unsaved,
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
        let mut answer = self.put(again, character, Some(File { path, text }), unsaved)?;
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
        let (rules, c) = (&open.played.1, &open.character);
        let mut answer = state(rules, c);
        answer.insert("handle".into(), handle.into());
        answer.insert("character".into(), json!(c));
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
        dry_run: bool,
        edits: &[Edit],
    ) -> Result<Value, String> {
        // Broken settings stop only the edits that need them.
        let profiles = self.profiles();
        self.change(handle, dry_run, |rules, c| {
            edits::apply(rules, &profiles, c, edits)
        })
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
        let mut after = open.character.clone();
        change(&open.played.1, &mut after)?;
        let played = self.played_by(&after)?;
        let mut answer = state(&played.1, &after);
        let losses = losses(&played.1, &open.character, &after);
        answer.insert("losses".into(), json!(losses));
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
            if std::fs::read(&path).map_err(failed)? != known.text.as_bytes() {
                return Err(
                    "the file was changed since: open_character reads it again, overwrite \
                     replaces it"
                        .into(),
                );
            }
        }
        let text = open.character.to_toml().map_err(|e| e.to_string())?;
        std::fs::write(&path, &text).map_err(failed)?;
        let answer = json!({ "file": path });
        open.file = Some(File { path, text });
        open.unsaved = false;
        Ok(answer)
    }
}

/// Whether both paths lead to one file, however they are written.
fn same_file(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// What is wrong with the character and what it has left.
fn state(rules: &Rules, c: &Character) -> Map<String, Value> {
    let (karma, karma_budget) = c.karma_budget(rules);
    let (power_points, power_points_available) = c.power_points(rules);
    let free = c.free_of_karma(rules).into_iter();
    let free = free.map(|(name, free, used)| json!({ "name": name, "free": free, "used": used }));
    let budgets = json!({
        "karma": {
            "spent": karma,
            "available": karma_budget,
            "left": karma_budget - karma,
            "by-line": c.karma(rules),
        },
        "points": c.pools(rules),
        "free-of-karma": free.collect::<Vec<_>>(),
        "power-points": { "spent": power_points, "available": power_points_available },
        "nuyen": { "spent": c.nuyen_spent(rules), "available": c.nuyen(rules) },
        "essence-left": c.essence(rules).as_f64(),
    });
    Map::from_iter([
        ("problems".into(), json!(c.problems(rules))),
        ("budgets".into(), budgets),
    ])
}

/// What the picks lead to.
fn values(rules: &Rules, c: &Character) -> Value {
    let attributes = NATURAL.into_iter().chain(SPECIAL).filter_map(|a| {
        let range = attribute_range(rules, c, a, attribute_start(rules, c, a)?);
        let value = json!({
            "attribute": a,
            "natural": c.natural(rules, a),
            "augmented": c.attribute(rules, a),
            "min": range.start(),
            "max": range.end(),
        });
        Some(value)
    });
    let skills = rules.skills.iter().flat_map(|skill| {
        let picks = c.skills.iter().filter(|p| p.id == skill.id);
        let mut details: Vec<_> = picks.map(|p| p.detail.clone()).collect();
        if details.is_empty() {
            // Its group may have a rating.
            details.push(None);
        }
        details.into_iter().filter_map(|detail| {
            let key = SkillKey::Active(&skill.id, detail.as_deref());
            let rating = c.rating_of(rules, key);
            let dice = c.dice_pool(rules, &skill.id, detail.as_deref())?.total();
            (rating > 0).then(|| {
                let name = skill_label(rules, &skill.id, &detail);
                json!({ "skill": name, "rating": rating, "dice": dice })
            })
        })
    });
    json!({
        "attributes": attributes.collect::<Vec<_>>(),
        "skills": skills.collect::<Vec<_>>(),
        "derived": c.derived(rules),
    })
}
