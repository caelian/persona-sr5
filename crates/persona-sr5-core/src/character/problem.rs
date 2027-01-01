//! What is wrong with a character, and the part of it to change.

use std::fmt::Display;
use std::ops::Deref;

use serde::{Serialize, Serializer};

use crate::rules::QualityId;
use crate::tr;

/// The part of a character that a problem is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Area {
    /// The creation method, its budgets, the metatype and the magic type.
    Creation,
    Attributes,
    /// Active skills and skill groups.
    Skills,
    /// Knowledge and language skills.
    Knowledge,
    /// Qualities as a whole.
    Qualities,
    /// The quality with this id, wherever it is chosen.
    Quality(QualityId),
    /// What a drake quality leaves to choose.
    Drake,
    Contacts,
    /// Nuyen, and gear as a whole.
    Gear,
    /// The item with this id.
    Item(String),
    Essence,
    /// The bonded foci together.
    Foci,
    Lifestyle,
    /// The tradition, spells, preparations and rituals.
    Magic,
    /// Adept powers and Power Points.
    Powers,
    /// The free skills of a Magic or Resonance priority.
    FreeSkills,
    /// Complex forms and sprites.
    Resonance,
    /// The books and optional rules to play by.
    Rules,
}

/// Reads as its text, and is written as nothing else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub area: Area,
    pub text: String,
}

impl Problem {
    pub(super) fn of_item(id: &str, text: impl Display) -> Self {
        Self {
            area: Area::Item(id.to_owned()),
            text: tr!("gear `{id}`: {text}", id, text),
        }
    }
}

impl Deref for Problem {
    type Target = str;

    fn deref(&self) -> &str {
        &self.text
    }
}

impl Serialize for Problem {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.text)
    }
}

/// A list of problems under construction.
pub(super) trait Problems {
    fn add(&mut self, area: Area, text: impl Into<String>);

    fn add_all(&mut self, area: Area, texts: impl IntoIterator<Item = String>) {
        for text in texts {
            self.add(area.clone(), text);
        }
    }
}

impl Problems for Vec<Problem> {
    fn add(&mut self, area: Area, text: impl Into<String>) {
        let text = text.into();
        self.push(Problem { area, text });
    }
}
