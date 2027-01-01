//! A character file: the player's choices only. Derived values and Karma spent
//! are always computed from these and the rules data.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::language::{in_sentence, text};
use crate::names::attribute_name;
use crate::rules::{
    ANY_SPIRIT, AdeptPower, Amount, Attribute, AttributeKind, AttributeRef, Category, Dependency,
    Drake, DrakeAttack, DrakePower, DrakeType, Effect, Grade, HARD_TARGETS, LevelRules, Limit,
    LimitRef, MagicOption, MatrixAttribute, MentorKind, MentorPower, MentorSpirit, MentorTest,
    PartOption, PoolTarget, PowerChoice, Quality, QualityId, QualityKind, RUN_FASTER, Repeatable,
    Requirement, Rules, Skill, SkillCategory, SkillId, SkillRef, SkillSet, Spell, SpellCategory,
    SpellVersion, Sprite, Stat, Test, Tradition, Way, chooses_dependency, chooses_group,
    chooses_limit, chooses_matrix_action, chooses_skill, chooses_spirit,
};
use crate::tr;

mod addiction;
mod aids;
mod autosofts;
mod career;
mod check;
mod choices;
mod convert;
mod creation;
mod defending;
mod details;
mod drugs;
mod essence;
mod foci;
mod gear;
mod groups;
mod implants;
mod income;
mod initiation;
mod karma;
mod lifestyles;
mod limbs;
mod magic;
mod matrix;
mod model;
mod modifications;
mod money;
mod network;
mod picked;
mod pools;
mod portrait;
mod problem;
mod programs;
mod reputation;
mod skills;
mod skillsofts;
mod spirits;
mod sprites;
mod toxins;
mod vehicles;
mod virtual_reality;
mod weapons;

pub use addiction::Habit;
pub use autosofts::{Autopilot, AutopilotTest, VehicleMatrix};
pub(crate) use career::changed_part;
pub use career::{Advance, Bill, Career, Entry, InPlay, Income, Toll, Trade};
pub use creation::*;
pub use defending::{Defending, DefenseWay};
pub use details::unknown_detail;
pub use essence::{ESSENCE_MAX, Essence};
pub use foci::Foci;
pub(crate) use foci::{WAY_DISCOUNT, focus_force};
pub use gear::{Availability, WornArmor};
pub use karma::*;
pub use lifestyles::{
    CategoryLevel, CostPart, Fatigue, LifestyleCost, LifestylePoints, PERMANENT_MONTHS,
    ResponseTime, lifestyle_option,
};
pub(crate) use limbs::LIMB_ATTRIBUTE;
pub use limbs::{LIMB_ATTRIBUTES, LimbTest, TestLimbs};
pub use matrix::MatrixPersona;
pub use model::*;
pub use modifications::WeaponModification;
pub(crate) use money::signed;
pub use money::{Money, OwnRate};
pub use network::DeviceDefense;
pub use picked::Picked;
pub use pools::*;
pub use portrait::Portrait;
#[cfg(test)]
pub(crate) use portrait::plain_portrait;
pub use problem::{Area, Problem};
pub use programs::Agent;
pub use reputation::CLEARING_COST;
pub use toxins::ToxinValues;
pub use vehicles::FactoryPart;
pub use virtual_reality::{SimMode, VirtualReality};
pub use weapons::{AttackValues, Control, Mounted, Striking, Unarmed, UnarmedKind};

pub(crate) use initiation::gift_category;
use magic::*;
pub use magic::{
    ADEPT, ActivePower, Attack, FreePower, MENTOR_SPIRIT, MYSTIC_ADEPT, is_mastery, is_way,
    mentor_offers_skill, power_allows_skill, power_cost,
};
pub(crate) use magic::{IMPROVED_ABILITY, LATENT_DRACOMORPHOSIS, ritual_spirit};
use problem::Problems;
use skills::*;

