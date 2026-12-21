//! A character file: the player's choices only. Derived values and Karma spent
//! are always computed from these and the rules data.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::rules::{
    AdeptPower, Amount, Attribute, AttributeKind, AttributeRef, Effect, LevelRules, Limit,
    LimitRef, MagicOption, PoolTarget, PowerChoice, QualityKind, Requirement, Rules, Skill,
    SkillRef, SkillSet, SpellVersion, Stat, Test, chooses_group, chooses_limit,
    chooses_matrix_action, chooses_skill,
};

mod check;
mod convert;
mod creation;
mod karma;
mod model;
mod pools;

pub use creation::*;
pub use karma::*;
pub use model::*;
pub use pools::*;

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

    /// Only picked qualities count; no requirement names a granted one yet.
    fn meets(&self, rules: &Rules, requirement: &Requirement) -> bool {
        match requirement {
            Requirement::All(all) => all.iter().all(|r| self.meets(rules, r)),
            Requirement::Any(any) => any.iter().any(|r| self.meets(rules, r)),
            Requirement::Not(r) => !self.meets(rules, r),
            Requirement::Quality(id) => self.qualities.iter().any(|q| q.id == *id),
            Requirement::Metatype(id) => self.metatype == *id,
            Requirement::Magic => self
                .magic
                .as_ref()
                .and_then(|m| rules.magic_types.iter().find(|t| t.id == m.kind))
                .is_some_and(|t| t.attribute == Attribute::Magic),
            Requirement::MagicType(id) => self.magic.as_ref().is_some_and(|m| m.kind == *id),
            Requirement::Aspect(id) => self
                .magic
                .as_ref()
                .is_some_and(|m| m.aspect.as_ref() == Some(id)),
            Requirement::AdeptPower(id) => self
                .magic
                .as_ref()
                .is_some_and(|m| m.powers.iter().any(|p| p.id == *id)),
        }
    }

    /// The magic type's attribute and the rating it starts with: the Priority
    /// option's, or the point-buy one. `None` if mundane, or the type is unknown
    /// or not available at the magic priority.
    pub fn magic_start(&self, rules: &Rules) -> Option<(Attribute, u8)> {
        let magic = self.magic.as_ref()?;
        let kind = rules.magic_types.iter().find(|t| t.id == magic.kind)?;
        let start = match &self.creation {
            Creation::PointBuy { .. } => rules.point_buy.magic_type_rating,
            _ => self.magic_option(rules)?.rating,
        };
        Some((kind.attribute, start))
    }

    /// Spells, preparations and rituals learned.
    pub fn formulae(&self) -> usize {
        self.magic.as_ref().map_or(0, |m| {
            m.spells.len() + m.preparations.len() + m.rituals.len()
        })
    }

    /// Free formulae from the magic option, and the creation cap of Magic x 2,
    /// free ones included (ruling A4).
    pub fn formula_limits(&self, rules: &Rules) -> (usize, usize) {
        let free = self
            .magic_option(rules)
            .map_or(0, |o| usize::from(o.spells));
        let magic = self.attributes.get(&Attribute::Magic).copied().unwrap_or(0);
        (
            free,
            usize::from(magic) * usize::from(rules.creation.spells_per_magic),
        )
    }

    /// Power Points spent on adept powers and available: Magic for adepts, the
    /// bought ones for mystic adepts (Core p.69 / GRW p.69-70).
    pub fn power_points(&self, rules: &Rules) -> (f64, f64) {
        let Some(magic) = &self.magic else {
            return (0.0, 0.0);
        };
        let spent = magic
            .powers
            .iter()
            .filter_map(|pick| {
                let power = rules.adept_powers.iter().find(|p| p.id == pick.id)?;
                let level = pick.level.unwrap_or(1);
                power
                    .cost
                    .or(power.per_level.map(|c| c * f64::from(level)))
                    .or_else(|| {
                        power
                            .levels
                            .get(usize::from(level).checked_sub(1)?)
                            .copied()
                    })
            })
            .sum();
        let available = match magic.kind.as_str() {
            ADEPT => self.attributes.get(&Attribute::Magic).copied().unwrap_or(0),
            MYSTIC_ADEPT => magic.power_points.unwrap_or(0),
            _ => 0,
        };
        (spent, f64::from(available))
    }

    /// The magic priority's option for the magic type; `None` for point-buy,
    /// mundane, or a type not available at that priority.
    pub fn magic_option<'a>(&self, rules: &'a Rules) -> Option<&'a MagicOption> {
        let (Creation::Priority { priorities: p, .. } | Creation::SumToTen { priorities: p, .. }) =
            &self.creation
        else {
            return None;
        };
        rules.priority[&p.magic]
            .magic
            .get(&self.magic.as_ref()?.kind)
    }

    /// The free rating if `id` is one of the Priority option's free skills, else 0.
    pub fn free_skill_rating(&self, rules: &Rules, id: &str) -> u8 {
        let free = self
            .magic
            .as_ref()
            .is_some_and(|m| m.free_skills.iter().any(|s| s == id));
        let choice = self
            .magic_option(rules)
            .and_then(|o| o.free_skills.as_ref());
        choice.filter(|_| free).map_or(0, |c| c.rating)
    }

    /// Whether `id` can join the free skills: the option has room left, and the
    /// skill passes its filter, is available to the magic type and not chosen yet.
    pub fn free_skill_allowed(&self, rules: &Rules, id: &str) -> bool {
        let (Some(magic), Some(choice), Some(skill)) = (
            &self.magic,
            self.magic_option(rules)
                .and_then(|o| o.free_skills.as_ref()),
            rules.skills.iter().find(|s| s.id == id),
        ) else {
            return false;
        };
        magic.free_skills.len() < usize::from(choice.count)
            && !magic.free_skills.iter().any(|s| s == id)
            && choice.allows(skill)
            && self.skill_available(rules, skill)
    }

    /// Whether the character may have the skill: its `requires` and no quality
    /// forbidding it.
    pub fn skill_available(&self, rules: &Rules, skill: &Skill) -> bool {
        self.meets_requires(rules, skill) && self.forbidden_by(rules, skill).is_none()
    }

    /// `skill_available` by id; false for an unknown id.
    pub fn skill_id_available(&self, rules: &Rules, id: &str) -> bool {
        let skill = rules.skills.iter().find(|s| s.id == id);
        skill.is_some_and(|s| self.skill_available(rules, s))
    }

    fn meets_requires(&self, rules: &Rules, skill: &Skill) -> bool {
        skill.requires.as_ref().is_none_or(|r| self.meets(rules, r))
    }

    /// The quality with an effect `hit` is true for.
    fn quality_with<'a>(
        &'a self,
        rules: &'a Rules,
        hit: impl Fn(&Effect, Source) -> bool,
    ) -> Option<&'a str> {
        let mut by = None;
        self.each_effect(rules, |effect, pick| {
            if hit(effect, pick) {
                by = Some(pick.name());
            }
        });
        by
    }

    /// The quality whose `forbid-skills` covers the skill.
    fn forbidden_by<'a>(&'a self, rules: &'a Rules, skill: &Skill) -> Option<&'a str> {
        self.quality_with(
            rules,
            |e, pick| matches!(e, Effect::ForbidSkills(set) if covers(set, pick, skill)),
        )
    }

    /// The quality whose `forbid-groups` covers a member of the group, or whose
    /// `forbid-skills` covers one.
    fn group_forbidden_by<'a>(&'a self, rules: &'a Rules, group: &str) -> Option<&'a str> {
        self.quality_with(rules, |e, pick| {
            matches!(e, Effect::ForbidGroups(set)
                if rules.members(group).any(|s| covers(set, pick, s)))
        })
        .or_else(|| {
            rules
                .members(group)
                .find_map(|s| self.forbidden_by(rules, s))
        })
    }

    /// Whether the character may learn the skill group as a group.
    pub fn group_available(&self, rules: &Rules, group: &str) -> bool {
        self.group_forbidden_by(rules, group).is_none()
    }

    /// Whether a quality makes the skill unaware: no defaulting while unrated.
    fn unaware(&self, rules: &Rules, skill: &Skill) -> bool {
        self.quality_with(
            rules,
            |e, pick| matches!(e, Effect::Unaware(set) if covers(set, pick, skill)),
        )
        .is_some()
    }

    /// The free rating if `group` is the aspected magician's aspect and the
    /// option gives it (checklist Core p.101), else 0.
    pub fn free_group_rating(&self, rules: &Rules, group: &str) -> u8 {
        let aspect = self
            .magic
            .as_ref()
            .is_some_and(|m| m.aspect.as_deref() == Some(group));
        let choice = self
            .magic_option(rules)
            .and_then(|o| o.free_skill_groups.as_ref());
        choice
            .filter(|c| aspect && c.groups.iter().any(|g| g == group))
            .map_or(0, |c| c.rating)
    }

    /// Bought with group points or free from the magic priority, whichever is higher.
    pub fn group_rating(&self, rules: &Rules, group: &str) -> u8 {
        let bought = self.skill_groups.get(group).copied().unwrap_or(0);
        bought.max(self.free_group_rating(rules, group))
    }

    /// Group ratings count for members that are not listed.
    pub fn skill_rating(&self, rules: &Rules, id: &str, detail: Option<&str>) -> u8 {
        if let Some(pick) = self
            .skills
            .iter()
            .find(|p| p.id == id && p.detail.as_deref() == detail)
        {
            return pick.rating;
        }
        rules
            .skills
            .iter()
            .find(|s| s.id == id)
            .and_then(|s| s.group.as_ref())
            .map_or(0, |g| self.group_rating(rules, g))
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

    /// Free native languages: the creation base plus quality effects.
    pub fn native_languages_max(&self, rules: &Rules) -> u8 {
        self.stat(
            rules,
            rules.creation.native_languages,
            Stat::NativeLanguages,
        )
    }

    /// A native language has no rating and counts as 0.
    fn rating_of(&self, rules: &Rules, key: SkillKey) -> u8 {
        match key {
            SkillKey::Active(id, detail) => self.skill_rating(rules, id, detail),
            SkillKey::Knowledge(name) => self
                .knowledge
                .iter()
                .find(|k| k.name == name)
                .and_then(|k| k.rating)
                .unwrap_or(0),
        }
    }

    /// The highest rating the skill may have at creation.
    pub fn skill_max(&self, rules: &Rules, key: SkillKey) -> u8 {
        let base = match key {
            SkillKey::Active(..) => rules.creation.active_skill_max,
            SkillKey::Knowledge(_) => rules.creation.knowledge_skill_max,
        };
        let bonus = self.modifier(rules, |stat, pick| {
            i32::from(match stat {
                Stat::SkillMax(SkillRef::Chosen) => pick.skill_key() == Some(key),
                Stat::SkillMax(SkillRef::Id(id)) => {
                    matches!(key, SkillKey::Active(skill, _) if skill == id)
                }
                _ => false,
            })
        });
        (i32::from(base) + bonus).clamp(0, 255) as u8
    }
}

