//! What an edit changed in a character, small enough to keep for every step.

use toml::Value;

use crate::character::Character;

/// The way from one character to another and back.
#[derive(Debug)]
pub struct Changes(Box<[Change]>);

/// One place in the character's document and what it holds before and after. A key holds
/// one value or none; in a list any number of entries give way to any other.
#[derive(Debug)]
struct Change {
    path: Box<[Step]>,
    /// TOML lists; as text because a parsed table takes many times the memory.
    before: Box<str>,
    after: Box<str>,
}

#[derive(Debug, Clone)]
enum Step {
    Key(Box<str>),
    Index(usize),
}

impl Changes {
    pub fn between(before: &Character, after: &Character) -> Self {
        let mut found = Vec::new();
        let [b, a] = [before, after].map(document);
        compare(&mut Vec::new(), &b, &a, &mut found);
        let changes = Changes(found.into());
        debug_assert_eq!(changes.back(after).as_ref(), Some(before));
        debug_assert_eq!(changes.forward(before).as_ref(), Some(after));
        changes
    }

    /// The character without the changes; `None` when it no longer has their places.
    pub fn back(&self, character: &Character) -> Option<Character> {
        apply(character, &self.0, |c| (&c.after, &c.before))
    }

    /// The character with the changes made again; `None` like for `back`.
    pub fn forward(&self, character: &Character) -> Option<Character> {
        apply(character, &self.0, |c| (&c.before, &c.after))
    }
}

impl Change {
    fn new(path: &[Step], before: &[Value], after: &[Value]) -> Self {
        let text = |values: &[Value]| Value::from(values.to_vec()).to_string().into();
        Change {
            path: path.into(),
            before: text(before),
            after: text(after),
        }
    }
}

pub(crate) fn document(character: &Character) -> Value {
    Value::try_from(character).expect("a character can be written as TOML")
}

/// The copy of the followed profile changes by itself when the profile does, so it is
/// only ever replaced as a whole.
fn is_profile(path: &[Step]) -> bool {
    matches!(path, [Step::Key(a), Step::Key(b)] if **a == *"rules" && **b == *"profile")
}

fn compare(path: &mut Vec<Step>, before: &Value, after: &Value, found: &mut Vec<Change>) {
    if before == after {
        return;
    }
    match (before, after) {
        (Value::Table(b), Value::Table(a)) if !is_profile(path) => {
            let added = a.keys().filter(|key| !b.contains_key(*key));
            for key in b.keys().chain(added) {
                path.push(Step::Key(key.as_str().into()));
                match (b.get(key), a.get(key)) {
                    (Some(b), Some(a)) => compare(path, b, a, found),
                    (b, a) => {
                        let [b, a] = [b, a].map(|v| v.map_or(&[][..], std::slice::from_ref));
                        found.push(Change::new(path, b, a));
                    }
                }
                path.pop();
            }
        }
        (Value::Array(b), Value::Array(a)) => {
            let start = b.iter().zip(a).take_while(|(b, a)| b == a).count();
            let (b, a) = (&b[start..], &a[start..]);
            let ends = b.iter().rev().zip(a.iter().rev());
            let end = ends.take_while(|(b, a)| b == a).count();
            let (b, a) = (&b[..b.len() - end], &a[..a.len() - end]);
            if b.len() == a.len() {
                for (i, (b, a)) in b.iter().zip(a).enumerate() {
                    path.push(Step::Index(start + i));
                    compare(path, b, a, found);
                    path.pop();
                }
            } else {
                path.push(Step::Index(start));
                found.push(Change::new(path, b, a));
                path.pop();
            }
        }
        _ => {
            let [b, a] = [before, after].map(std::slice::from_ref);
            found.push(Change::new(path, b, a));
        }
    }
}

