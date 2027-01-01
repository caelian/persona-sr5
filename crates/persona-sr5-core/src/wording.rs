//! What changed in a character. Goes over the character's document, so that no
//! field is left out.

use serde::de::DeserializeOwned;
use toml::{Table, Value};

use crate::changes::document;
use crate::character::{
    Career, Character, CreationMethod, Initiation, NATURAL, Picked, QualityPick, Side, SkillPick,
    gift_category,
};
use crate::edit::{Gone, attribute_start, found_losses};
use crate::language::{in_sentence, translated};
use crate::names::*;
use crate::rules::{Attribute, Category, Rules};
use crate::tr;

/// One line per change from one character to the other, such as "Body 3 → 4".
pub fn changes_in_words(rules: &Rules, before: &Character, after: &Character) -> Vec<String> {
    let lines = changes(rules, before, after).into_iter();
    lines.map(|(text, _)| text).collect()
}

/// A line, and what it says is gone.
type Line = (String, Option<Gone>);

fn changes(rules: &Rules, before: &Character, after: &Character) -> Vec<Line> {
    let mut wording = Wording {
        rules,
        lines: Vec::new(),
    };
    let mut seen = [before, after].map(|c| with_natural_ratings(rules, c));
    list_members(rules, &mut seen);
    let [b, a] = seen.map(|c| {
        let mut document = document(&c);
        // Told by what is played, wherever it is chosen.
        if let Some(fields) = document.as_table_mut() {
            fields.remove("rules");
            fields.remove("career");
        }
        document
    });
    wording.compare(&At::default(), "", Some(&b), Some(&a));
    if before.portrait != after.portrait {
        wording.tell(tr!("{title}: changed", title = tr!("Portrait")));
    }
    let [b, a] = [before, after].map(|c| c.rules.profile.as_ref().map_or(tr!("none"), |p| &p.name));
    if b != a {
        wording.tell(tr!(
            "Rule profile {before} → {after}",
            before = b,
            after = a
        ));
    }
    let rule_changes = rule_changes(rules, before, after).into_iter();
    wording.lines.extend(rule_changes.map(|line| (line, None)));
    wording.career(before.career.as_ref(), after.career.as_ref());
    wording.lines
}

/// What an edit dropped, and the lines of `changes_in_words` that don't just repeat that.
pub fn losses_and_changes(
    rules: &Rules,
    before: &Character,
    after: &Character,
) -> [Vec<String>; 2] {
    let lost = found_losses(rules, before, after);
    let mut lines = changes(rules, before, after);
    lines.retain(|(_, gone)| {
        let told = |g: &Gone| lost.iter().flat_map(|l| &l.gone).any(|loss| loss.covers(g));
        !gone.as_ref().is_some_and(told)
    });
    let lost = lost.into_iter().map(|loss| loss.text).collect();
    [lost, lines.into_iter().map(|(text, _)| text).collect()]
}

/// With the attribute ratings the player sees instead of what is stored for them.
fn with_natural_ratings(rules: &Rules, c: &Character) -> Character {
    let mut seen = c.clone();
    for a in NATURAL
        .into_iter()
        .chain([Attribute::Magic, Attribute::Resonance])
    {
        if !c.attributes.contains_key(&a)
            && let Some(start) = attribute_start(rules, c, a)
        {
            seen.attributes.insert(a, start);
        }
        if seen.attributes.contains_key(&a) {
            let rating = seen.natural(rules, a);
            seen.attributes.insert(a, rating);
        }
    }
    seen
}

