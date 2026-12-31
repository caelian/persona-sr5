use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf, absolute};
use std::sync::Arc;

use persona_sr5_core::character::{
    self, AttackValues, Bonus, BonusKind, Character, DeviceDefense, DicePool, Essence, GUNNERY,
    GearPick, Habit, Initiative, KnowledgeKind, KnowledgePick, NATURAL, QualityPick, SimMode,
    SkillKey, ToxinValues, Unarmed, VirtualReality,
};
use persona_sr5_core::described::{quality_label, quality_texts};
use persona_sr5_core::edit::{attribute_range, attribute_start, losses, new_character};
use persona_sr5_core::files::replace_file;
use persona_sr5_core::names::{
    base_text, bonus_condition, bonus_source, by_name, display_name, feature_names, focus_text,
    form_label, fund_text, gear_detail, gear_label, habit_name, initiative_text, item_label,
    knowledge_soft_name, lifestyle_label, limb_tests, notes, picked_name, power_label,
    rule_changes, skill_label, source_label, sum_text, test_name,
};
use persona_sr5_core::profiles::Profiles;
use persona_sr5_core::rules::{
    Attribute, Dependency, Duration, LifestyleCategory, Limit, MatrixAttribute, RUN_FASTER, Rules,
    Speed, Sprite, Stat, Test, Weapon,
};
use persona_sr5_core::wording::changes_in_words;
use serde_json::{Map, Value, json};

use crate::edits::{self, Edit};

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
    file: Option<File>,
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

struct File {
    path: PathBuf,
    /// What it had when it was read or written here.
    text: String,
}

