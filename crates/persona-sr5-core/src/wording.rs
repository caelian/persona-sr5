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
use crate::rules::{Attribute, Rules};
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
        let echoes =
            |entry: &Value| typed(entry).is_some_and(|i: Initiation| i.category() == "echoes");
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
            ("skill-groups", ..) => display_name(self.rules, "skill-groups", key),
            ("drake-powers", ..) => display_name(self.rules, "drake-powers", key),
            ("parts", _, Some((_, entry))) => choice_name(self.rules, "qualities", id(entry), key),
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
                return choice_name(self.rules, "qualities", id(entry), text);
            }
            (_, "choices", Some((_, entry))) => {
                let pick: Option<QualityPick> = entry.clone().try_into().ok();
                return pick.map_or(term(text), |p| p.choice_label(self.rules, text));
            }
            (_, "advantage", Some((_, entry))) => {
                let mentor = entry.get("mentor").and_then(Value::as_str);
                return choice_name(self.rules, "mentor-spirits", mentor.unwrap_or(""), text);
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
                    "power" => "adept-powers",
                    "quality" => "qualities",
                    "skill" => "skills",
                    _ => "gear",
                };
                let detail = Picked::listed(text.as_str());
                return detail_name(self.rules, (category, id(entry)), &detail);
            }
            ("knowledge", "name", _) | (_, "knowledge", _) => "knowledge-skills",
            ("contact", "role", _) => "contact-roles",
            ("contact", "organization", _) => "organizations",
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
            ("lifestyle" | "entertainment", "options", _) => "lifestyle-options",
            ("priorities", ..) => return text.clone(),
            (_, "metatype", _) => "metatypes",
            (_, "type", _) => "magic-types",
            (_, "aspect" | "group", _) => "skill-groups",
            (_, "tradition", _) => "traditions",
            (_, "metamagic", _) => gift_category(text),
            (_, "currency", _) => "currencies",
            (_, "enchantments", _) => "enchantments",
            (_, "enhancements", _) => "enhancements",
            (_, "skill" | "free-skills", _) => "skills",
            (_, "element", _) => "elements",
            (_, "matrix-action", _) => "matrix-actions",
            (_, "spirit", _) => "spirits",
            (_, "mentor", _) => "mentor-spirits",
            (_, "drake-type", _) => "drake-types",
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
            "quality" => Some(display_name(rules, "qualities", id(table))),
            "sprite" => Some(display_name(rules, "sprites", id(table))),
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
mod tests {
    use super::*;
    use crate::character::*;
    use crate::edit::*;
    use crate::language::Language;

    #[test]
    fn knows_the_lines_that_only_repeat_a_loss() {
        let (rules, mut c) = rules_and_human();
        c.creation = new_character(&rules, None).unwrap().creation;
        set_magic_type(&rules, &mut c, Some("magic-type/magician".into()));
        let magic = c.magic.as_mut().unwrap();
        magic.tradition = Some("tradition/hermetic".into());
        for list in [&mut magic.spells, &mut magic.preparations] {
            list.push(Formula {
                id: "spell/fireball".into(),
                ..Default::default()
            });
        }
        c.attributes.insert(Attribute::Magic, 6);
        let mut after = c.clone();
        set_magic_type(&rules, &mut after, None);
        set_method(&rules, &mut after, CreationMethod::PointBuy);
        let [lost, lines] = losses_and_changes(&rules, &c, &after);
        assert_eq!(lost.len(), 5, "{lost:?}");
        assert_eq!(
            lines,
            [
                "Creation method Priority → Point-buy",
                "Magic or Resonance Magician → none"
            ]
        );

        // In any language.
        let german = Language::German.during(|| losses_and_changes(&rules, &c, &after));
        assert_eq!(german[1].len(), lines.len(), "{german:?}");
    }

    #[test]
    fn a_loss_covers_only_what_is_gone_itself() {
        let (rules, mut c) = rules_and_human();
        let told = |before: &Character, set: &dyn Fn(&mut Character)| {
            let mut after = before.clone();
            set(&mut after);
            losses_and_changes(&rules, before, &after)
        };
        let glasses = "id = \"vision/glasses\"\nwith = [{ id = \"vision/image-link\" }]";
        let contacts = glasses.replace("glasses", "contacts");
        c.gear = [glasses, &contacts]
            .map(|g| toml::from_str(g).unwrap())
            .into();
        let part = |c: &mut Character| drop(c.gear[0].with.pop());
        let [lost, lines] = told(&c, &part);
        assert_eq!((lost.len(), lines.len()), (0, 1), "{lines:?}");
        // The item goes with its part.
        let [lost, lines] = told(&c, &|c| drop(c.gear.remove(0)));
        assert_eq!(
            (lost, lines),
            (
                vec!["Image link".into()],
                vec!["Removed gear Glasses".into()]
            )
        );

        c.skills = vec![SkillPick {
            id: "skill/con".into(),
            rating: 4,
            points: 4,
            ..Default::default()
        }];
        c.knowledge = vec![KnowledgePick {
            name: Picked::custom("Law"),
            points: 4,
            ..Default::default()
        }];
        let points = |left| {
            move |c: &mut Character| {
                c.skills[0].points = left;
                c.knowledge[0].points = 0;
            }
        };
        let law = "\"Law\": Points 4 → 0".to_owned();
        assert_eq!(
            told(&c, &points(0)),
            [vec!["Skill points".to_owned()], vec![law.clone()]]
        );
        let fewer = vec![law, "Con: Points 4 → 2".to_owned()];
        assert_eq!(
            told(&c, &points(2)),
            [vec!["Skill points".to_owned()], fewer]
        );
    }