/// Lists members of skill groups with their ratings where the group's line doesn't tell what
/// became of them, so that none seems removed because its group has caught up with it.
fn list_members(rules: &Rules, characters: &mut [Character; 2]) {
    for group in &rules.skill_groups {
        let of_group = characters
            .each_ref()
            .map(|c| c.group_rating(rules, &group.id));
        let rated = |id: &str| {
            characters
                .each_ref()
                .map(|c| c.skill_rating(rules, id, None))
        };
        let ratings: Vec<_> = rules
            .members(&group.id)
            .map(|s| (s, rated(&s.id)))
            .collect();
        let changed = of_group[0] != of_group[1];
        let apart = changed && ratings.iter().any(|(_, ratings)| *ratings != of_group);
        for (skill, ratings) in ratings {
            let listed = |p: &SkillPick| p.id == skill.id && p.detail.is_none();
            let either = characters.iter().any(|c| c.skills.iter().any(listed));
            for (c, rating) in characters.iter_mut().zip(ratings) {
                if (either || apart) && rating > 0 && !c.skills.iter().any(listed) {
                    c.skills.push(SkillPick {
                        id: skill.id.clone(),
                        rating,
                        ..SkillPick::default()
                    });
                }
            }
        }
    }
}

/// Texts of any length, too long to quote.
const TEXTS: [&str; 3] = ["description", "background", "notes"];

/// Where in the document something is.
#[derive(Clone, Default)]
struct At<'a> {
    /// What its lines start with.
    prefix: String,
    /// The key of the table it is in.
    table: &'a str,
    /// The list entry it belongs to, and the list's key.
    entry: Option<(&'a str, &'a Table)>,
}

struct Wording<'a> {
    rules: &'a Rules,
    lines: Vec<Line>,
}

