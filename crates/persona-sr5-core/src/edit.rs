//! What an edit changes in a character besides the value it sets, for the app and
//! agents alike. Nothing here checks the rules: `Character::check` and
//! `Character::creation_report` do that for the result.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use schemars::JsonSchema;
use serde::Deserialize;

use crate::character::*;
use crate::names::*;
use crate::rules::*;
use crate::tr;

mod attributes;
mod career;
mod contacts;
mod creation;
mod drake;
pub mod gear;
mod knowledge;
mod lifestyles;
mod losses;
mod magic;
mod money;
mod months;
pub mod qualities;
mod skills;

pub use attributes::*;
pub use career::*;
pub use contacts::*;
pub use creation::*;
pub use drake::*;
pub use knowledge::*;
pub use lifestyles::*;
pub use losses::*;
pub use magic::*;
pub use money::*;
pub use months::*;
pub use skills::*;

/// Whether a catalogue entry comes from Core or one of the character's allowed books.
pub fn allowed(rules: &Rules, character: &Character, category: &str, id: &str) -> bool {
    rules.entry_allowed(category, id, |book| character.rules.allows(book))
}

/// Zero means "not bought", so it is stored as no entry.
pub fn set_or_remove<K: Ord>(map: &mut BTreeMap<K, u8>, key: K, value: u8) {
    if value == 0 {
        map.remove(&key);
    } else {
        map.insert(key, value);
    }
}

/// An empty text leaves nothing to say about it.
pub fn set_look(c: &mut Character, look: Appearance, text: String) {
    if text.is_empty() {
        c.looks.remove(&look);
    } else {
        c.looks.insert(look, text);
    }
}

/// Picks a rule option's choice, or none of its own.
pub fn set_choice(choices: &mut BTreeMap<String, String>, option: &str, choice: Option<String>) {
    match choice {
        Some(choice) => choices.insert(option.to_owned(), choice),
        None => choices.remove(option),
    };
}

/// The shipped rules and a point-buy human, for the edits' tests.
#[cfg(test)]
pub(crate) fn rules_and_human() -> (Rules, Character) {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    let rules = Rules::load(data.as_ref()).unwrap();
    let c = Character::from_toml(
        "name = \"A\"\nmetatype = \"metatype/human\"\ncreation.method = \"point-buy\"",
    )
    .unwrap();
    (rules, c)
}