    #[test]
    fn what_is_picked_is_told_by_name() {
        let (rules, before) = rules_and_human();
        let mut after = before.clone();
        let own = "name = { custom = \"Bars\" }\nkind = \"street\"\nrating = 1";
        let law = "name = \"knowledge-skill/law\"\nkind = \"academic\"\nrating = 2\nspecializations = [\"criminal\"]";
        after.knowledge = [own, law].map(|k| toml::from_str(k).unwrap()).into();
        let told = changes_in_words(&rules, &before, &after);
        assert!(
            told[0].starts_with("Added knowledge skill \"Bars\" ("),
            "{told:?}"
        );
        assert!(
            told[1].starts_with("Added knowledge skill Law ("),
            "{told:?}"
        );
        assert!(told[1].contains("Criminal"), "{told:?}");
        let before = after.clone();
        after.knowledge[0].name = Picked::custom("Pubs");
        let told = changes_in_words(&rules, &before, &after);
        assert_eq!(told, ["\"Bars\": Name \"Bars\" → \"Pubs\""]);

        let breaker = |spirit: &str| {
            let pick = format!("id = \"quality/chain-breaker\"\nchoices = [\"{spirit}\"]");
            vec![toml::from_str(&pick).unwrap()]
        };
        let [mut before, mut after] = [before.clone(), before];
        before.qualities = breaker("spirit/plant");
        after.qualities = breaker("spirit/task");
        let told = changes_in_words(&rules, &before, &after);
        let lines = ["Removed choice Plant Spirits", "Added choice Task Spirits"];
        assert_eq!(told, lines.map(|line| format!("Chain Breaker: {line}")));
    }

    #[test]
    fn strictures_are_kept_or_broken() {
        let (rules, mut before) = rules_and_human();
        before.magic = Some(Magic::default());
        let mut after = before.clone();
        let group = MagicalGroup {
            name: "Lodge".into(),
            strictures: [(Stricture::Dues, false), (Stricture::Secrecy, true)].into(),
            ..Default::default()
        };
        after.magic.as_mut().unwrap().groups.push(group);
        let [_, lines] = losses_and_changes(&rules, &before, &after);
        assert_eq!(lines, ["Added group \"Lodge\" (dues kept, secrecy broken)"]);
        let before = after.clone();
        let strictures = &mut after.magic.as_mut().unwrap().groups[0].strictures;
        strictures.insert(Stricture::Deed, false);
        let [_, lines] = losses_and_changes(&rules, &before, &after);
        assert_eq!(lines, ["\"Lodge\": Strictures: Deed none → kept"]);
        let before = after.clone();
        let penalties = &mut after.magic.as_mut().unwrap().groups[0].penalties;
        penalties.extend([Penalty::CrippleBody, Penalty::MagicLoss]);
        let [_, lines] = losses_and_changes(&rules, &before, &after);
        let added = ["Cripple body", "Magic loss"];
        assert_eq!(
            lines,
            added.map(|p| format!("\"Lodge\": Added penalty {p}"))
        );
    }