impl Wording<'_> {
    fn tell(&mut self, line: String) {
        self.lines.push((line, None));
    }

    /// Its start or end, else what the log gained and lost.
    fn career(&mut self, before: Option<&Career>, after: Option<&Career>) {
        let (before, after) = match (before, after) {
            (Some(before), Some(after)) => (before, after),
            (None, None) => return,
            (None, _) => return self.tell(tr!("Career started").into()),
            (_, None) => return self.tell(tr!("Back to creation").into()),
        };
        if before.starting_roll != after.starting_roll {
            self.tell(tr!(
                "Starting nuyen {before} → {after}",
                before = before.starting_nuyen(self.rules),
                after = after.starting_nuyen(self.rules)
            ));
        }
        if before.debt != after.debt {
            self.tell(tr!(
                "Debt for rent {before} → {after}",
                before = before.debt,
                after = after.debt
            ));
        }
        let mut added: Vec<_> = after.log.iter().collect();
        for old in &before.log {
            match added.iter().position(|new| *new == old) {
                Some(i) => {
                    added.remove(i);
                }
                None => {
                    let entry = entry_text(self.rules, old);
                    self.tell(tr!("Off the log: {entry}", entry));
                }
            }
        }
        for new in added {
            let entry = entry_text(self.rules, new);
            self.tell(tr!("Logged: {entry}", entry));
        }
    }

    fn compare(&mut self, at: &At, key: &str, before: Option<&Value>, after: Option<&Value>) {
        if before == after {
            return;
        }
        let some = before.or(after);
        if some.is_some_and(|v| v.is_table() && own_text(v).is_none()) {
            let none = Table::new();
            let [b, a] = [before, after].map(|v| v.and_then(Value::as_table).unwrap_or(&none));
            let title = match key {
                "" | "attributes" | "creation" | "magic" => String::new(),
                _ => format!("{}: ", capitalized(&term(key))),
            };
            let inner = At {
                prefix: format!("{}{title}", at.prefix),
                table: key,
                entry: at.entry,
            };
            self.fields(&inner, b, a);
        } else if some.is_some_and(Value::is_array) {
            let [b, a] = [before, after].map(|v| v.and_then(Value::as_array));
            let [b, a] = [b, a].map(|list| list.map_or(&[][..], Vec::as_slice));
            self.lists(at, key, b, a);
        } else if TEXTS.contains(&key) {
            let title = capitalized(&term(key));
            self.tell(at.prefix.clone() + &tr!("{title}: changed", title));
        } else if let Some(some) = some {
            let title = capitalized(&self.title(at, key));
            let absent = absent(at, key, some);
            let [b, a] = [before, after].map(|v| match v {
                Some(v) => self.value(at, key, v),
                None => absent.into(),
            });
            let gone = after.is_none_or(|v| v.as_integer() == Some(0));
            let gone = gone.then(|| Gone::Field(at.table.into(), key.into()));
            let line = format!("{}{title} {b} → {a}", at.prefix);
            self.lines.push((line, gone));
        }
    }

    fn fields(&mut self, at: &At, before: &Table, after: &Table) {
        let added = after.keys().filter(|key| !before.contains_key(*key));
        for key in before.keys().chain(added) {
            self.compare(at, key, before.get(key), after.get(key));
        }
    }

    fn lists(&mut self, at: &At, key: &str, before: &[Value], after: &[Value]) {
        let mut added: Vec<_> = after.iter().collect();
        let mut removed: Vec<_> = before.iter().collect();
        removed.retain(|b| match added.iter().position(|a| a == b) {
            Some(i) => {
                added.remove(i);
                false
            }
            None => true,
        });
        let echoes = |entry: &Value| {
            typed(entry).is_some_and(|i: Initiation| i.category() == Category::Echoes)
        };
        let noun = match key {
            "initiation" if before.iter().chain(after).any(echoes) => {
                in_sentence(tr!("Submersion"))
            }
            _ => noun(key),
        };
        if removed.is_empty() && added.is_empty() {
            let what = capitalized(&noun);
            self.tell(at.prefix.clone() + &tr!("{what}: new order", what));
        }
        // What was renamed is still the same entry.
        let only = removed.len() == 1 && added.len() == 1;
        for old in removed {
            let label = self.label(at, key, old);
            let same = |new: &&Value| match (old.get("id"), old.get("name")) {
                (Some(id), _) => new.get("id") == Some(id),
                (None, None) if old.get("role").is_none() => false,
                (None, name) => {
                    only || (new.get("name"), new.get("role")) == (name, old.get("role"))
                }
            };
            let new = added.iter().position(same).map(|i| added.remove(i));
            match (old.as_table(), new.and_then(Value::as_table)) {
                (Some(old), Some(new)) => {
                    let inner = At {
                        prefix: format!("{}{label}: ", at.prefix),
                        table: key,
                        entry: Some((key, new)),
                    };
                    self.fields(&inner, old, new);
                }
                _ => {
                    let line = at.prefix.clone() + &tr!("Removed {noun} {label}", noun, label);
                    let gone = Gone::Entry(key.into(), label);
                    self.lines.push((line, Some(gone)));
                }
            }
        }
        for new in added {
            let entry = self.entry(at, key, new);
            self.tell(at.prefix.clone() + &tr!("Added {noun} {entry}", noun, entry));
        }
    }

    /// A list entry with all there is to it.
    fn entry(&self, at: &At, key: &str, entry: &Value) -> String {
        let label = self.label(at, key, entry);
        let Some(table) = entry.as_table() else {
            return label;
        };
        let inner = At {
            prefix: String::new(),
            table: key,
            entry: Some((key, table)),
        };
        let mut details = Vec::new();
        for (field, value) in table {
            // Most labels have the choice in them.
            let told = match own_text(value) {
                Some(own) => label.contains(own),
                None => value.is_str() && label.contains(&self.value(&inner, field, value)),
            };
            if !told && !["id", "name"].contains(&&**field) {
                self.details(&inner, field, value, &mut details);
            }
        }
        if details.is_empty() {
            return label;
        }
        let details = details
            .iter()
            .map(|(title, value)| match value == tr!("yes") {
                true => title.clone(),
                false => format!("{title} {value}"),
            });
        format!("{label} ({})", details.collect::<Vec<_>>().join(", "))
    }

    /// Titles and values of what a field holds.
    fn details(&self, at: &At, key: &str, value: &Value, found: &mut Vec<(String, String)>) {
        match value {
            Value::Table(fields) if own_text(value).is_none() => {
                let at = At {
                    table: key,
                    ..at.clone()
                };
                for (field, value) in fields {
                    self.details(&at, field, value, found);
                }
            }
            Value::Array(entries) => {
                let entries = entries.iter().map(|e| (noun(key), self.entry(at, key, e)));
                found.extend(entries);
            }
            _ => found.push((
                in_sentence(&self.title(at, key)),
                self.value(at, key, value),
            )),
        }
    }

    /// What a field is called.
    fn title(&self, at: &At, key: &str) -> String {
        match (at.table, key, at.entry) {
            ("skill-groups", ..) => display_name(self.rules, Category::SkillGroups, key),
            ("drake-powers", ..) => display_name(self.rules, Category::DrakePowers, key),
            ("parts", _, Some((_, entry))) => {
                choice_name(self.rules, Category::Qualities, id(entry), key)
            }
            ("creation", "method", _) => tr!("Creation method").into(),
            ("creation", "level", _) => tr!("Play level").into(),
            ("magic", "type", _) => tr!("Magic or Resonance").into(),
            _ => term(key),
        }
    }

    fn value(&self, at: &At, key: &str, value: &Value) -> String {
        if let Some(own) = own_text(value) {
            return format!("\"{own}\"");
        }
        let text = match value {
            Value::String(text) => text,
            Value::Boolean(true) if at.table == "strictures" => return tr!("broken").into(),
            Value::Boolean(false) if at.table == "strictures" => return tr!("kept").into(),
            Value::Boolean(on) => return if *on { tr!("yes") } else { tr!("no") }.into(),
            other => return other.to_string(),
        };
        let category = match (at.table, key, at.entry) {
            _ if TEXTS.contains(&key) => return tr!("yes").into(),
            ("looks", ..) => return format!("\"{text}\""),
            ("parts", _, Some((_, entry))) => {
                return choice_name(self.rules, Category::Qualities, id(entry), text);
            }
            (_, "choices", Some((_, entry))) => {
                let pick: Option<QualityPick> = entry.clone().try_into().ok();
                return pick.map_or(term(text), |p| p.choice_label(self.rules, text));
            }
            (_, "advantage", Some((_, entry))) => {
                let mentor = entry.get("mentor").and_then(Value::as_str);
                return choice_name(
                    self.rules,
                    Category::MentorSpirits,
                    mentor.unwrap_or(""),
                    text,
                );
            }
            ("knowledge", "specializations", Some((_, entry))) => {
                let skill = entry.get("name").and_then(Value::as_str);
                return specialization_name(self.rules, skill.unwrap_or(""), text);
            }
            (_, "specializations", Some((_, entry))) => {
                return specialization_name(self.rules, id(entry), text);
            }
            ("entertainment", "detail", _) => return text.clone(),
            (
                _,
                "detail",
                Some((list @ ("gear" | "with" | "power" | "quality" | "skill"), entry)),
            ) => {
                let category = match list {
                    "power" => Category::AdeptPowers,
                    "quality" => Category::Qualities,
                    "skill" => Category::Skills,
                    _ => Category::Gear,
                };
                let detail = Picked::listed(text.as_str());
                return detail_name(self.rules, (category, id(entry)), &detail);
            }
            ("knowledge", "name", _) | (_, "knowledge", _) => Category::KnowledgeSkills,
            ("contact", "role", _) => Category::ContactRoles,
            ("contact", "organization", _) => Category::Organizations,
            (_, "name" | "detail" | "custom-specializations", _) => {
                return format!("\"{text}\"");
            }
            (_, "method", _) => {
                let method = typed::<CreationMethod>(value);
                return method.map_or(term(text), |m| method_name(m).into());
            }
            // Spelled like in its label.
            ("gear", "side", _) => {
                return typed::<Side>(value).map_or(term(text), |s| s.name().into());
            }
            // It is a letter.
            ("lifestyle" | "entertainment", "options", _) => Category::LifestyleOptions,
            ("priorities", ..) => return text.clone(),
            (_, "metatype", _) => Category::Metatypes,
            (_, "type", _) => Category::MagicTypes,
            (_, "aspect" | "group", _) => Category::SkillGroups,
            (_, "tradition", _) => Category::Traditions,
            (_, "metamagic", _) => gift_category(text),
            (_, "currency", _) => Category::Currencies,
            (_, "enchantments", _) => Category::Enchantments,
            (_, "enhancements", _) => Category::Enhancements,
            (_, "skill" | "free-skills", _) => Category::Skills,
            (_, "element", _) => Category::Elements,
            (_, "matrix-action", _) => Category::MatrixActions,
            (_, "spirit", _) => Category::Spirits,
            (_, "mentor", _) => Category::MentorSpirits,
            (_, "drake-type", _) => Category::DrakeTypes,
            _ => return term(text),
        };
        display_name(self.rules, category, text)
    }

    /// What a list entry is called, like in the app.
    fn label(&self, at: &At, key: &str, entry: &Value) -> String {
        let rules = self.rules;
        let Some(table) = entry.as_table() else {
            return self.value(at, key, entry);
        };
        let label = match key {
            "skill" => {
                typed(entry).map(|p: SkillPick| skill_label(rules, &p.id, p.detail.as_ref()))
            }
            "knowledge" => table.get("name").map(|name| self.value(at, key, name)),
            "currency" => table.get(key).map(|currency| self.value(at, key, currency)),
            "contact" => typed(entry).map(|c| format!("\"{}\"", contact_label(rules, &c))),
            "gear" | "with" => typed(entry).map(|p| gear_label(rules, &p)),
            "power" => typed(entry).map(|p| power_label(rules, &p)),
            "spell" | "preparation" => typed(entry).map(|f| formula_label(rules, &f)),
            "ritual" => typed(entry).map(|p| ritual_label(rules, &p)),
            "lifestyle" => typed(entry).map(|p| lifestyle_label(rules, &p)),
            "entertainment" => typed(entry).map(|p| entertainment_label(rules, &p)),
            "complex-form" => typed(entry).map(|p| form_label(rules, &p)),
            "quality" => Some(display_name(rules, Category::Qualities, id(table))),
            "sprite" => Some(display_name(rules, Category::Sprites, id(table))),
            "initiation" => {
                typed(entry).map(|i: Initiation| display_name(rules, i.category(), &i.metamagic))
            }
            _ => None,
        };
        let name = || table.get("name").and_then(Value::as_str).unwrap_or("");
        label.unwrap_or_else(|| format!("\"{}\"", name()))
    }
}

