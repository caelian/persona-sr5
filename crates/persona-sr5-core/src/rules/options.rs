use std::collections::BTreeMap;
use std::sync::PoisonError;

use serde::Deserialize;
use toml::{Table, Value};

use super::*;

/// The choice id that stands for the rules as written.
pub(crate) const RAW: &str = "raw";

/// One disputed rule, from its own file in `options/`; choosing none keeps what the data says:
/// the rules as written, unless there is a `default`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleOption {
    #[serde(skip)]
    pub id: String,
    /// The id of what the data says where that isn't as written: [`RAW`] is a choice then.
    pub default: Option<String>,
    #[serde(rename = "choice")]
    pub choices: Vec<Choice>,
}

impl RuleOption {
    /// What is played by without a choice.
    pub fn usual(&self) -> &str {
        self.default.as_deref().unwrap_or(RAW)
    }

    /// All there is to choose, the usual one first.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        let raw = self.default.is_some().then_some(RAW);
        let others = self.choices.iter().map(|c| &*c.id).filter(|id| *id != RAW);
        std::iter::once(self.usual()).chain(raw).chain(others)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub id: String,
    #[serde(default, rename = "patch")]
    pub patches: Vec<Patch>,
}

/// Sets values in one data file entry, or in the whole file without `id`. A
/// dotted path segment reaching an array applies to every element with that key.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    pub file: String,
    pub id: Option<String>,
    pub set: BTreeMap<String, Value>,
}

/// A named selection of choices, from its own file in `rulesets/`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ruleset {
    #[serde(skip)]
    pub id: String,
    /// Option id -> choice id.
    pub choices: BTreeMap<String, String>,
}

/// The id of the entry that is the whole `file` in `dir`: `option/x` for `options/x.toml`,
/// but `priority` for `build/priority.toml`, which is no list of one kind.
pub(super) fn rule_id(dir: &str, file: &str) -> Option<String> {
    let name = file.strip_prefix(dir)?.strip_prefix('/')?;
    let name = name.strip_suffix(".toml")?;
    Some(match dir.strip_suffix('s') {
        Some(kind) => format!("{kind}/{name}"),
        None => name.to_owned(),
    })
}

/// The file an entry with this [`rule_id`] comes from.
fn rule_file(id: &str) -> String {
    format!("{}.toml", id.replacen('/', "s/", 1))
}

impl Rules {
    /// The rules to play by with `choices` (option id -> choice id). Everyone with the same
    /// choices shares one copy, which goes with its last user.
    pub fn playing(
        self: &Arc<Self>,
        choices: &BTreeMap<String, String>,
    ) -> Result<Arc<Rules>, Vec<LoadError>> {
        let mut choices = choices.clone();
        // Unknown ones stay, to be reported.
        choices.retain(|option, choice| !matches!(self.choice(option, choice), Ok(None)));
        if choices.is_empty() {
            return Ok(self.clone());
        }
        // A panic leaves the copies whole: one is added only once it is built.
        let mut copies = self.copies.lock().unwrap_or_else(PoisonError::into_inner);
        copies.retain(|_, copy| copy.strong_count() > 0);
        if let Some(copy) = copies.get(&choices).and_then(Weak::upgrade) {
            return Ok(copy);
        }
        let copy = Arc::new(self.with_choices(&choices)?);
        copies.insert(choices, Arc::downgrade(&copy));
        Ok(copy)
    }

