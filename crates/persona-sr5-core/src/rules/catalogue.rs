use std::collections::HashMap;
use std::ops::Deref;

use super::*;

pub trait HasId {
    /// What its ids are kept as.
    type Id: ?Sized + AsRef<str>;

    fn id(&self) -> &str;
}

macro_rules! has_id {
    ($id:ty: $($t:ty),*) => {
        $(impl HasId for $t {
            type Id = $id;

            fn id(&self) -> &str {
                &self.id
            }
        })*
    };
}

has_id!(QualityId: Quality);
has_id!(SkillId: Skill);
has_id!(
    str: Book,
    Metatype,
    MagicType,
    SkillGroup,
    KnowledgeSkill,
    ContactRole,
    Organization,
    Condition,
    MatrixAction,
    ResonanceAction,
    Spell,
    Ritual,
    Metamagic,
    Technique,
    MagicalSociety,
    Currency,
    SpellRule,
    RuleCard,
    ComplexForm,
    Sprite,
    SpritePower,
    AdeptPower,
    Element,
    DrakeType,
    DrakePower,
    CritterPower,
    Spirit,
    Tradition,
    MentorSpirit,
    GearFeature,
    Gear,
    Addictive,
    Lifestyle,
    LifestyleOption,
    Entertainment,
    Ruleset
);

/// The entries of a long table in the order of its file, found by id without going through them.
#[derive(Debug)]
pub struct Catalogue<T> {
    entries: Vec<T>,
    /// The place of each id.
    places: HashMap<Box<str>, usize>,
}

#[cfg(test)]
thread_local! {
    /// How many entries were looked up on this thread: a measure of work that is the same on every
    /// computer.
    pub static LOOKUPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl<T: HasId> Catalogue<T> {
    /// The entry with the id, the first one if the file has it twice.
    pub fn by_id(&self, id: &T::Id) -> Option<&T> {
        #[cfg(test)]
        LOOKUPS.set(LOOKUPS.get() + 1);
        let place = *self.places.get(id.as_ref())?;
        Some(&self.entries[place])
    }

    #[cfg(test)]
    pub fn push(&mut self, entry: T) {
        self.entries.push(entry);
        *self = std::mem::take(&mut self.entries).into();
    }
}

impl<T: HasId> From<Vec<T>> for Catalogue<T> {
    fn from(entries: Vec<T>) -> Self {
        let places = entries.iter().enumerate().rev();
        let places = places.map(|(place, entry)| (entry.id().into(), place));
        let places = places.collect();
        Self { entries, places }
    }
}

impl<T> Deref for Catalogue<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.entries
    }
}

/// Only tests change entries, and never an id: `by_id` would still know the old one.
impl<T> std::ops::DerefMut for Catalogue<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.entries
    }
}

impl<'a, T> IntoIterator for &'a Catalogue<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

#[cfg(test)]
mod tests;