/// What a [`Picked::Custom`] holds.
fn own_text(value: &Value) -> Option<&str> {
    match typed(value.is_table().then_some(value)?)? {
        Picked::Custom { .. } => value.get("custom")?.as_str(),
        Picked::Listed(_) => None,
    }
}

fn typed<T: DeserializeOwned>(value: &Value) -> Option<T> {
    value.clone().try_into().ok()
}

fn id(entry: &Table) -> &str {
    entry.get("id").and_then(Value::as_str).unwrap_or("")
}

/// What a field that isn't in the document stands for.
fn absent(at: &At, key: &str, other: &Value) -> &'static str {
    match (at.table, key, other) {
        ("strictures", ..) => tr!("none"),
        (_, _, Value::Boolean(_)) => tr!("no"),
        (_, "quantity", _) | ("lifestyle", "months" | "people" | "rolled", _) => "1",
        // Of a cyberlimb, `LIMB_ATTRIBUTE`.
        ("gear", "strength" | "agility", _) => "3",
        (_, "grade", _) | ("creation", "level", _) => tr!("Standard"),
        ("attributes", ..) | (_, "rating" | "level" | "price", _) => tr!("none"),
        (_, _, Value::Integer(_)) => "0",
        _ => tr!("none"),
    }
}

/// What one entry of a list is.
pub(crate) fn noun(list: &str) -> String {
    let noun = match list {
        "with" => "part".into(),
        "knowledge" => "knowledge skill".into(),
        "penalties" => "penalty".into(),
        _ => list.trim_end_matches('s').replace('-', " "),
    };
    translated(&noun).map_or(noun, str::to_owned)
}

/// What an id that is no entry's is called: "data-processing" is "Data processing".
pub(crate) fn term(id: &str) -> String {
    let english = capitalized(&id.replace(['-', '_'], " "));
    translated(&english).map_or(english, str::to_owned)
}

#[cfg(test)]
mod tests;