/// Whether the attribute ref, read for the pick it comes from, is `attribute`.
fn names(r: &AttributeRef, pick: Source, attribute: Attribute) -> bool {
    match r {
        AttributeRef::Fixed(a) => *a == attribute,
        AttributeRef::Chosen => pick.attribute() == Some(attribute),
    }
}

const ADEPT: &str = "adept";

const MYSTIC_ADEPT: &str = "mystic-adept";

/// Why a power can't name this skill, if it can't.
fn power_skill_problem(
    rules: &Rules,
    power: &AdeptPower,
    id: &str,
    detail: Option<&str>,
) -> Option<String> {
    let Some(skill) = rules.skills.iter().find(|s| s.id == id) else {
        return Some(format!("unknown skill `{id}`"));
    };
    if skill.specific != detail.is_some() {
        let problem = if skill.specific {
            "needs a detail"
        } else {
            "takes no detail"
        };
        return Some(format!("skill `{id}` {problem}"));
    }
    let allowed = power
        .skills
        .iter()
        .any(|set| covers(set, Source::Granted, skill))
        && !power.except.contains(&skill.id);
    (!allowed).then(|| format!("skill `{id}` not allowed"))
}

/// Whether the effect's skill set, read for the pick it comes from, holds the skill.
fn covers(set: &SkillSet, pick: Source, skill: &Skill) -> bool {
    match set {
        SkillSet::Group(SkillRef::Id(id)) => skill.group.as_ref() == Some(id),
        SkillSet::Group(SkillRef::Chosen) => {
            skill.group.is_some() && skill.group.as_deref() == pick.group()
        }
        SkillSet::Category(c) => *c == skill.category,
        SkillSet::Knowledge(_) => false,
        SkillSet::Skill(id) => skill.id == *id,
    }
}

/// An effect's amount for its source; only a pick has a rating, level or parts.
fn amount(by: &Amount, source: Source) -> i32 {
    match source {
        Source::Quality(p) => by.at(p.rating, &p.parts),
        Source::Power(p) => by.at_level(p.level),
        Source::Granted => by.at(None, &BTreeMap::new()),
    }
}

#[cfg(test)]
mod tests;