const SPECIAL: [Attribute; 2] = [Attribute::Magic, Attribute::Resonance];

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
                file: docked.file.map(|path| File {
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
        file: Option<File>,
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
            if std::fs::read(&path).map_err(failed)? != known.text.as_bytes() {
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
        open.file = Some(File { path, text });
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

/// A test's dice, what they are made of and what their total leaves out.
fn pool_value(rules: &Rules, pool: &DicePool) -> Value {
    pool_beside(rules, pool, &[])
}

/// The same without what the values beside it have already, see `Bonus::is_counted`.
fn pool_beside(rules: &Rules, pool: &DicePool, counted: &[BonusKind]) -> Value {
    let in_total = pool.bonuses.iter().filter(|b| b.in_total());
    let mut value = made_of(rules, json!(pool.total()), sum_text(&pool.base), in_total);
    if let Some(sum) = pool.below_zero() {
        // What adds dice makes up for that first; Push the Limit adds to 0.
        value["below-zero"] = json!(sum);
    }
    let left_out = pool.bonuses.iter().filter(|b| !b.is_counted(counted));
    let left_out: Vec<_> = left_out.map(|b| bonus_value(rules, b)).collect();
    if !left_out.is_empty() {
        value["not-in-total"] = json!(left_out);
    }
    value
}

/// A value other than dice, what it is made of beside it.
fn explained(rules: &Rules, value: &character::Value) -> Value {
    explained_as(rules, json!(value.total()), value)
}

/// The same with the total written differently.
fn explained_as(rules: &Rules, total: Value, value: &character::Value) -> Value {
    made_of(rules, total, base_text(&value.base), &value.bonuses)
}

/// The ways into VR, with the dice they add under the name `dice`.
fn sim_modes(rules: &Rules, c: &Character, vr: &VirtualReality, dice: &str) -> Vec<Value> {
    let modes = vr.modes.iter();
    let modes = modes.map(|mode| sim_mode(rules, c, *mode, &vr.initiative, dice));
    modes.collect()
}

fn sim_mode(
    rules: &Rules,
    c: &Character,
    mode: SimMode,
    initiative: &character::Value,
    dice: &str,
) -> Value {
    let total = json!(initiative_text(&c.sim_initiative(rules, mode, initiative)));
    json!({
        "mode": mode,
        "initiative": explained_as(rules, total, initiative),
        dice: mode.action_dice(),
    })
}

/// A total with its base, if it has one, and the bonuses it includes.
fn made_of<'a>(
    rules: &Rules,
    total: Value,
    base: String,
    bonuses: impl IntoIterator<Item = &'a Bonus<'a>>,
) -> Value {
    let mut value = json!({ "total": total });
    if !base.is_empty() {
        value["base"] = json!(base);
    }
    let bonuses = bonuses.into_iter();
    let bonuses = bonuses.map(|b| json!({ "by": b.by, "from": bonus_source(rules, b) }));
    let bonuses: Vec<_> = bonuses.collect();
    if !bonuses.is_empty() {
        value["in-total"] = json!(bonuses);
    }
    value
}

/// The derived values, those the app explains with what they are made of.
fn derived(rules: &Rules, c: &Character) -> Value {
    let d = c.derived(rules);
    let mut values = json!(d);
    values["initiative"] = json!(initiative_text(&d.initiative));
    values["astral-initiative"] = json!(d.astral_initiative.as_ref().map(initiative_text));
    let made_of = [
        ("initiative", c.initiative(rules)),
        ("physical-limit", c.limit(rules, Limit::Physical)),
        ("mental-limit", c.limit(rules, Limit::Mental)),
        ("social-limit", c.limit(rules, Limit::Social)),
        ("unlisted-limits", c.other_limits(rules)),
        ("physical-monitor", c.monitor(rules, Attribute::Body)),
        ("stun-monitor", c.monitor(rules, Attribute::Willpower)),
        ("overflow", c.overflow(rules)),
        ("armor", c.armor(rules)),
        (
            "hardened-mystic-armor",
            c.stat_value(rules, Stat::HardenedMysticArmor),
        ),
        ("reach", c.stat_value(rules, Stat::Reach)),
        (
            "biofeedback-filtering",
            c.stat_value(rules, Stat::BiofeedbackFiltering),
        ),
        (
            "wound-boxes-shared",
            c.stat_value(rules, Stat::WoundBoxesShared),
        ),
        ("street-cred", c.street_cred()),
        ("notoriety", c.notoriety(rules)),
        ("public-awareness", c.public_awareness(rules)),
    ];
    for (key, value) in made_of {
        values[key] = explained_as(rules, values[key].take(), &value);
    }
    values
}

fn bonus_value(rules: &Rules, bonus: &Bonus) -> Value {
    let mut value = json!({
        "by": bonus.by,
        "to": bonus.kind,
        "from": bonus_source(rules, bonus),
    });
    // Without one it always applies.
    if let Some(when) = bonus_condition(rules, bonus) {
        value["when"] = json!(when);
    }
    value
}

fn device_defense(rules: &Rules, defense: &DeviceDefense) -> Value {
    json!({
        "device-rating": defense.device_rating,
        "matrix-monitor": defense.monitor(),
        "firewall": defense.firewall,
        "firewall-to-defend": defense.defense_firewall,
        // By the attribute the test names.
        "dice-to-defend": BTreeMap::from(defense.defense),
        "matrix-damage-resistance": pool_value(rules, &defense.damage_resistance),
    })
}

/// What the Pilot of the vehicle or firing platform rolls when nobody controls it.
fn autopilot(rules: &Rules, c: &Character, pick: &GearPick) -> Option<Value> {
    let auto = c.autopilot(rules, pick)?;
    let slots = pick.program_slots(rules);
    let tests = auto.tests.iter();
    let tests = tests.map(|t| {
        json!({
            "test": t.kind.test(),
            "dice": t.dice,
            // Without one the books have no rule: the dice are Persona's reading.
            "autosoft": t.trained,
        })
    });
    Some(json!({
        "initiative": auto.initiative.map(|(base, dice)| initiative_text(&Initiative { base, dice })),
        // Autosofts too.
        "programs-running": slots.map(|(used, _)| used),
        "programs-max": slots.map(|(_, max)| max),
        "programs-of-console": auto.shared,
        "matrix": auto.matrix.map(|matrix| {
            let attributes = MatrixAttribute::ALL.into_iter().zip(matrix.attributes);
            json!({
                "attributes": attributes.collect::<BTreeMap<_, _>>(),
                "defense": device_defense(rules, &matrix.defense),
                "trace-icon-defense": matrix.trace_defense,
            })
        }),
        "tests": tests.collect::<Vec<_>>(),
    }))
}

/// An item and its parts, these in the order of their places.
fn item_value(rules: &Rules, place: &[usize], pick: &GearPick) -> Value {
    let detail = gear_detail(rules, pick).filter(|_| pick.names_detail(rules));
    let built_in = pick
        .built_in(rules)
        .map(|part| json!({ "item": display_name(rules, "gear", part.id), "rating": part.rating }));
    let parts = pick.with.iter().enumerate();
    let parts = parts.map(|(i, part)| item_value(rules, &[place, &[i]].concat(), part));
    json!({
        "place": place,
        "item": gear_label(rules, pick),
        "detail": detail,
        "rating": pick.rating,
        // Those in packs counted one by one; of a part, how many are in one of its host.
        "amount": pick.amount(rules),
        "used-up": pick.gear(rules).is_some_and(|g| g.used_up),
        "built-in": built_in.collect::<Vec<_>>(),
        "parts": parts.collect::<Vec<_>>(),
    })
}

/// What the picks lead to.
fn toxin(rules: &Rules, values: &ToxinValues) -> Value {
    let effects = feature_names(rules, &values.gear.features);
    json!({
        "toxin": values.gear.id,
        "power": values.power,
        "penetration": values.toxin.penetration,
        "damage": values.damage().map(|d| d.to_string()),
        "speed": speed(values.toxin.speed),
        "effects": effects.collect::<Vec<_>>(),
    })
}

fn speed(speed: Speed) -> Value {
    match speed {
        Speed::Turns(turns) => json!({ "combat-turns": turns }),
        Speed::Minutes { minutes } => json!({ "minutes": minutes }),
    }
}

fn drug(rules: &Rules, c: &Character, pick: &GearPick) -> Option<Value> {
    let gear = pick.gear(rules)?;
    let drug = gear.drug.as_ref()?;
    let effects = feature_names(rules, &gear.features);
    Some(json!({
        "drug": pick.id,
        "taken": pick.taken,
        "speed": speed(drug.speed),
        "duration": match drug.duration {
            Duration::Hours(most) => {
                let body = c.attribute(rules, Attribute::Body);
                format!("{} h", Duration::hours_left(most, body))
            }
            Duration::TensOfMinutes => "10 × 1D6 min".to_owned(),
            Duration::Days(days) => format!("{days} days"),
        },
        "stun-damage-afterwards": drug.crash,
        "effects": effects.collect::<Vec<_>>(),
        "raises-no-reaction-beside": c.drug_outdone_by(rules, pick).map(|p| &p.id),
        "overdose-by-another-dose": c.second_dose(rules, pick).map(|n| format!("{n}S")),
        "overdose": c.overdose(rules, pick).map(|(others, damage)| {
            let others: Vec<_> = others.iter().map(|p| &p.id).collect();
            json!({ "while-on": others, "damage": format!("{damage}S") })
        }),
    }))
}

/// An addiction or what may become one, with the dice of its tests.
fn habit(rules: &Rules, c: &Character, habit: &Habit) -> Value {
    let dice = |pools: Vec<(Dependency, DicePool)>| {
        let pools = pools.into_iter();
        let pools =
            pools.map(|(kind, pool)| json!({ "kind": kind, "dice": pool_value(rules, &pool) }));
        pools.collect::<Vec<_>>()
    };
    json!({
        "to": habit.of,
        // Absent without the quality: only a risk.
        "addicted": habit.pick.map(|pick| &pick.parts),
        "kind": habit.kind,
        "rating": habit.rating,
        "threshold": habit.threshold,
        "test-after-weeks-in-a-row": habit.weeks(),
        "addiction-tests": dice(c.addiction_pools(rules, habit)),
        "withdrawal-tests": habit.pick.map(|_| dice(c.withdrawal_pools(rules, habit))),
    })
}

/// What is looked up by its name is in the order of the names, unlike in the document.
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
        c.skill_details(rules, skill)
            .into_iter()
            .filter_map(|detail| {
                let key = SkillKey::Active(&skill.id, detail.as_ref());
                let rating = c.rating_of(rules, key);
                let pool = c.dice_pool(rules, &skill.id, detail.as_ref())?;
                (rating > 0 || pool.skillsoft().is_some()).then(|| {
                    let name = skill_label(rules, &skill.id, detail.as_ref());
                    let value = json!({
                        "skill": name,
                        "rating": rating,
                        "software/activesoft": pool.skillsoft(),
                        "dice": pool_value(rules, &pool),
                    });
                    (name, value)
                })
            })
    });
    let skills = by_name(skills, |(name, _)| name.clone());
    let skills = skills.into_iter().map(|(_, value)| value);
    let advanced = c.rules.allows(RUN_FASTER);
    let lifestyles = c.lifestyles.iter().zip(c.lifestyle_costs(rules));
    let lifestyles = lifestyles.map(|(pick, cost)| {
        let mut home = json!({
            "lifestyle": lifestyle_label(rules, pick),
            "nuyen-a-month": cost.month,
            "nuyen-in-all": cost.total,
        });
        if advanced {
            let points = c.lifestyle_points(rules, pick);
            let levels = LifestyleCategory::ALL.map(|category| {
                let level = pick.level(rules, category);
                (
                    category,
                    json!({
                        "level": level.level,
                        "maximum": level.max,
                    }),
                )
            });
            let fatigue = c.fatigue(rules, pick);
            let response = pick.response_time(rules);
            home["levels"] = json!(BTreeMap::from(levels));
            if pick.comforts_change != 0 {
                let now = pick.level_now(rules, LifestyleCategory::Comforts);
                home["comforts-this-month"] = json!(now);
            }
            home["points-spent"] = json!(points.spent);
            home["points-available"] = json!(points.available);
            home["fatigue-stun-damage"] = json!(fatigue.damage);
            home["fatigue-more-from-allergies"] = json!(fatigue.from_allergies());
            home["zone"] = json!(response.zone);
            home["response-time"] = json!(response.in_words());
        }
        home
    });
    let upkeep = c.upkeep(rules);
    let upkeep: u32 = upkeep.iter().map(|(_, cost)| cost).sum();
    let upkeep = upkeep.saturating_add(c.group_dues(rules));
    // For tests with them in place of the body's, on which the `dice` of skills are based.
    let limbs = limb_tests(rules, c).into_iter();
    let limbs = limbs.map(|(name, test)| {
        json!({
            "limb": name,
            "strength": test.values[0],
            "strength-dice-change": test.dice[0],
            "agility": test.values[1],
            "agility-dice-change": test.dice[1],
        })
    });
    let attack_dice = |attack: &AttackValues| {
        let pool = attack.pool.as_ref();
        pool.map(|pool| pool_beside(rules, pool, AttackValues::COUNTED))
    };
    // Its place, as several may be called the same.
    let item = |pick: &GearPick| c.gear.iter().position(|p| std::ptr::eq(p, pick));
    let weapons = by_name(c.weapons(rules), |(pick, ..)| item_label(rules, pick));
    let weapons = weapons.into_iter().flat_map(|(pick, gear, host)| {
        gear.weapons.iter().map(move |weapon| {
            let attack = c.attack(rules, pick, host, weapon);
            let range = attack.range;
            let carrier = c.carrier(rules, pick, host);
            let by_hand = c.attack_by_hand(rules, pick, host, weapon);
            let by_itself = c.attack_by_itself(rules, pick, host, weapon);
            let by_itself = by_itself.map(|a| {
                json!({
                    "dice": attack_dice(&a),
                    "accuracy-bonus": a.accuracy + i32::from(a.aim),
                    "limit-with-sensor-targeting": a.mounted.and_then(|m| m.sensor),
                    "recoil-compensation": a.recoil.map(|[plain, _]| plain),
                })
            });
            let platforms = pick.with.iter();
            let platform = platforms.filter_map(|p| autopilot(rules, c, p)).next();
            let mounted = attack.mounted;
            json!({
                "weapon": gear_label(rules, pick),
                "vehicle": carrier.map(|v| gear_label(rules, v)),
                "vehicle-item": carrier.and_then(item),
                "skill": mounted.map_or(&*weapon.skill, |_| GUNNERY),
                "skill-detail": attack.detail,
                "dice-by-hand": by_hand.and_then(|a| a.pool).map(|pool| pool_value(rules, &pool)),
                "by-itself": by_itself,
                "firing-platform": platform,
                "limit-with-sensor-targeting": mounted.and_then(|m| m.sensor),
                "limit-at-most-by-remote-control": mounted.and_then(|m| m.remote),
                "limit-bonus-jumped-in": mounted.map(|m| m.jumped_in),
                "dice": attack_dice(&attack),
                "strength": mounted.is_none().then_some(attack.strength),
                "accuracy-bonus": attack.accuracy,
                "accuracy-aimed-bonus": attack.accuracy + i32::from(attack.aim),
                "recoil-compensation": attack.recoil.map(|[plain, _]| plain),
                "recoil-compensation-deployed": attack.recoil.map(|[_, full]| full),
                "accuracy-burst-bonus": attack.burst_accuracy,
                "damage": attack.dealt().map(|d| d.to_string()),
                "toxin": attack.toxin.map(|t| toxin(rules, &t)),
                "ap": attack.ap,
                "reach": attack.reach,
                "rounds": weapon.ammo.iter().map(|m| pick.capacity_of(m.rounds)).collect::<Vec<_>>(),
                "special-modifications": pick.modifications,
                "concealability": pick.concealability(rules),
                "concealability-compact": pick.concealability_compact(rules),
                "minimum-range": range.map(|r| r.from),
                "ranges": range.map(|r| r.to),
                "loaded": attack.loaded.map(|a| gear_label(rules, a)),
            })
        })
    });
    let picks = by_name(c.gear.iter().flat_map(GearPick::all), |p| {
        item_label(rules, p)
    });
    let drugs = picks.iter().filter_map(|p| drug(rules, c, p));
    let toxins = picks.iter();
    let toxins = toxins.filter(|p| p.gear(rules).is_some_and(|g| g.toxin.is_some()));
    let toxins = toxins.filter_map(|p| c.toxin(rules, p));
    let toxins = toxins.map(|t| toxin(rules, &t));
    let unarmed = c.unarmed(rules).into_iter().map(|attack| {
        let mut value = json!(attack);
        let dice = |pool: DicePool| pool_beside(rules, &pool, Unarmed::COUNTED);
        value["dice"] = json!(attack.pool.map(dice));
        value
    });
    let itemless = |of: &str, id: &str, weapon: &Weapon, attack: AttackValues| {
        json!({
            of: id,
            "skill": weapon.skill,
            "skill-detail": attack.detail,
            "dice": attack_dice(&attack),
            "accuracy-bonus": attack.accuracy,
            "damage": attack.damage.map(|d| d.to_string()),
            "ap": attack.ap,
            "reach": attack.reach,
        })
    };
    let improvised = by_name(c.power_attacks(rules), |(p, ..)| power_label(rules, p));
    let improvised = improvised
        .into_iter()
        .map(|(p, w, attack)| itemless("power", &p.id, w, attack));
    let natural = by_name(c.natural_attacks(rules), |(q, ..)| {
        display_name(rules, "qualities", &q.id)
    });
    let natural = natural
        .into_iter()
        .map(|(q, w, attack)| itemless("quality", &q.id, w, attack));
    let vehicles = by_name(c.vehicles(rules), |(pick, _)| item_label(rules, pick));
    let vehicles = vehicles.into_iter().map(|(pick, vehicle)| {
        let pool = c.vehicle_pool(rules, pick);
        let mounts = pick.weapon_mounts(rules);
        json!({
            "item": item(pick),
            "vehicle": gear_label(rules, pick),
            "quantity": pick.quantity,
            "drone": vehicle.is_drone(),
            "rigger-interface": pick.is_rigged(rules),
            "skill": vehicle.skill,
            "dice": pool.as_ref().map(|pool| pool_value(rules, pool)),
            // Against attacks on it, with its Handling as the limit.
            "driver-defense": pool_value(rules, &c.driver_defense(rules, pick)),
            // More dice for that, not against ramming: an Interrupt Action, Initiative -10.
            "evasive-driving": c.evasive_driving(rules),
            "handling": vehicle.handling[0],
            "handling-off-road": vehicle.handling[1],
            "handling-limit": vehicle.handling.map(|n| c.gear_limit(rules, n)),
            "speed-limit": vehicle.speed.map(|n| c.gear_limit(rules, n)),
            "speed": vehicle.speed[0],
            "speed-off-road": vehicle.speed[1],
            "acceleration": vehicle.acceleration,
            "body": vehicle.body,
            "armor": vehicle.armor,
            "damage-resistance": vehicle.soak(),
            "monitor": vehicle.monitor(),
            "pilot": vehicle.pilot,
            "sensor": pick.sensor(rules),
            "seats": vehicle.seats,
            "weapon-mounts-used": mounts.map(|(used, _)| used),
            "weapon-mounts-max": mounts.map(|(_, max)| max),
            "slaved": pick.slaved,
            "by-itself": autopilot(rules, c, pick),
        })
    });
    let held = c.foci(rules);
    let foci = by_name(c.all_foci(rules), |(_, pick)| item_label(rules, pick));
    let foci = foci.into_iter().map(|(place, pick)| {
        json!({
            "place": place,
            "focus": gear_label(rules, pick),
            "force": pick.rating,
            "quantity": pick.quantity,
            "bonded": pick.bonded,
            // Only then does it do anything.
            "active": pick.bonded && c.in_use(pick),
            "does": focus_text(rules, pick),
        })
    });
    let foci = json!({
        "bonded": held.count,
        "bonded-max": held.magic,
        "force-bonded": held.force,
        "force-bonded-max": held.force_max,
        "force-active": held.active_force,
        // More than this in use risks an addiction.
        "force-active-safe": held.safe_force,
        "risks-addiction": c.risks_focus_addiction(rules),
        "foci": foci.collect::<Vec<_>>(),
    });
    // With `from` it comes with something else.
    let quality = |pick: &QualityPick, from: Option<String>| {
        let name = quality_label(rules, pick);
        let value = json!({
            "quality": name,
            "id": pick.id,
            "from": from,
            "does": quality_texts(rules, pick),
            "mentor": c.mentor_texts(rules, pick),
        });
        (name, value)
    };
    let granted = c.granted_qualities(rules).into_iter();
    let granted = granted.map(|g| quality(&g.as_pick(), Some(source_label(rules, g.by))));
    let qualities = c.qualities.iter().map(|pick| quality(pick, None));
    let qualities = by_name(qualities.chain(granted), |(name, _)| name.clone());
    let qualities: Vec<_> = qualities.into_iter().map(|(_, value)| value).collect();
    let habits = by_name(c.habits(rules), |habit| habit_name(rules, habit.of));
    let console = c.console(rules).map(|console| {
        let sharing = console.sharing(rules);
        let slaves = c.slaves(rules, console);
        json!({
            "console": gear_label(rules, console),
            "autosofts-shared": sharing.map(|(used, _)| used),
            "autosofts-max": sharing.map(|(_, max)| max),
            "noise-reduction-left": sharing.map(|(used, max)| max.saturating_sub(used)),
            "slaves": slaves.map(|(used, _)| used),
            "slaves-max": slaves.map(|(_, max)| max),
        })
    });
    let jumped_in = c.jumps_in(rules).then(|| {
        // Not in the `dice` of vehicles and their weapons.
        let dice = "vehicle-action-dice";
        let vr = c.virtual_reality(rules);
        // Null for an echo like a control rig without a port for the cable.
        let by_cable = c.jumped_in_by_cable(rules);
        let by_cable = by_cable.map(|value| sim_mode(rules, c, SimMode::HotSim, &value, dice));
        json!({
            "by-cable": by_cable,
            "over-the-matrix": vr.map_or(Vec::new(), |vr| sim_modes(rules, c, &vr, dice)),
        })
    });
    let matrix = c.persona(rules).map(|persona| {
        let total = |a| persona.attribute(rules, a).map(|value| explained(rules, &value));
        let attributes = MatrixAttribute::ALL.map(|a| (a, total(a)));
        let actions = rules.matrix_actions.iter().filter(|a| a.test.is_some());
        let actions = by_name(actions, |a| display_name(rules, "matrix-actions", &a.id));
        let actions = actions.into_iter().map(|action| {
            json!({
                "action": action.id,
                "notes": notes(rules, "matrix-actions", &action.id),
                "dice": c.matrix_pool(rules, &action.id).map(|pool| pool_beside(rules, &pool, &[BonusKind::Limit])),
                "limit": c.matrix_limit(rules, &action.id).map(|limit| explained(rules, &limit)),
            })
        });
        let device = persona.device.as_ref();
        let programs = device.and_then(|(_, pick)| pick.program_slots(rules));
        let dice = |test| pool_value(rules, &c.test_pool(rules, test));
        let agent = persona.agent(rules).map(|agent| {
            json!({ "dice": agent.dice, "initiative": initiative_text(&agent.initiative) })
        });
        let vr = c.virtual_reality(rules).map(|vr| {
            json!({
                // Its dice are not in the `dice` of the actions.
                "modes": sim_modes(rules, c, &vr, "matrix-action-dice"),
                "lacks-neural-interface": vr.lacks_neural_interface,
                "lacks-sim-module": vr.lacks_sim_module,
            })
        });
        json!({
            "virtual-reality": vr,
            "programs-running": programs.map(|(used, _)| used),
            "programs-max": programs.map(|(_, max)| max),
            "agent": agent,
            "matrix-damage-resistance": dice(Test::MatrixDamage),
            "biofeedback-resistance": dice(Test::BiofeedbackDamage),
            "trace-icon-defense": dice(Test::TraceDefense),
            "device": persona.device.as_ref().map(|(_, pick)| gear_label(rules, pick)),
            "place": persona.device.as_ref().map(|(place, _)| place),
            "device-rating": persona.device_rating,
            "matrix-monitor": persona.monitor(),
            "attributes": BTreeMap::from(attributes),
            "actions": actions.collect::<Vec<_>>(),
        })
    });
    // Without a `limit` it is the Level of the complex form or sprite.
    let resonance = c.living_persona(rules).map(|_| {
        let actions = by_name(&rules.resonance_actions, |a| {
            display_name(rules, "resonance-actions", &a.id)
        });
        let actions = actions.into_iter().filter_map(|action| {
            let test = action.test.as_ref()?;
            Some(json!({
                "action": action.id,
                "dice": c.resonance_pool(rules, &action.id).map(|pool| pool_value(rules, &pool)),
                "limit": test.limit.map(|limit| explained(rules, &c.limit(rules, limit))),
            }))
        });
        let forms = c.magic.iter().flat_map(|m| &m.complex_forms);
        let forms = by_name(forms, |form| form_label(rules, form));
        let forms = forms.into_iter().map(|form| {
            json!({
                "form": form.id,
                "matrix-attribute": form.matrix_attribute,
                "dice-to-thread": c.threading_pool(rules, &form.id).map(|pool| pool_value(rules, &pool)),
            })
        });
        let level = c.sprite_level(rules);
        let sprites = c.magic.iter().flat_map(|m| &m.sprites);
        let sprites = by_name(sprites, |pick| display_name(rules, "sprites", &pick.id));
        let sprites = sprites.into_iter().filter_map(|pick| {
            let sprite = pick.sprite(rules)?;
            let attributes = MatrixAttribute::ALL.map(|a| (a, sprite.attribute(a, level)));
            Some(json!({
                "sprite": pick.id,
                "level": level,
                "tasks": pick.tasks,
                "attributes": BTreeMap::from(attributes),
                "initiative": initiative_text(&sprite.initiative(level)),
                "monitor": Sprite::monitor(level),
                // For all its skills and powers.
                "dice": Sprite::dice(level),
                "skills": sprite.skills,
                "powers": sprite.powers,
            }))
        });
        json!({
            "actions": actions.collect::<Vec<_>>(),
            "complex-forms": forms.collect::<Vec<_>>(),
            "sprites": sprites.collect::<Vec<_>>(),
        })
    });
    let gear = by_name(c.gear.iter().enumerate(), |(_, pick)| {
        item_label(rules, pick)
    });
    let devices = gear.iter().filter_map(|&(i, pick)| {
        let defense = c.device_defense(rules, pick)?;
        Some(json!({
            "item": i,
            "device": gear_label(rules, pick),
            "slave-of": c.master(rules, pick).map(|master| gear_label(rules, master)),
            "defense": device_defense(rules, &defense),
        }))
    });
    let link = c.link(rules);
    let slaves = link.and_then(|link| c.slaves(rules, link));
    let network = json!({
        "master": link.map(|link| gear_label(rules, link)),
        "slaves": slaves.map(|(used, _)| used),
        "slaves-max": slaves.map(|(_, max)| max),
        "devices": devices.collect::<Vec<_>>(),
    });
    let load = c.skillsoft_load(rules);
    let softs = by_name(c.skillsoft_knowledge(rules), |p| {
        knowledge_soft_name(rules, p)
    });
    let softs = softs.into_iter().map(|p| {
        json!({
            "soft": gear_label(rules, p),
            "detail": gear_detail(rules, p),
            "rating": p.rating,
            "dice": c.knowledge_soft_pool(rules, p).map(|pool| pool_value(rules, &pool)),
        })
    });
    // A native language needs no test, so it has no dice.
    let known = |k: &&KnowledgePick| picked_name(rules, "knowledge-skills", &k.name);
    let knowledge = KnowledgeKind::ALL.into_iter().flat_map(|kind| {
        let of_kind = c.knowledge.iter().filter(move |k| k.kind == kind);
        by_name(of_kind, known)
    });
    let knowledge = knowledge.map(|k| {
        let pool = c.knowledge_pool(rules, k);
        json!({
            "skill": known(&k),
            "kind": k.kind,
            "native": k.native,
            "rating": k.rating,
            "dice": pool.as_ref().map(|pool| pool_value(rules, pool)),
        })
    });
    let mut tests = Character::COMBAT_TESTS.to_vec();
    tests.extend(c.drain_tests(rules));
    tests.extend(c.attribute_tests(rules));
    let tests = tests.into_iter().map(|test| {
        json!({
            "test": test_name(test),
            "threshold": c.test_threshold(rules, test),
            "limit": c.test_limit(rules, test),
            "dice": pool_value(rules, &c.test_pool(rules, test)),
        })
    });
    let situational = c.situational_dice(rules);
    let situational = situational.iter().map(|b| bonus_value(rules, b));
    json!({
        "skillsofts": {
            "ratings-running": load.map(|(used, _)| used),
            "ratings-max": load.map(|(_, max)| max),
            "knowledge": softs.collect::<Vec<_>>(),
        },
        "attributes": attributes.collect::<Vec<_>>(),
        "unarmed": unarmed.collect::<Vec<_>>(),
        "natural-weapons": natural.collect::<Vec<_>>(),
        "power-attacks": improvised.collect::<Vec<_>>(),
        "hidden-items": c.hiding(rules).map(|(by, items)| {
            json!({ "concealability": by, "items": items })
        }),
        "gear": gear.iter().map(|&(i, p)| item_value(rules, &[i], p)).collect::<Vec<_>>(),
        "weapons": weapons.collect::<Vec<_>>(),
        "toxins": toxins.collect::<Vec<_>>(),
        "drugs": drugs.collect::<Vec<_>>(),
        "addictions": habits.iter().map(|h| habit(rules, c, h)).collect::<Vec<_>>(),
        "vehicles": vehicles.collect::<Vec<_>>(),
        "qualities": qualities,
        "foci": foci,
        "rigger-console": console,
        "matrix": matrix,
        // Into a vehicle or drone with a rigger interface; null without a control rig or an echo
        // like one.
        "jumped-in": jumped_in,
        "resonance": resonance,
        "network": network,
        "cyberlimbs": limbs.collect::<Vec<_>>(),
        "lifestyles": lifestyles.collect::<Vec<_>>(),
        "other-upkeep-a-month": upkeep,
        "salary-a-month": c.salary(rules),
        "trust-fund-a-month": c.trust_fund(rules).map(|(fund, _)| fund_text(fund)),
        "drain-from-broken-strictures": c.stricture_drain(),
        "tests": tests.collect::<Vec<_>>(),
        "situational": situational.collect::<Vec<_>>(),
        "skills": skills.collect::<Vec<_>>(),
        "knowledge": knowledge.collect::<Vec<_>>(),
        "derived": derived(rules, c),
    })
}