/// Puts what a change has second in place of what it has first.
fn apply(
    character: &Character,
    parts: &[Change],
    sides: fn(&Change) -> (&str, &str),
) -> Option<Character> {
    let mut document = document(character);
    for change in parts {
        let (old, new) = sides(change);
        let [old, new] = [old, new].map(|text| match text.parse() {
            Ok(Value::Array(values)) => Some(values),
            _ => None,
        });
        let (old, new) = (old?, new?);
        let (last, parents) = change.path.split_last()?;
        let mut place = &mut document;
        for step in parents {
            place = match step {
                Step::Key(key) => place.get_mut(&**key)?,
                Step::Index(i) => place.get_mut(*i)?,
            };
        }
        match last {
            Step::Key(key) => {
                let table = place.as_table_mut()?;
                match new.into_iter().next() {
                    Some(value) => table.insert(key.to_string(), value),
                    None => table.remove(&**key),
                };
            }
            Step::Index(start) => {
                let list = place.as_array_mut()?;
                let range = *start..start + old.len();
                list.get(range.clone())?;
                list.splice(range, new);
            }
        }
    }
    document.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::{Contact, Profile};

    fn character() -> Character {
        let text = r#"
            name = "A"
            metatype = "metatype/elf"
            creation = { method = "point-buy" }
            attributes = { body = 3, agility = 4 }
            skill = [{ id = "skill/pistols", rating = 3 }, { id = "skill/sneaking", rating = 2 }]
            contact = [
                { name = "X", connection = 1, loyalty = 1 },
                { name = "Y", connection = 2, loyalty = 1 },
                { name = "Z", connection = 3, loyalty = 1 },
            ]
            gear = [{ id = "a", with = [{ id = "b" }, { id = "c", rating = 2 }] }]
            [magic]
            type = "magic-type/magician"
            spell = [{ id = "spell/fireball" }]
            [rules]
            profile = { name = "P", books = ["book/sg"], method = "point-buy" }
        "#;
        Character::from_toml(text).unwrap()
    }

    /// How many places the edit changed; both ways lead exactly to the other end.
    fn places(edit: impl FnOnce(&mut Character)) -> usize {
        let before = character();
        let mut after = before.clone();
        edit(&mut after);
        let changes = Changes::between(&before, &after);
        assert_eq!(changes.back(&after), Some(before.clone()));
        assert_eq!(changes.forward(&before), Some(after));
        changes.0.len()
    }

    #[test]
    fn keeps_only_the_places_that_changed_and_leads_both_ways() {
        assert_eq!(places(|_| ()), 0);
        assert_eq!(places(|c| c.name = "B".into()), 1);
        assert_eq!(places(|c| c.name = "\"'''\\\n\t\u{1}ß".into()), 1);
        assert_eq!(places(|c| c.magic = None), 1);
        assert_eq!(places(|c| c.attributes.clear()), 1);
        assert_eq!(places(|c| drop(c.contacts.remove(1))), 1);
        assert_eq!(places(|c| c.contacts.insert(1, c.contacts[2].clone())), 1);
        assert_eq!(places(|c| c.contacts.clear()), 1);
        assert_eq!(places(|c| c.contacts.reverse()), 4);
        assert_eq!(places(|c| c.gear[0].with[1].rating = None), 1);
        assert_eq!(places(|c| drop(c.gear[0].with.remove(0))), 1);
        let scattered = |c: &mut Character| {
            c.skills[1].rating = 4;
            c.skills[1].specializations.push("S".into());
            c.gear_karma = 5;
            c.gear[0].with.clear();
            c.magic.as_mut().unwrap().spells.clear();
            let contact = |name: &str| Contact {
                name: name.into(),
                connection: 1,
                loyalty: 1,
                role: None,
                notes: String::new(),
            };
            c.contacts
                .splice(0..2, [contact("Y"), contact("V"), contact("W")]);
        };
        assert_eq!(places(scattered), 6);
    }

    #[test]
    fn a_profile_that_changed_since_does_not_mix_with_another() {
        let before = character();
        let mut after = before.clone();
        after.rules.profile = Some(Profile {
            name: "Q".into(),
            books: vec!["book/fa".into(), "book/rf".into()],
            ..Profile::default()
        });
        after.name = "B".into();
        let changes = Changes::between(&before, &after);
        after.rules.profile.as_mut().unwrap().books.clear();
        assert_eq!(changes.back(&after), Some(before));
    }
}