impl Character {
    pub fn from_toml(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    /// [`from_toml`](Self::from_toml) with an error that names the line for the user.
    pub fn parse(text: &str) -> Result<Self, String> {
        Self::from_toml(text).map_err(|e| {
            let start = e.span().map_or(0, |span| span.start);
            let before = text.get(..start).unwrap_or_default();
            let line = before.matches('\n').count() + 1;
            tr!(
                "not a valid character file, line {line}: {error}",
                line,
                error = e.message()
            )
        })
    }

    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string(self)
    }

    pub fn without_portrait(&self) -> Self {
        Character {
            portrait: None,
            ..self.clone()
        }
    }

    /// The play level's rules; `None` for point-buy, which has no play levels.
    fn level_rules<'a>(&self, rules: &'a Rules) -> Option<&'a LevelRules> {
        let level = self.creation.level()?;
        Some(&rules.creation.level[&level])
    }

    /// Option id -> choice id to play by: the character's own choices, then its
    /// rulesets', then its profile's; options in none are played as usual.
    pub fn rule_choices(&self, rules: &Rules) -> Result<BTreeMap<String, String>, Vec<String>> {
        let (choices, errors) = self.known_choices(rules);
        if errors.is_empty() {
            Ok(choices)
        } else {
            Err(errors)
        }
    }

    /// The [`rule_choices`](Self::rule_choices) that resolve, and what is wrong with the others.
    pub(crate) fn known_choices(&self, rules: &Rules) -> (BTreeMap<String, String>, Vec<String>) {
        let mut errors = Vec::new();
        // Option id -> (choice id, ruleset id).
        let mut picked: BTreeMap<&str, (&str, &str)> = BTreeMap::new();
        for id in &self.rules.rulesets {
            let Some(ruleset) = rules.rulesets.iter().find(|r| r.id == *id) else {
                errors.push(tr!("unknown ruleset `{id}`", id));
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
                    Some((other, by)) if *other != choice => errors.push(tr!(
                        "rulesets `{by}` and `{id}` disagree on option `{option}`",
                        by,
                        id,
                        option
                    )),
                    Some(_) => {}
                }
            }
        }
        let mut choices: BTreeMap<String, String> = picked
            .into_iter()
            .map(|(option, (choice, _))| (option.to_owned(), choice.to_owned()))
            .collect();
        let inherited: Vec<_> = self
            .rules
            .profile
            .iter()
            .flat_map(|p| &p.choices)
            .filter(|(o, _)| !choices.contains_key(*o) && !self.rules.choices.contains_key(*o))
            .collect();
        for (option, choice) in self.rules.choices.iter().chain(inherited) {
            match rules.choice(option, choice) {
                Ok(_) => {
                    choices.insert(option.clone(), choice.clone());
                }
                Err(e) => errors.push(e),
            }
        }
        (choices, errors)
    }

    /// Follows `profile` without a change to the rules played by: what differs becomes
    /// the character's own.
    pub fn keep_rules_under(&mut self, rules: &Rules, profile: Profile) {
        // One that is gone from the rules must not take the others with it.
        let choices = |c: &Self| c.known_choices(rules).0;
        let (old, old_choices) = (self.rules.clone(), choices(self));
        let new_books = profile.books.clone();
        self.rules.profile = Some(profile);
        for book in old.profile_books().iter().chain(&new_books) {
            if self.rules.allows(book) != old.allows(book) {
                self.rules.allow_book(book, old.allows(book));
            }
        }
        let new_choices = choices(self);
        for option in &rules.options {
            let [was, now] = [&old_choices, &new_choices]
                .map(|c| c.get(&option.id).map_or(option.usual(), String::as_str));
            if was != now {
                self.rules.choices.insert(option.id.clone(), was.to_owned());
            }
        }
    }

    /// Takes over the profile as it is now. When that would change the rules played by, it
    /// keeps them as its own; the answer is what they are when the profile's are used.
    pub fn meet_profile(&mut self, rules: &Rules, profile: Profile) -> Option<RuleChoices> {
        let followed = RuleChoices {
            profile: Some(profile.clone()),
            ..self.rules.clone()
        };
        self.keep_rules_under(rules, profile);
        (self.rules != followed).then_some(followed)
    }

    /// Whether an entry's `requires` holds; absent = always.
    pub fn meets_requires(&self, rules: &Rules, requires: Option<&Requirement>) -> bool {
        requires.is_none_or(|r| self.meets(rules, r, Terms::default()))
    }

    /// Whether the adept may buy the power: those of qi foci are no prerequisites for it
    /// (ruling, user 2026-12-24).
    pub fn may_buy_power(&self, rules: &Rules, power: &AdeptPower) -> bool {
        self.meets_beside(rules, power, &self.own_powers())
    }

    /// Whether the power's `requires` holds with these powers.
    fn meets_beside(&self, rules: &Rules, power: &AdeptPower, powers: &[ActivePower]) -> bool {
        let terms = Terms {
            powers: Some(powers),
            ..Terms::default()
        };
        let requires = power.requires.as_ref();
        requires.is_none_or(|r| self.meets(rules, r, terms))
    }

    /// Whether the `requires` of the quality and its chosen options hold at the pick's rating.
    pub fn meets_quality(&self, rules: &Rules, quality: &Quality, pick: &QualityPick) -> bool {
        let options = quality.chosen_options(&pick.parts);
        let requires = options.map(|o| o.requires.as_ref());
        std::iter::once(quality.requires.as_ref())
            .chain(requires)
            .all(|r| self.meets_at(rules, quality, pick, r))
    }

    /// Whether the option of a karma part is open to the character.
    pub fn may_choose(&self, rules: &Rules, option: &PartOption) -> bool {
        option.allowed(&self.rules) && self.meets_requires(rules, option.requires.as_ref())
    }

    /// Whether what the quality or an option of it `requires` holds at the pick's rating.
    fn meets_at(
        &self,
        rules: &Rules,
        quality: &Quality,
        pick: &QualityPick,
        requires: Option<&Requirement>,
    ) -> bool {
        let tradition = self.magic.as_ref().and_then(|m| m.tradition.as_ref());
        let eased = quality
            .mastery
            .as_ref()
            .is_some_and(|m| tradition.is_some_and(|t| m.traditions.contains(t)));
        // Masteries need permanent powers, a mentor's included, not those of qi foci (ruling,
        // user 2026-12-24).
        let own = quality.mastery.as_ref().map(|_| self.own_powers());
        let terms = Terms {
            rating: pick.rating.unwrap_or(1),
            // FA p.31 / VK p.33.
            relief: if eased { 2 } else { 0 },
            powers: own.as_deref(),
            ..Terms::default()
        };
        requires.is_none_or(|r| self.meets(rules, r, terms))
    }

    /// Of the granted qualities only those the metatype and the tradition bring count. What
    /// another brings is asked for by the name of that one, as the SIN of Ex-Con is.
    fn meets(&self, rules: &Rules, requirement: &Requirement, terms: Terms) -> bool {
        match requirement {
            Requirement::All(all) => all.iter().all(|r| self.meets(rules, r, terms)),
            Requirement::Any(any) => any.iter().any(|r| self.meets(rules, r, terms)),
            Requirement::Not(r) => !self.meets(rules, r, terms),
            Requirement::Quality(id) => {
                let metatype = rules.metatype(&self.metatype).map(|m| &m.effects);
                let tradition = self.tradition(rules).map(|t| &t.effects);
                let mut own = metatype.into_iter().chain(tradition);
                self.qualities.iter().any(|q| q.id == *id)
                    || terms.ways.contains(&id)
                    || own.any(|effects| grants(rules, effects, id))
            }
            Requirement::QualityOption { id, options } => {
                let mut picks = self.qualities.iter().filter(|q| q.id == *id);
                picks.any(|q| q.parts.values().any(|o| options.contains(o)))
            }
            Requirement::Metatype(id) => {
                let own = rules.metatype(&self.metatype);
                self.metatype == *id || own.is_some_and(|m| m.variant_of.as_ref() == Some(id))
            }
            Requirement::Magic => self.magic_attribute(rules) == Some(Attribute::Magic),
            Requirement::MagicType(id) => {
                self.magic.as_ref().is_some_and(|m| m.kind == *id) && !self.burned_out(rules)
            }
            Requirement::Tradition(id) => self
                .magic
                .as_ref()
                .is_some_and(|m| m.tradition.as_ref() == Some(id)),
            Requirement::Attribute { id, min } => self.natural(rules, *id) >= *min,
            Requirement::Aspect(id) => self
                .magic
                .as_ref()
                .is_some_and(|m| m.aspect.as_ref() == Some(id)),
            Requirement::AdeptPower(id) => {
                let has = |powers: &[ActivePower]| powers.iter().any(|p| p.pick.id == *id);
                terms
                    .powers
                    .map_or_else(|| has(&self.active_powers(rules)), has)
            }
            Requirement::Metamagic(id) => {
                let before = terms.initiations.unwrap_or(self.initiations());
                before.iter().any(|i| i.metamagic == *id)
            }
            Requirement::Initiate => !terms.initiations.unwrap_or(self.initiations()).is_empty(),
            Requirement::Ritual(id) => self.rituals(rules).iter().any(|r| r.id == *id),
            Requirement::Spirit(id) => {
                let spirit = rules.spirits.iter().find(|s| s.id == *id);
                let tradition = self.tradition(rules).and_then(|t| t.spirits.as_ref());
                tradition
                    .zip(spirit)
                    .is_some_and(|(own, spirit)| own.include(spirit))
            }
            Requirement::Gear(id) => {
                let mut picks = self.gear.iter().flat_map(GearPick::all);
                picks.any(|p| p.id == *id) || self.echoed_rating(rules, id) > 0
            }
            Requirement::GearOf(category) => {
                let mut picks = self.gear.iter().flat_map(GearPick::all);
                picks.any(|p| p.gear(rules).is_some_and(|g| g.category == *category))
            }
            Requirement::DrakePower(id) => self
                .drake(rules)
                .is_some_and(|(pick, _)| pick.drake_powers.contains_key(id)),
            Requirement::Skill(id) => self.skill_id_available(rules, id),
            Requirement::SkillRating {
                id,
                min,
                specializations,
            } => {
                let min = terms.min(min);
                let rating = self.skill_rating(rules, id, None);
                let specialized = self
                    .skills
                    .iter()
                    .filter(|p| p.id == *id)
                    .flat_map(|p| &p.specializations)
                    .any(|s| specializations.contains(s));
                if specializations.is_empty() || specialized {
                    rating >= min
                } else {
                    rating >= min.saturating_add(2)
                }
            }
            Requirement::KnowledgeRating { id, min } => {
                let min = terms.min(min);
                min == 0
                    || self
                        .knowledge
                        .iter()
                        .any(|k| k.rating.is_some_and(|r| r >= min) && k.name.id() == Some(id))
            }
            Requirement::AcademicSkills { count, min } => {
                let min = terms.min(&[*min]);
                let academic = |k: &&KnowledgePick| {
                    k.kind == KnowledgeKind::Academic && k.rating.is_some_and(|r| r >= min)
                };
                self.knowledge.iter().filter(academic).count() >= *count
            }
            Requirement::SpellsOf { category, count } => {
                let of = |s: &Spell, id: &String| s.category == *category && s.id == *id;
                self.spells_known(|id| rules.spells.iter().any(|s| of(s, id))) >= *count
            }
            Requirement::SpellsAmong { ids, count } => {
                self.spells_known(|id| ids.contains(id)) >= *count
            }
            Requirement::Essence(min) => self.essence(rules) >= Essence::points(*min),
            Requirement::RatingMax(max) => terms.rating <= *max,
            Requirement::NotorietyMax(max) => {
                i32::from(self.notoriety(rules).total()) <= i32::from(*max)
            }
            Requirement::FakeSin(min) => {
                let mut picks = self.gear.iter().flat_map(GearPick::all);
                picks.any(|p| p.is_fake_sin() && !p.burned && p.rating.unwrap_or(1) >= *min)
            }
            Requirement::LegalAugmentations => !self
                .gear
                .iter()
                .any(|p| p.has_illegal_implant(rules, false)),
            Requirement::Contact(min) => self
                .contacts
                .iter()
                .any(|c| c.organization.is_none() && c.connection >= *min),
            Requirement::Unavailable => false,
        }
    }

    /// Learned spells `wanted` is true for, each version on its own.
    fn spells_known(&self, wanted: impl Fn(&String) -> bool) -> usize {
        let spells = self.magic.iter().flat_map(|m| &m.spells);
        spells.filter(|s| wanted(&s.id)).count()
    }

    /// The rating an attribute starts from: the metatype's minimum, or the magic type's
    /// start; `None` for one the character doesn't have.
    pub fn attribute_start(&self, rules: &Rules, attribute: Attribute) -> Option<u8> {
        if matches!(attribute, Attribute::Magic | Attribute::Resonance) {
            let (own, start) = self.magic_start(rules)?;
            return (own == attribute).then_some(start);
        }
        let metatype = rules.metatype(&self.metatype)?;
        Some(metatype.attributes.get(attribute)?.min)
    }

    /// Natural maximum after metatype and quality effects, for Magic and Resonance
    /// the creation maximum less the Essence loss, and the grade of initiation or submersion
    /// on top (Core p.257, p.325 / GRW p.256, p.324); `None` for an unknown metatype.
    pub(crate) fn attribute_max(&self, rules: &Rules, attribute: Attribute) -> Option<u8> {
        let metatype = rules.metatype(&self.metatype)?;
        let base = match attribute {
            Attribute::Magic | Attribute::Resonance => rules.creation.magic_max,
            _ => metatype.attributes.get(attribute)?.max,
        };
        let grade = match attribute {
            Attribute::Magic | Attribute::Resonance => self.initiate_grade(),
            _ => 0,
        };
        let bonus = self.modifier(rules, |stat, pick| match stat {
            Stat::AttributeMax(r) => i32::from(names(r, pick, attribute)),
            _ => 0,
        });
        let loss = match attribute {
            Attribute::Magic | Attribute::Resonance => self.essence_loss(rules),
            _ => 0,
        };
        // No quality lowers one of the others below 1 (RF p.156, SL-DE p.133).
        let min = match attribute {
            Attribute::Magic | Attribute::Resonance => 0,
            _ => 1,
        };
        Some((i32::from(base) + i32::from(grade) + bonus - i32::from(loss)).clamp(min, 255) as u8)
    }
}

