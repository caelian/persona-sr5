//! A character file: the player's choices only. Derived values and Karma spent
//! are always computed from these and the rules data.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::rules::{
    AdeptPower, Amount, Attribute, AttributeKind, AttributeRef, Effect, LevelRules, Limit,
    LimitRef, MagicOption, MatrixAttribute, MentorKind, MentorPower, MentorSpirit, PoolTarget,
    PowerChoice, Quality, QualityKind, Requirement, Rules, Skill, SkillRef, SkillSet,
    SpellCategory, SpellVersion, Stat, Test, Tradition, Way, chooses_group, chooses_limit,
    chooses_matrix_action, chooses_skill, chooses_spirit,
};

mod check;
mod convert;
mod creation;
mod karma;
mod magic;
mod model;
mod pools;
mod skills;

pub use creation::*;
pub use karma::*;
pub use model::*;
pub use pools::*;

use magic::*;
pub use magic::{
    ADEPT, MENTOR_SPIRIT, MYSTIC_ADEPT, is_way, mentor_grants, mentor_offers_skill,
    power_allows_skill, ritual_spirit,
};
use skills::*;

impl Character {
    pub fn from_toml(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string(self)
    }

    /// The play level's rules; `None` for point-buy, which has no play levels.
    fn level_rules<'a>(&self, rules: &'a Rules) -> Option<&'a LevelRules> {
        match &self.creation {
            Creation::PointBuy { .. } => None,
            Creation::Priority { level, .. } | Creation::SumToTen { level, .. } => {
                Some(&rules.creation.level[&level.unwrap_or(Level::Standard)])
            }
        }
    }

    /// Option id -> choice id to play by: the character's own choices, then its
    /// rulesets'; options in neither stay as written.
    pub fn rule_choices(&self, rules: &Rules) -> Result<BTreeMap<String, String>, Vec<String>> {
        let mut errors = Vec::new();
        // Option id -> (choice id, ruleset id).
        let mut picked: BTreeMap<&str, (&str, &str)> = BTreeMap::new();
        for id in &self.rules.rulesets {
            let Some(ruleset) = rules.rulesets.iter().find(|r| r.id == *id) else {
                errors.push(format!("unknown ruleset `{id}`"));
                continue;
            };
            for (option, choice) in &ruleset.choices {
                if self.rules.choices.contains_key(option) {
                    continue;
                }
                match picked.get(&**option) {
                    None => {
                        picked.insert(option, (choice, id));
                    }
                    Some((other, by)) if *other != choice => errors.push(format!(
                        "rulesets `{by}` and `{id}` disagree on option `{option}`"
                    )),
                    Some(_) => {}
                }
            }
        }
        let mut choices: BTreeMap<String, String> = picked
            .into_iter()
            .map(|(option, (choice, _))| (option.to_owned(), choice.to_owned()))
            .collect();
        for (option, choice) in &self.rules.choices {
            match rules.choice(option, choice) {
                Ok(_) => {
                    choices.insert(option.clone(), choice.clone());
                }
                Err(e) => errors.push(e),
            }
        }
        if errors.is_empty() {
            Ok(choices)
        } else {
            Err(errors)
        }
    }

    /// Whether an entry's `requires` holds; absent = always.
    pub fn meets_requires(&self, rules: &Rules, requires: Option<&Requirement>) -> bool {
        requires.is_none_or(|r| self.meets(rules, r))
    }

    /// Only picked qualities count; no requirement names a granted one yet.
    fn meets(&self, rules: &Rules, requirement: &Requirement) -> bool {
        match requirement {
            Requirement::All(all) => all.iter().all(|r| self.meets(rules, r)),
            Requirement::Any(any) => any.iter().any(|r| self.meets(rules, r)),
            Requirement::Not(r) => !self.meets(rules, r),
            Requirement::Quality(id) => self.qualities.iter().any(|q| q.id == *id),
            Requirement::Metatype(id) => self.metatype == *id,
            Requirement::Magic => self.magic_attribute(rules) == Some(Attribute::Magic),
            Requirement::MagicType(id) => self.magic.as_ref().is_some_and(|m| m.kind == *id),
            Requirement::Aspect(id) => self
                .magic
                .as_ref()
                .is_some_and(|m| m.aspect.as_ref() == Some(id)),
            Requirement::AdeptPower(id) => self
                .magic
                .as_ref()
                .is_some_and(|m| m.powers.iter().any(|p| p.id == *id)),
            Requirement::Skill(id) => self.skill_id_available(rules, id),
        }
    }

    /// Natural maximum after metatype and quality effects, for Magic and Resonance
    /// the creation maximum; `None` for an unknown metatype.
    pub fn attribute_max(&self, rules: &Rules, attribute: Attribute) -> Option<u8> {
        let metatype = rules.metatypes.iter().find(|m| m.id == self.metatype)?;
        let base = match attribute {
            Attribute::Magic | Attribute::Resonance => rules.creation.magic_max,
            _ => metatype.attributes.get(attribute)?.max,
        };
        let bonus = self.modifier(rules, |stat, pick| match stat {
            Stat::AttributeMax(r) => i32::from(names(r, pick, attribute)),
            _ => 0,
        });
        Some((i32::from(base) + bonus).clamp(0, 255) as u8)
    }
}

/// Whether the attribute ref, read for the pick it comes from, is `attribute`.
fn names(r: &AttributeRef, pick: Source, attribute: Attribute) -> bool {
    match r {
        AttributeRef::Fixed(a) => *a == attribute,
        AttributeRef::Chosen => pick.attribute() == Some(attribute),
    }
}

#[cfg(test)]
mod tests;