    #[test]
    fn a_skill_that_joins_its_group_is_not_removed() {
        let (rules, mut c) = rules_and_human();
        let group = "skill-group/athletics";
        let mut told = |edit: &dyn Fn(&mut Character)| {
            let before = c.clone();
            edit(&mut c);
            assert!(losses(&rules, &before, &c).is_empty());
            let mut lines = changes_in_words(&rules, &before, &c);
            lines.sort();
            lines
        };
        let skill = |id: &'static str, rating| {
            let rules = &rules;
            move |c: &mut Character| edit_skill(rules, c, id, None, 0, |p| p.rating = rating)
        };
        let raise = |rating| {
            let rules = &rules;
            move |c: &mut Character| rate_group(rules, c, group, rating)
        };
        assert_eq!(told(&raise(3)), ["Skill groups: Athletics 0 → 3"]);
        let lines = told(&skill("skill/swimming", 2));
        assert_eq!(
            lines,
            ["Skill groups: Athletics 3 → 2", "Swimming: Rating 3 → 2"]
        );
        let lines = told(&skill("skill/swimming", 3));
        assert_eq!(
            lines,
            ["Skill groups: Athletics 2 → 3", "Swimming: Rating 2 → 3"]
        );
        assert_eq!(told(&skill("skill/running", 4)), ["Running: Rating 3 → 4"]);
        let lines = told(&raise(4));
        let expected = [
            "Gymnastics: Rating 3 → 4",
            "Skill groups: Athletics 3 → 4",
            "Swimming: Rating 3 → 4",
        ];
        assert_eq!(lines, expected);
    }

    #[test]
    fn tells_every_change_by_name() {
        let (rules, mut c) = rules_and_human();
        let told = |c: &mut Character, edit: &dyn Fn(&mut Character)| {
            let before = c.clone();
            edit(c);
            changes_in_words(&rules, &before, c)
        };
        assert!(told(&mut c, &|_| ()).is_empty());

        // An attribute that isn't stored is at its start.
        let body = |c: &mut Character| c.attributes.extend([(Attribute::Body, 3)]);
        assert_eq!(told(&mut c, &body), ["Body 1 → 3"]);
        let adept = |c: &mut Character| set_magic_type(&rules, c, Some(ADEPT.into()));
        let lines = told(&mut c, &adept);
        assert!(lines.contains(&"Magic or Resonance none → Adept".into()));

        let power = |skill: &str, level| PowerPick {
            id: "adept-power/improved-ability".into(),
            level: Some(level),
            skill: Some(skill.into()),
            ..Default::default()
        };
        let powers = |c: &mut Character, picks: &[PowerPick]| {
            c.magic.as_mut().unwrap().powers = picks.to_vec();
        };
        let [pistols, sneaking] = [power("skill/pistols", 1), power("skill/sneaking", 2)];
        assert_eq!(
            told(&mut c, &|c| powers(c, &[pistols.clone(), sneaking.clone()])),
            [
                "Added power Improved Ability (Pistols) (level 1)",
                "Added power Improved Ability (Sneaking) (level 2)",
            ]
        );
        // Not a change of the first into the second.
        assert_eq!(
            told(&mut c, &|c| powers(c, std::slice::from_ref(&sneaking))),
            ["Removed power Improved Ability (Pistols)"]
        );
        assert_eq!(
            told(&mut c, &|c| powers(c, &[power("skill/sneaking", 3)])),
            ["Improved Ability (Sneaking): Level 2 → 3"]
        );

        let contact = |name: &str| Contact {
            name: name.into(),
            connection: 1,
            loyalty: 2,
            role: None,
            ..Contact::default()
        };
        assert_eq!(
            told(&mut c, &|c| c.contacts = vec![contact("Bo"), contact("Al")]),
            [
                "Added contact \"Bo\" (connection 1, loyalty 2)",
                "Added contact \"Al\" (connection 1, loyalty 2)",
            ]
        );
        assert_eq!(
            told(&mut c, &|c| c.contacts[0].name = "Bob".into()),
            ["\"Bo\": Name \"Bo\" → \"Bob\""]
        );
        assert_eq!(
            told(&mut c, &|c| c.contacts.reverse()),
            ["Contact: new order"]
        );
        let notes = |c: &mut Character| c.contacts[0].notes = "Long".into();
        assert_eq!(told(&mut c, &notes), ["\"Al\": Notes: changed"]);
        assert_eq!(
            told(&mut c, &|c| c.contacts[0].notes.clear()),
            ["\"Al\": Notes: changed"]
        );
        assert_eq!(
            told(&mut c, &|c| {
                set_look(c, Appearance::Hair, "green".into());
                c.background = "Long".into();
                c.portrait = Some(plain_portrait(0));
            }),
            [
                "Background: changed",
                "Looks: Hair none → \"green\"",
                "Portrait: changed",
            ]
        );
        let role = |role: Picked| move |c: &mut Character| c.contacts[0].role = Some(role.clone());
        assert_eq!(
            told(&mut c, &role(Picked::listed("contact-role/fixer"))),
            ["\"Al\": Role none → Fixer"]
        );
        assert_eq!(
            told(&mut c, &role(Picked::custom("Priest"))),
            ["\"Al (Fixer)\": Role Fixer → \"Priest\""]
        );
        assert_eq!(
            told(&mut c, &|c| {
                c.contacts[0].name.clear();
                c.contacts[0].role = Some(Picked::listed("contact-role/fixer"));
                c.contacts[0].loyalty = 3;
                c.contacts.remove(1);
            }),
            [
                "Removed contact \"Al (Priest)\"",
                "Removed contact \"Bob\"",
                "Added contact \"Fixer\" (connection 1, loyalty 3)",
            ]
        );
        assert_eq!(
            told(&mut c, &|c| {
                c.contacts[0].loyalty = 4;
                c.contacts.push(contact("Bo"));
            }),
            [
                "\"Fixer\": Loyalty 3 → 4",
                "Added contact \"Bo\" (connection 1, loyalty 2)",
            ]
        );

        let techno = Some("magic-type/technomancer".into());
        set_magic_type(&rules, &mut c, techno);
        let sprites = |c: &mut Character, tasks| {
            c.magic.as_mut().unwrap().sprites = vec![SpritePick {
                id: "sprite/data".into(),
                tasks,
            }]
        };
        assert_eq!(
            told(&mut c, &|c| sprites(c, 1)),
            ["Added sprite Data Sprite (tasks 1)"]
        );
        assert_eq!(
            told(&mut c, &|c| sprites(c, 3)),
            ["Data Sprite: Tasks 1 → 3"]
        );
        set_magic_type(&rules, &mut c, Some("magic-type/magician".into()));

        // The Essence it costs shows too.
        let eyes = "id = \"cyber/cybereyes\"\nrating = 2\nstowed = true";
        let eyes: GearPick = toml::from_str(eyes).unwrap();
        assert_eq!(
            told(&mut c, &|c| c.gear.push(eyes.clone())),
            ["Magic 1 → 0", "Added gear Cybereyes (rating 2, stowed)"]
        );

        let arm: GearPick = toml::from_str("id = \"cyber/obvious-hand\"\nside = \"left\"").unwrap();
        assert_eq!(
            told(&mut c, &|c| c.gear.push(arm.clone())),
            ["Added gear Hand, obvious (left)"]
        );
        assert_eq!(
            told(&mut c, &|c| c.gear[1].agility = Some(5)),
            ["Hand, obvious (left): Agility 3 → 5"]
        );

        let home: LifestylePick = toml::from_str(
            "id = \"lifestyle/low\"\nname = \"Attic\"\noptions = [\"lifestyle-option/cramped\"]",
        )
        .unwrap();
        assert_eq!(
            told(&mut c, &|c| c.lifestyles.push(home.clone())),
            ["Added lifestyle Low (Attic) (option Cramped)"]
        );
        assert_eq!(
            told(&mut c, &|c| c.lifestyles[0].months = 3),
            ["Low (Attic): Months 1 → 3"]
        );

        assert_eq!(
            told(&mut c, &|c| set_raised(
                &mut c.lifestyles[0],
                crate::rules::LifestyleCategory::Security,
                1
            )),
            ["Low (Attic): Raised: Security 0 → 1"]
        );
        let bar: EntertainmentPick =
            toml::from_str("id = \"entertainment/local-bar-patron\"\ndetail = \"Dante's\"")
                .unwrap();
        assert_eq!(
            told(&mut c, &|c| c.lifestyles[0]
                .entertainments
                .push(bar.clone())),
            ["Low (Attic): Added entertainment Local Bar Patron (Dante's)"]
        );

        assert_eq!(
            told(&mut c, &|c| set_method(&rules, c, CreationMethod::SumToTen))[0],
            "Creation method Point-buy → Sum to Ten"
        );
        assert_eq!(
            told(&mut c, &|c| c.rules.allow_book("book/rf", true)),
            ["Run Faster: allowed"]
        );
    }

    #[test]
    fn tells_changes_in_german() {
        let (rules, mut c) = rules_and_human();
        let mut told = |edit: &dyn Fn(&mut Character)| {
            let before = c.clone();
            edit(&mut c);
            Language::German.during(|| changes_in_words(&rules, &before, &c))
        };
        let body = |c: &mut Character| c.attributes.extend([(Attribute::Body, 3)]);
        assert_eq!(told(&body), ["Konstitution 1 → 3"]);
        let contact = |c: &mut Character| {
            c.contacts.push(Contact {
                name: "Bo".into(),
                connection: 1,
                loyalty: 2,
                role: None,
                ..Contact::default()
            })
        };
        assert_eq!(
            told(&contact),
            ["Hinzugefügt: Connection \"Bo\" (Einfluss 1, Loyalität 2)"]
        );
        let arm = "id = \"cyber/obvious-hand\"\nside = \"left\"\nstowed = true";
        let arm: GearPick = toml::from_str(arm).unwrap();
        let hand = Language::German.during(|| display_name(&rules, "gear", &arm.id));
        assert_eq!(
            told(&|c| c.gear.push(arm.clone())),
            [format!("Hinzugefügt: Ausrüstung {hand} (links) (abgelegt)")]
        );
        assert_eq!(
            told(&|c| c.gear[0].stowed = false),
            [format!("{hand} (links): Abgelegt ja → nein")]
        );
    }
}