/// What a requirement is read for: the quality's level, and how much lower its
/// skill ratings are for the character.
#[derive(Clone, Copy)]
struct Terms<'a> {
    rating: u8,
    relief: u8,
    /// The adept powers that count; absent = the active ones.
    powers: Option<&'a [ActivePower<'a>]>,
    /// The grades of initiation that count; absent = all.
    initiations: Option<&'a [Initiation]>,
    /// Ways that count though the character has left them.
    ways: &'a [&'a QualityId],
}

impl Default for Terms<'_> {
    fn default() -> Self {
        Terms {
            rating: 1,
            relief: 0,
            powers: None,
            initiations: None,
            ways: &[],
        }
    }
}

impl Terms<'_> {
    /// The rating needed out of a minimum per level.
    fn min(self, per_level: &[u8]) -> u8 {
        let level = usize::from(self.rating.max(1)) - 1;
        let min = per_level.get(level).or(per_level.last());
        min.map_or(0, |m| m.saturating_sub(self.relief))
    }
}

/// Whether the effects bring the quality, by themselves or by one they grant.
fn grants(rules: &Rules, effects: &[Effect], id: &QualityId) -> bool {
    effects.iter().any(|e| {
        let Effect::Grant { quality, .. } = e else {
            return false;
        };
        let granted = rules.qualities.iter().find(|q| q.id == *quality);
        quality == id || granted.is_some_and(|q| grants(rules, &q.effects, id))
    })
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