    /// A copy of the rules with `choices` applied to the data.
    pub(crate) fn with_choices(
        &self,
        choices: &BTreeMap<String, String>,
    ) -> Result<Rules, Vec<LoadError>> {
        let mut patched: BTreeMap<String, String> = BTreeMap::new();
        let mut errors = Vec::new();
        for (option_id, choice_id) in choices {
            let choice = match self.choice(option_id, choice_id) {
                Ok(Some(choice)) => choice,
                Ok(None) => continue,
                Err(message) => {
                    errors.push(LoadError::new("options", Some(option_id), message));
                    continue;
                }
            };
            for patch in &choice.patches {
                // The load check vouches for the file.
                let content = patched.get(&patch.file);
                match apply(content.unwrap_or_else(|| &self.files[&patch.file]), patch) {
                    Ok(text) => {
                        patched.insert(patch.file.clone(), text);
                    }
                    Err(message) => {
                        let file = rule_file(option_id);
                        errors.push(LoadError::new(&file, Some(&choice.id), message));
                    }
                }
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        let mut files = BTreeMap::clone(&self.files);
        files.extend(patched.clone());
        let mut rules = Self::from_files(files)?;
        rules.files = self.files.clone();
        rules.patched = patched;
        Ok(rules)
    }

    /// The choice `choice_id` of option `option_id`; `None` for the usual one.
    pub fn choice(&self, option_id: &str, choice_id: &str) -> Result<Option<&Choice>, String> {
        let option = self
            .options
            .iter()
            .find(|o| o.id == option_id)
            .ok_or_else(|| format!("unknown option `{option_id}`"))?;
        if choice_id == option.usual() {
            return Ok(None);
        }
        let choice = option.choices.iter().find(|c| c.id == choice_id);
        choice
            .map(Some)
            .ok_or_else(|| format!("unknown choice `{choice_id}` of option `{option_id}`"))
    }

    pub(super) fn check_options(&self, errors: &mut Vec<LoadError>) {
        for ruleset in &self.rulesets {
            let problems = ruleset
                .choices
                .iter()
                .filter_map(|(option, choice)| self.choice(option, choice).err())
                .collect();
            let file = rule_file(&ruleset.id);
            report(errors, &file, &ruleset.id, problems);
        }
        for option in &self.options {
            let file = rule_file(&option.id);
            if option.choices.is_empty() {
                errors.push(LoadError::new(&file, None, "no choices"));
            }
            if option.default.is_some() && !option.choices.iter().any(|c| c.id == RAW) {
                let message = format!("a default, but no choice `{RAW}`");
                errors.push(LoadError::new(&file, None, message));
            }
            for (i, choice) in option.choices.iter().enumerate() {
                let mut problems = Vec::new();
                if choice.id == RAW && option.default.is_none() {
                    problems.push(format!("`{RAW}` is reserved for the rules as written"));
                }
                let default = option.default.as_ref() == Some(&choice.id);
                if default || option.choices[..i].iter().any(|c| c.id == choice.id) {
                    problems.push("duplicate id".to_owned());
                }
                for patch in &choice.patches {
                    if patch.file.starts_with("options/") || patch.file.starts_with("rulesets/") {
                        problems.push(format!("patches rule file `{}`", patch.file));
                        continue;
                    }
                    match self.files.get(&patch.file) {
                        None => problems.push(format!("unknown file `{}`", patch.file)),
                        Some(content) => problems.extend(apply(content, patch).err()),
                    }
                }
                report(errors, &file, &choice.id, problems);
            }
        }
        for (i, option) in self.options.iter().enumerate() {
            for other in &self.options[i + 1..] {
                for (file, id, path) in paths(option) {
                    let clash = paths(other).any(|(f, o, p)| {
                        f == file && o == id && (p.starts_with(&path) || path.starts_with(&p))
                    });
                    if clash {
                        let message = format!(
                            "sets `{}` in {file} {} like option `{}`",
                            path.join("."),
                            id.unwrap_or("(file)"),
                            other.id
                        );
                        errors.push(LoadError::new(&rule_file(&option.id), None, message));
                    }
                }
            }
        }
    }
}

/// Every (file, entry id, path segments) any choice of `option` sets.
fn paths(option: &RuleOption) -> impl Iterator<Item = (&str, Option<&str>, Vec<&str>)> {
    option
        .choices
        .iter()
        .flat_map(|c| &c.patches)
        .flat_map(|p| {
            p.set
                .keys()
                .map(|path| (&*p.file, p.id.as_deref(), path.split('.').collect()))
        })
}

/// `content` with `patch` applied, or why it doesn't apply.
fn apply(content: &str, patch: &Patch) -> Result<String, String> {
    let mut table: Table = toml::from_str(content).map_err(|e| e.to_string())?;
    let entry = match &patch.id {
        None => &mut table,
        Some(id) => table
            .iter_mut()
            .filter_map(|(_, v)| v.as_array_mut())
            .flatten()
            .filter_map(Value::as_table_mut)
            .find(|e| e.get("id").and_then(Value::as_str) == Some(id))
            .ok_or_else(|| format!("no entry `{id}` in {}", patch.file))?,
    };
    for (path, value) in &patch.set {
        let segments: Vec<&str> = path.split('.').collect();
        if !set(entry, &segments, value) {
            return Err(format!("`{path}` matches nothing"));
        }
    }
    toml::to_string(&table).map_err(|e| e.to_string())
}

/// Sets `path` below `table`; false when no key along it exists.
fn set(table: &mut Table, path: &[&str], value: &Value) -> bool {
    let Some((key, rest)) = path.split_first() else {
        return false;
    };
    match table.get_mut(*key) {
        None => false,
        Some(slot) if rest.is_empty() => {
            *slot = value.clone();
            true
        }
        Some(slot) => descend(slot, rest, value),
    }
}

fn descend(slot: &mut Value, path: &[&str], value: &Value) -> bool {
    match slot {
        Value::Table(table) => set(table, path, value),
        Value::Array(items) => {
            // ponytail: hits every element with the key, so a choice can't pick one of two
            // same-kind effects; needs an index or match segment once an option wants that.
            // No `any`: every element must be visited.
            let mut hit = false;
            for item in items {
                hit |= descend(item, path, value);
            }
            hit
        }
        _ => false,
    }
}
