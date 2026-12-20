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

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Character {
    pub name: String,
    pub metatype: String,
    pub creation: Creation,
    /// The pick from the "Magic or Resonance" column, technomancers included;
    /// absent for a mundane character.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magic: Option<Magic>,
    /// Final natural ratings.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<Attribute, u8>,
    /// Ranks above the metatype minimum bought with attribute (or special attribute) points.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attribute_points: BTreeMap<Attribute, u8>,
    /// Group ratings bought with skill group points.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub skill_groups: BTreeMap<String, u8>,
    #[serde(default, rename = "skill", skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<SkillPick>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub knowledge: Vec<KnowledgePick>,
    #[serde(default, rename = "contact", skip_serializing_if = "Vec::is_empty")]
    pub contacts: Vec<Contact>,
    #[serde(default, rename = "quality", skip_serializing_if = "Vec::is_empty")]
    pub qualities: Vec<QualityPick>,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(tag = "method", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Creation {
    PointBuy {
        /// Rejected by `creation_report`; kept for a house-rules overlay.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level: Option<Level>,
    },
    Priority {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level: Option<Level>,
        priorities: Priorities,
    },
    SumToTen {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level: Option<Level>,
        priorities: Priorities,
    },
}

#[derive(Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Magic {
    #[serde(rename = "type")]
    pub kind: String,
    /// The skill group an aspected magician uses; at Priority also the free
    /// skill group, at the option's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aspect: Option<String>,
    /// Skill ids the Priority option gives at its rating; each needs one
    /// `[[skill]]` entry, whose rating may go higher.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub free_skills: Vec<String>,
    /// Power Points a mystic adept buys with Karma.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_points: Option<u8>,
    #[serde(default, rename = "spell", skip_serializing_if = "Vec::is_empty")]
    pub spells: Vec<Formula>,
    /// Alchemical versions, learned apart from the spells (Core p.305 / GRW p.304).
    #[serde(default, rename = "preparation", skip_serializing_if = "Vec::is_empty")]
    pub preparations: Vec<Formula>,
    #[serde(default, rename = "ritual", skip_serializing_if = "Vec::is_empty")]
    pub rituals: Vec<RitualPick>,
    #[serde(default, rename = "power", skip_serializing_if = "Vec::is_empty")]
    pub powers: Vec<PowerPick>,
}

/// A learned spell; `attribute` or `detail` names the version for spells
/// that have one.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Formula {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute: Option<Attribute>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RitualPick {
    pub id: String,
}

/// An adept power; the choice field matches the power's `choice`, `detail`
/// also names an exotic skill.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct PowerPick {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute: Option<Attribute>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<Limit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// Play level; absent means standard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Street,
    Standard,
    Prime,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Priorities {
    pub metatype: Priority,
    pub attributes: Priority,
    pub magic: Priority,
    pub skills: Priority,
    pub resources: Priority,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub enum Priority {
    A,
    B,
    C,
    D,
    E,
}

/// A skill's total rating; ranks not from `points` are bought with Karma.
#[derive(Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct SkillPick {
    pub id: String,
    /// What a "(specific)" skill applies to, e.g. the exotic weapon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    pub rating: u8,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub points: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub specializations: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom_specializations: Vec<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub specialization_points: u8,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct KnowledgePick {
    pub name: String,
    pub kind: KnowledgeKind,
    /// Absent for a native language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub points: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub native: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum KnowledgeKind {
    Street,
    Academic,
    Professional,
    Interest,
    Language,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Contact {
    pub name: String,
    pub connection: u8,
    pub loyalty: u8,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct QualityPick {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    /// Karma part name -> the chosen option id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub parts: BTreeMap<String, String>,
    /// The pick for a `choose` effect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute: Option<Attribute>,
    /// Levels per limit for a `chosen` limit effect, adding up to the rating.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub limits: BTreeMap<Limit, u8>,
    /// The active skill a quality's `chosen` skill effects apply to; `detail` names
    /// the specific skill for exotic ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill: Option<String>,
    /// The knowledge or language skill, by name, instead of `skill`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub knowledge: Option<String>,
    /// The skill group a quality's `chosen` group effects apply to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// The Matrix action a quality's `chosen` action effects apply to.
    #[serde(
        default,
        rename = "matrix-action",
        skip_serializing_if = "Option::is_none"
    )]
    pub matrix_action: Option<String>,
    /// Free text for picks the data does not type yet, e.g. an allergen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// An active skill with its exotic detail, or a knowledge or language skill by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillKey<'a> {
    Active(&'a str, Option<&'a str>),
    Knowledge(&'a str),
}

impl QualityPick {
    /// The skill the pick names, if any.
    pub fn skill_key(&self) -> Option<SkillKey<'_>> {
        match (&self.skill, &self.knowledge) {
            (Some(id), _) => Some(SkillKey::Active(id, self.detail.as_deref())),
            (None, Some(name)) => Some(SkillKey::Knowledge(name)),
            (None, None) => None,
        }
    }
}

impl SkillPick {
    fn label(&self) -> String {
        match &self.detail {
            Some(detail) => format!("skill `{}` ({detail})", self.id),
            None => format!("skill `{}`", self.id),
        }
    }
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}

impl Character {
    pub fn from_toml(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string(self)
    }

    /// Unknown ids and malformed picks. Budgets and rating limits are not checked here.
    pub fn check(&self, rules: &Rules) -> Vec<String> {
        let mut errors = Vec::new();
        let points_allowed = !matches!(self.creation, Creation::PointBuy { .. });
        let points_error = |what: &str| format!("{what}: points need priority or sum-to-ten");

        let metatype = rules.metatypes.iter().find(|m| m.id == self.metatype);
        if metatype.is_none() {
            errors.push(format!("unknown metatype `{}`", self.metatype));
        }
        match &self.magic {
            None => {
                for attribute in self.attributes.keys().chain(self.attribute_points.keys()) {
                    if matches!(attribute, Attribute::Magic | Attribute::Resonance) {
                        errors.push(format!("{attribute:?}: needs a magic type"));
                    }
                }
            }
            Some(magic) => match rules.magic_types.iter().find(|t| t.id == magic.kind) {
                None => errors.push(format!("unknown magic type `{}`", magic.kind)),
                Some(kind) => {
                    let name = format!("magic type `{}`", kind.id);
                    match &magic.aspect {
                        None if !kind.aspects.is_empty() => {
                            errors.push(format!("{name}: needs an aspect"));
                        }
                        Some(a) if !kind.aspects.contains(a) => {
                            errors.push(format!("{name}: cannot take aspect `{a}`"));
                        }
                        _ => {}
                    }
                    if !self.attributes.contains_key(&kind.attribute) {
                        errors.push(format!("{:?}: missing", kind.attribute));
                    }
                    for other in [Attribute::Magic, Attribute::Resonance] {
                        if other != kind.attribute
                            && (self.attributes.contains_key(&other)
                                || self.attribute_points.contains_key(&other))
                        {
                            errors.push(format!("{other:?}: not with {name}"));
                        }
                    }
                    if !points_allowed && !magic.free_skills.is_empty() {
                        errors.push(format!("{name}: free skills need priority or sum-to-ten"));
                    }
                }
            },
        }
        // Distinct (ruling A3).
        let free_skills = self.magic.as_ref().map_or(&[][..], |m| &m.free_skills);
        for (i, id) in free_skills.iter().enumerate() {
            let name = format!("free skill `{id}`");
            if !rules.skills.iter().any(|s| s.id == *id) {
                errors.push(format!("unknown {name}"));
            } else if free_skills[..i].contains(id) {
                errors.push(format!("{name}: listed twice"));
            } else if self.skills.iter().filter(|p| p.id == *id).count() != 1 {
                errors.push(format!("{name}: needs exactly one [[skill]] entry"));
            }
        }
        if let Some(magic) = &self.magic {
            for (list, picks) in [
                ("spell", &magic.spells),
                ("preparation", &magic.preparations),
            ] {
                for (i, pick) in picks.iter().enumerate() {
                    let name = format!("{list} `{}`", pick.id);
                    let Some(spell) = rules.spells.iter().find(|s| s.id == pick.id) else {
                        errors.push(format!("unknown {name}"));
                        continue;
                    };
                    if picks[..i].contains(pick) {
                        errors.push(format!("{name}: listed twice"));
                    }
                    // Core p.287-288 / GRW p.281, p.293.
                    let problem = match (spell.version, pick.attribute, &pick.detail) {
                        (None, None, None) => None,
                        (None, ..) => Some("takes no version"),
                        (Some(SpellVersion::Attribute), Some(a), None)
                            if a != Attribute::Edge && NATURAL.contains(&a) =>
                        {
                            None
                        }
                        (Some(SpellVersion::Attribute), ..) => {
                            Some("needs a physical or mental `attribute`")
                        }
                        (Some(SpellVersion::Detail), None, Some(d)) if !d.trim().is_empty() => None,
                        (Some(SpellVersion::Detail), ..) => Some("needs a `detail`"),
                    };
                    if let Some(problem) = problem {
                        errors.push(format!("{name}: {problem}"));
                    }
                }
            }
            for (i, pick) in magic.rituals.iter().enumerate() {
                let id = &pick.id;
                if !rules.rituals.iter().any(|r| r.id == *id) {
                    errors.push(format!("unknown ritual `{id}`"));
                } else if magic.rituals[..i].contains(pick) {
                    errors.push(format!("ritual `{id}`: listed twice"));
                }
            }
            for (i, pick) in magic.powers.iter().enumerate() {
                let name = format!("power `{}`", pick.id);
                let Some(power) = rules.adept_powers.iter().find(|p| p.id == pick.id) else {
                    errors.push(format!("unknown {name}"));
                    continue;
                };
                let choice = |p: &PowerPick| PowerPick {
                    level: None,
                    ..p.clone()
                };
                if magic.powers[..i].iter().any(|p| choice(p) == choice(pick)) {
                    errors.push(format!("{name}: listed twice"));
                }
                match (pick.level, power.cost.is_some(), power.levels.len()) {
                    (None, true, _) => {}
                    (Some(_), true, _) => errors.push(format!("{name}: takes no level")),
                    (Some(level), false, 0) if level > 0 => {}
                    (Some(level), false, n) if (1..=n).contains(&usize::from(level)) => {}
                    (_, false, 0) => errors.push(format!("{name}: needs a level")),
                    (_, false, n) => errors.push(format!("{name}: needs a level from 1 to {n}")),
                }
                let given = [
                    (PowerChoice::Attribute, pick.attribute.is_some()),
                    (PowerChoice::Skill, pick.skill.is_some()),
                    (PowerChoice::Limit, pick.limit.is_some()),
                    (
                        PowerChoice::Detail,
                        pick.detail.is_some() && pick.skill.is_none(),
                    ),
                ];
                let only_wanted = given
                    .iter()
                    .all(|&(c, set)| set == (power.choice == Some(c)));
                let message = match power.choice {
                    None => "takes no choice",
                    // Core p.309 / GRW p.308-309.
                    Some(PowerChoice::Attribute) => "needs a Physical `attribute`",
                    Some(PowerChoice::Skill) => "needs a `skill`",
                    Some(PowerChoice::Limit) => "needs a `limit`",
                    Some(PowerChoice::Detail) => "needs a `detail`",
                };
                let physical = AttributeKind::Physical.attributes();
                let bad_attribute = pick.attribute.is_some_and(|a| !physical.contains(&a));
                let blank = pick.skill.is_none()
                    && pick.detail.as_deref().is_some_and(|d| d.trim().is_empty());
                let problem = if !only_wanted || bad_attribute || blank {
                    Some(message.to_owned())
                } else {
                    let skill = pick.skill.as_deref();
                    skill.and_then(|id| {
                        power_skill_problem(rules, power, id, pick.detail.as_deref())
                    })
                };
                if let Some(problem) = problem {
                    errors.push(format!("{name}: {problem}"));
                }
            }
        }
        if let Some((attribute, start)) = self.magic_start(rules) {
            let rating = self.attributes.get(&attribute).copied().unwrap_or(0);
            let points = self.attribute_points.get(&attribute).copied().unwrap_or(0);
            if points > rating.saturating_sub(start) {
                errors.push(format!(
                    "{attribute:?}: more points than ranks above the starting rating"
                ));
            }
        }
        if let Some(metatype) = metatype {
            for attribute in NATURAL {
                let range = metatype.attributes.get(attribute).unwrap();
                let Some(&rating) = self.attributes.get(&attribute) else {
                    errors.push(format!("{attribute:?}: missing"));
                    continue;
                };
                if rating < range.min {
                    errors.push(format!(
                        "{attribute:?}: below metatype minimum {}",
                        range.min
                    ));
                }
                let points = self.attribute_points.get(&attribute).copied().unwrap_or(0);
                if points > rating.saturating_sub(range.min) {
                    errors.push(format!(
                        "{attribute:?}: more points than ranks above minimum"
                    ));
                }
            }
        }
        if !points_allowed && !self.attribute_points.is_empty() {
            errors.push(points_error("attribute-points"));
        }

        for (id, &rating) in &self.skill_groups {
            if !rules.skill_groups.iter().any(|g| g.id == *id) {
                errors.push(format!("unknown skill group `{id}`"));
            }
            let free = self.free_group_rating(rules, id);
            if rating < free {
                errors.push(format!("skill group `{id}`: below its free rating {free}"));
            }
        }
        if !points_allowed && !self.skill_groups.is_empty() {
            errors.push(points_error("skill-groups"));
        }
        for (i, pick) in self.skills.iter().enumerate() {
            let name = pick.label();
            let Some(skill) = rules.skills.iter().find(|s| s.id == pick.id) else {
                errors.push(format!("unknown {name}"));
                continue;
            };
            if self.skills[..i]
                .iter()
                .any(|p| p.id == pick.id && p.detail == pick.detail)
            {
                errors.push(format!("{name}: listed twice"));
            }
            if skill.specific != pick.detail.is_some() {
                errors.push(if skill.specific {
                    format!("{name}: needs a detail")
                } else {
                    format!("{name}: takes no detail")
                });
            }
            for s in &pick.specializations {
                if !skill.specializations.contains(s) {
                    errors.push(format!("{name}: unknown specialization `{s}`"));
                }
            }
            let group = skill
                .group
                .as_ref()
                .map_or(0, |g| self.group_rating(rules, g));
            if pick.rating < group {
                errors.push(format!("{name}: below its group rating {group}"));
            }
            let free = self.free_skill_rating(rules, &pick.id);
            if pick.rating < free {
                errors.push(format!("{name}: below its free rating {free}"));
            }
            if pick.points > pick.rating.saturating_sub(group.max(free)) {
                errors.push(format!("{name}: more points than ranks"));
            }
            let specializations = pick.specializations.len() + pick.custom_specializations.len();
            if usize::from(pick.specialization_points) > specializations {
                errors.push(format!(
                    "{name}: more specialization points than specializations"
                ));
            }
            if !points_allowed && (pick.points > 0 || pick.specialization_points > 0) {
                errors.push(points_error(&name));
            }
        }

        for k in &self.knowledge {
            let name = format!("knowledge `{}`", k.name);
            match (k.native, k.rating) {
                (true, _) if k.kind != KnowledgeKind::Language => {
                    errors.push(format!("{name}: only a language can be native"));
                }
                (true, Some(_)) => errors.push(format!("{name}: a native language has no rating")),
                (true, None) if k.points > 0 => {
                    errors.push(format!("{name}: more points than ranks"))
                }
                (false, None | Some(0)) => errors.push(format!("{name}: needs a rating")),
                (false, Some(rating)) if k.points > rating => {
                    errors.push(format!("{name}: more points than ranks"));
                }
                _ => {}
            }
        }

        for c in &self.contacts {
            if c.connection == 0 || c.loyalty == 0 {
                errors.push(format!(
                    "contact `{}`: connection and loyalty start at 1",
                    c.name
                ));
            }
        }

        for (i, pick) in self.qualities.iter().enumerate() {
            let name = format!("quality `{}`", pick.id);
            let Some(quality) = rules.qualities.iter().find(|q| q.id == pick.id) else {
                errors.push(format!("unknown {name}"));
                continue;
            };
            if quality.ratings.is_empty()
                && self.qualities[..i]
                    .iter()
                    .any(|q| q.id == pick.id && (!quality.repeatable || q.parts == pick.parts))
            {
                errors.push(format!("{name}: listed twice"));
            }
            match pick.rating {
                None if !quality.ratings.is_empty() => {
                    errors.push(format!("{name}: needs a rating"))
                }
                Some(r) if r == 0 || usize::from(r) > quality.ratings.len() => {
                    errors.push(format!(
                        "{name}: rating {r} not in 1-{}",
                        quality.ratings.len()
                    ));
                }
                _ => {}
            }
            let parts_valid = pick.parts.len() == quality.karma_parts.len()
                && pick.parts.iter().all(|(part, chosen)| {
                    quality
                        .karma_parts
                        .get(part)
                        .is_some_and(|options| options.iter().any(|o| o.id == *chosen))
                });
            if !parts_valid {
                errors.push(format!(
                    "{name}: `parts` must name one option for each karma part"
                ));
            }
            let choices = quality.effects.iter().find_map(|e| match e {
                Effect::Choose { attribute, .. } => Some(attribute),
                _ => None,
            });
            match (choices, pick.attribute) {
                (Some(_), None) => errors.push(format!("{name}: needs an attribute")),
                (Some(choices), Some(a)) if !choices.contains(&a) => {
                    errors.push(format!("{name}: cannot choose {a:?}"));
                }
                (None, Some(_)) => errors.push(format!("{name}: takes no attribute")),
                _ => {}
            }
            let splits = chooses_limit(&quality.effects);
            let levels: u32 = pick.limits.values().map(|n| u32::from(*n)).sum();
            if splits && levels != u32::from(pick.rating.unwrap_or(0)) {
                errors.push(format!("{name}: `limits` must add up to the rating"));
            } else if !splits && !pick.limits.is_empty() {
                errors.push(format!("{name}: takes no limits"));
            }
            match (
                chooses_skill(&quality.effects),
                &pick.skill,
                &pick.knowledge,
            ) {
                (true, None, None) => errors.push(format!("{name}: needs a skill")),
                (true, Some(_), Some(_)) => {
                    errors.push(format!("{name}: names both a skill and a knowledge skill"))
                }
                (false, None, None) => {}
                (false, ..) => errors.push(format!("{name}: takes no skill")),
                (true, Some(id), None) => match rules.skills.iter().find(|s| s.id == *id) {
                    None => errors.push(format!("{name}: unknown skill `{id}`")),
                    Some(s) if s.specific && pick.detail.is_none() => {
                        errors.push(format!("{name}: skill `{id}` needs a detail"))
                    }
                    Some(s) if !s.specific && pick.detail.is_some() => {
                        errors.push(format!("{name}: skill `{id}` takes no detail"))
                    }
                    Some(_) => {}
                },
                (true, None, Some(known)) => {
                    if !self.knowledge.iter().any(|k| k.name == *known) {
                        errors.push(format!("{name}: no knowledge skill `{known}`"));
                    }
                }
            }
            match (chooses_group(&quality.effects), &pick.group) {
                (true, None) => errors.push(format!("{name}: needs a skill group")),
                (false, Some(_)) => errors.push(format!("{name}: takes no skill group")),
                (true, Some(id)) if !rules.skill_groups.iter().any(|g| g.id == *id) => {
                    errors.push(format!("{name}: unknown skill group `{id}`"))
                }
                _ => {}
            }
            match (chooses_matrix_action(&quality.effects), &pick.matrix_action) {
                (true, None) => errors.push(format!("{name}: needs a Matrix action")),
                (false, Some(_)) => errors.push(format!("{name}: takes no Matrix action")),
                // Core p.72 + p.80 / GRW p.85 + p.92: only actions with a test.
                (true, Some(id)) => match rules.matrix_actions.iter().find(|a| a.id == *id) {
                    None => errors.push(format!("{name}: unknown Matrix action `{id}`")),
                    Some(a) if a.test.is_none() => {
                        errors.push(format!("{name}: Matrix action `{id}` has no test"))
                    }
                    Some(_) => {}
                },
                (false, None) => {}
            }
        }
        errors
    }

    /// Creation limits for every method, the Priority letters and pools, and the
    /// point-buy budgets.
    pub fn creation_report(&self, rules: &Rules) -> CreationReport {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        let limits = &rules.creation;
        // Play levels modify the Priority system only (Core p.64, GRW p.100).
        if matches!(self.creation, Creation::PointBuy { level: Some(_) }) {
            errors.push("point-buy has no play levels".to_owned());
        }

        if let Creation::Priority { priorities: p, .. } | Creation::SumToTen { priorities: p, .. } =
            &self.creation
        {
            let letters = [p.metatype, p.attributes, p.magic, p.skills, p.resources];
            if matches!(self.creation, Creation::Priority { .. }) {
                // Core p.65 / GRW p.66.
                let mut seen = BTreeSet::new();
                let twice: BTreeSet<_> = letters.iter().filter(|l| !seen.insert(*l)).collect();
                for letter in twice {
                    errors.push(format!("priority {letter:?}: chosen more than once"));
                }
            } else {
                let cost: u8 = letters
                    .iter()
                    .map(|l| rules.priority[l].sum_to_ten_cost)
                    .sum();
                let total = limits.sum_to_ten_total;
                if cost > total {
                    errors.push(format!(
                        "Sum to Ten: {cost} points spent, {total} available"
                    ));
                } else if cost < total {
                    warnings.push(format!("Sum to Ten: {} points unspent", total - cost));
                }
            }
            if !rules.priority[&p.metatype]
                .special_attribute_points
                .contains_key(&self.metatype)
            {
                errors.push(format!(
                    "metatype `{}`: not available at priority {:?}",
                    self.metatype, p.metatype
                ));
            }
            let options = &rules.priority[&p.magic].magic;
            match &self.magic {
                Some(m)
                    if rules.magic_types.iter().any(|t| t.id == m.kind)
                        && !options.contains_key(&m.kind) =>
                {
                    errors.push(format!(
                        "magic type `{}`: not available at priority {:?}",
                        m.kind, p.magic
                    ));
                }
                None if !options.is_empty() => {
                    warnings.push(format!(
                        "magic priority {:?}: no magic type chosen",
                        p.magic
                    ));
                }
                _ => {}
            }
            if let (Some(magic), Some(option)) = (&self.magic, self.magic_option(rules)) {
                let name = format!("magic type `{}`", magic.kind);
                let choice = option.free_skills.as_ref();
                let count = usize::from(choice.map_or(0, |c| c.count));
                let chosen = magic.free_skills.len();
                if chosen > count {
                    errors.push(format!("{name}: {chosen} free skills, at most {count}"));
                } else if chosen < count {
                    warnings.push(format!("{name}: {chosen} of {count} free skills chosen"));
                }
                for id in &magic.free_skills {
                    let skill = rules.skills.iter().find(|s| s.id == *id);
                    if let (Some(c), Some(s)) = (choice, skill)
                        && !c.allows(s)
                    {
                        errors.push(format!("free skill `{id}`: not allowed for {name}"));
                    }
                }
            }
        }

        if let Some(metatype) = rules.metatypes.iter().find(|m| m.id == self.metatype) {
            let mut at_max = Vec::new();
            for (&attribute, &rating) in &self.attributes {
                if let Some(max) = self.attribute_max(rules, attribute)
                    && rating > max
                {
                    errors.push(format!("{attribute:?}: above maximum {max}"));
                }
                // Measured against the metatype maximum: GRW p.101 counts one
                // above it with Exceptional Attribute as at the maximum too.
                // Magic and Resonance have none and are exempt (Core p.66 / GRW p.67).
                if let Some(natural) = metatype.attributes.get(attribute)
                    && attribute != Attribute::Edge
                    && rating >= natural.max
                {
                    at_max.push(format!("{attribute:?}"));
                }
            }
            if at_max.len() > 1 {
                errors.push(format!(
                    "only one physical or mental attribute may be at its natural maximum: {}",
                    at_max.join(", ")
                ));
            }
        }
        // GRW p.66 starts at the priority rating, Core p.65 at 0; DE wins.
        if let Some((attribute, start)) = self.magic_start(rules)
            && let Some(&rating) = self.attributes.get(&attribute)
            && rating < start
        {
            errors.push(format!("{attribute:?}: below starting rating {start}"));
        }

        let group_max = limits.active_skill_max;
        for (id, &rating) in &self.skill_groups {
            if rating > group_max {
                errors.push(format!("skill group `{id}`: above {group_max}"));
            }
        }
        for pick in &self.skills {
            let max = self.skill_max(rules, SkillKey::Active(&pick.id, pick.detail.as_deref()));
            if pick.rating > max {
                errors.push(format!("{}: above {max}", pick.label()));
            }
            // Core p.89 + p.129 / GRW p.72 + p.129, also for Karma in step seven. RF and
            // SL-DE are silent, so point-buy follows the general rule (user, 2026-12-19).
            if pick.specializations.len() + pick.custom_specializations.len() > 1 {
                errors.push(format!(
                    "{}: only one specialization at creation",
                    pick.label()
                ));
            }
        }

        for pick in &self.knowledge {
            let max = self.skill_max(rules, SkillKey::Knowledge(&pick.name));
            if pick.rating.is_some_and(|r| r > max) {
                errors.push(format!("knowledge `{}`: above {max}", pick.name));
            }
        }

        // Core p.89 + p.91 / GRW p.75: one free native language, a second with Bilingual.
        let natives = self.knowledge.iter().filter(|k| k.native).count();
        let natives_max = usize::from(self.native_languages_max(rules));
        if natives > natives_max {
            errors.push(format!(
                "native languages: {natives}, at most {natives_max}"
            ));
        } else if natives == 0 {
            warnings.push("no native language".to_owned());
        }

        for pick in &self.qualities {
            let Some(quality) = rules.qualities.iter().find(|q| q.id == pick.id) else {
                continue;
            };
            if quality
                .requires
                .as_ref()
                .is_some_and(|r| !self.meets(rules, r))
            {
                errors.push(format!("quality `{}`: requirements not met", pick.id));
            }
            if let (Some(min), Some(key)) = (quality.skill_min, pick.skill_key())
                && self.rating_of(rules, key) < min
            {
                errors.push(format!("quality `{}`: skill rated below {min}", pick.id));
            }
        }

        // Magical and Resonance skills per magic type, Core p.69 + p.89 + p.142-143 /
        // GRW p.70 + p.75 + p.142-143 (rulings A8-A12 in skills.toml).
        let who = self
            .magic
            .as_ref()
            .map_or("mundanes".to_owned(), |m| m.kind.clone());
        let unavailable = |s: &Skill| !self.meets_requires(rules, s);
        for pick in self.skills.iter().filter(|p| p.rating > 0) {
            let Some(s) = rules.skills.iter().find(|s| s.id == pick.id) else {
                continue;
            };
            if unavailable(s) {
                errors.push(format!("{}: not available to {who}", pick.label()));
            } else if let Some(q) = self.forbidden_by(rules, s) {
                errors.push(format!("{}: ruled out by `{q}`", pick.label()));
            }
        }
        for (id, _) in self.skill_groups.iter().filter(|&(_, &r)| r > 0) {
            if rules.members(id).any(unavailable) {
                errors.push(format!("skill group `{id}`: not available to {who}"));
            }
        }
        for g in &rules.skill_groups {
            if self.group_rating(rules, &g.id) > 0
                && let Some(q) = self.group_forbidden_by(rules, &g.id)
            {
                errors.push(format!("skill group `{}`: ruled out by `{q}`", g.id));
            }
        }
        // Core p.81 / GRW p.92: never a group the character could not use anyway.
        for pick in &self.qualities {
            if let Some(g) = &pick.group
                && rules.members(g).any(unavailable)
            {
                errors.push(format!(
                    "quality `{}`: skill group `{g}` not available to {who}",
                    pick.id
                ));
            }
        }
        // Ruling (user): Codeslinger and Codeblock only on actions the character can take.
        for id in self
            .qualities
            .iter()
            .filter_map(|p| p.matrix_action.as_ref())
        {
            let test = rules.matrix_actions.iter().find(|a| a.id == *id);
            if let Some(t) = test.and_then(|a| a.test.as_ref())
                && !self.attributes.contains_key(&t.attribute)
            {
                errors.push(format!("matrix action `{id}`: not available to {who}"));
            }
        }
        if let Some(magic) = &self.magic {
            // Ruling (user): each list needs the skill that uses it.
            let lists = [
                ("spells", magic.spells.len(), "spellcasting"),
                ("preparations", magic.preparations.len(), "alchemy"),
                ("rituals", magic.rituals.len(), "ritual-spellcasting"),
            ];
            for (list, count, skill) in lists {
                if count > 0 && !self.skill_id_available(rules, skill) {
                    errors.push(format!("{list}: skill `{skill}` not available to {who}"));
                }
            }
            let learned = self.formulae();
            let (free, max) = self.formula_limits(rules);
            if learned > max {
                errors.push(format!(
                    "spells, rituals and preparations: {learned}, at most {max}"
                ));
            }
            if learned < free {
                warnings.push(format!("{learned} of {free} free spells chosen"));
            }

            let magic_rating = self.attributes.get(&Attribute::Magic).copied().unwrap_or(0);
            if !magic.powers.is_empty() && !matches!(magic.kind.as_str(), ADEPT | MYSTIC_ADEPT) {
                errors.push(format!("adept powers: not available to {who}"));
            }
            match magic.power_points {
                Some(_) if magic.kind != MYSTIC_ADEPT => {
                    errors.push("power-points: only mystic adepts buy Power Points".to_owned())
                }
                Some(points) if points > magic_rating => errors.push(format!(
                    "power points: {points}, at most Magic {magic_rating}"
                )),
                _ => {}
            }
            for pick in &magic.powers {
                let Some(level) = pick.level else { continue };
                if level > magic_rating {
                    errors.push(format!(
                        "power `{}`: level {level}, at most Magic {magic_rating}",
                        pick.id
                    ));
                }
                // Core p.309 / GRW p.311; the rating is the natural one (ruling Q3, user).
                if let ("improved-ability", Some(id)) = (pick.id.as_str(), &pick.skill) {
                    let rating = self.skill_rating(rules, id, pick.detail.as_deref());
                    let max = rating.div_ceil(2);
                    if level > max {
                        errors.push(format!(
                            "power `improved-ability`: level {level}, at most {max} for `{id}` rated {rating}"
                        ));
                    }
                }
            }
            let (spent, available) = self.power_points(rules);
            if spent > available {
                errors.push(format!(
                    "Power Points: {spent} spent, {available} available"
                ));
            } else if spent < available {
                warnings.push(format!("Power Points: {} unspent", available - spent));
            }
        }

        for c in &self.contacts {
            if u16::from(c.connection) + u16::from(c.loyalty) > limits.contact_karma_max {
                errors.push(format!(
                    "contact `{}`: more than {} Karma",
                    c.name, limits.contact_karma_max
                ));
            }
        }

        let karma = self.karma(rules);
        for (kind, spent, max) in [
            (
                "positive",
                karma.positive_qualities,
                limits.positive_quality_karma_max,
            ),
            (
                "negative",
                karma.negative_qualities,
                limits.negative_quality_karma_max,
            ),
        ] {
            if spent > u32::from(max) {
                errors.push(format!("{kind} qualities: {spent} Karma, at most {max}"));
            }
        }

        for Pool {
            name,
            used,
            available,
            exact,
        } in self.pools(rules)
        {
            if used > available || (exact && used < available) {
                errors.push(format!("{name}: {used} spent, {available} available"));
            } else if used < available {
                warnings.push(format!("{name}: {} unspent", available - used));
            }
        }

        // Core p.88: group points can't raise single skills, nor skill points a
        // bought group; it can only be broken with Karma in step seven. The free
        // aspect group counts as bought (ruling, user 2026-12-19).
        if matches!(
            self.creation,
            Creation::Priority { .. } | Creation::SumToTen { .. }
        ) {
            for pick in &self.skills {
                let group = rules
                    .skills
                    .iter()
                    .find(|s| s.id == pick.id)
                    .and_then(|s| s.group.as_ref())
                    .filter(|g| self.group_rating(rules, g) > 0);
                if let Some(group) = group
                    && (pick.points > 0 || pick.specialization_points > 0)
                {
                    errors.push(format!(
                        "{}: points can't raise the bought group `{group}`",
                        pick.label()
                    ));
                }
            }
        }

        let level = self.level_rules(rules);
        let (spent, budget) = self.karma_budget(rules);
        let unspent = budget - spent;
        if unspent < 0 {
            errors.push(format!("Karma: {spent} spent, {budget} available"));
        }
        match level {
            // RF p.65 / SL-DE p.149: none carries over.
            None if unspent > 0 => {
                warnings.push(format!("Karma: {unspent} unspent, lost after creation"));
            }
            Some(level) => {
                let carry = i64::from(limits.karma_carry_over_max);
                if unspent > carry {
                    warnings.push(format!("Karma: {unspent} unspent, only {carry} carry over"));
                }
                let pool = budget + i64::from(karma.negative_qualities)
                    - i64::from(karma.positive_qualities);
                if pool > i64::from(level.karma_pool_max) {
                    errors.push(format!(
                        "Karma pool: {pool}, at most {} (starting + negative - positive qualities)",
                        level.karma_pool_max
                    ));
                }
            }
            None => {}
        }
        CreationReport { errors, warnings }
    }

    /// Creation points used and available: the Priority/Sum to Ten pools, then
    /// the free knowledge points (every method).
    pub fn pools(&self, rules: &Rules) -> Vec<Pool> {
        let a = |attribute| u32::from(self.attributes.get(&attribute).copied().unwrap_or(0));
        let free = (a(Attribute::Intuition) + a(Attribute::Logic))
            * u32::from(rules.creation.knowledge_points_per_attribute);
        let knowledge: u32 = self.knowledge.iter().map(|k| u32::from(k.points)).sum();
        let mut knowledge_used = knowledge;
        let mut pools = Vec::new();

        if let Creation::Priority { priorities: p, .. } | Creation::SumToTen { priorities: p, .. } =
            &self.creation
        {
            let attribute_points = |special: bool| -> u32 {
                self.attribute_points
                    .iter()
                    .filter(|(a, _)| {
                        matches!(a, Attribute::Edge | Attribute::Magic | Attribute::Resonance)
                            == special
                    })
                    .map(|(_, &n)| u32::from(n))
                    .sum()
            };
            // Core p.66 / GRW p.67: unspent special attribute points disappear.
            if let Some(&available) = rules.priority[&p.metatype]
                .special_attribute_points
                .get(&self.metatype)
            {
                pools.push(Pool {
                    name: "special attribute points",
                    used: attribute_points(true),
                    available: u32::from(available),
                    exact: false,
                });
            }
            // Core p.88: knowledge beyond the free points costs skill points.
            knowledge_used = knowledge.min(free);
            let skill_points = knowledge - knowledge_used
                + self
                    .skills
                    .iter()
                    .map(|pick| {
                        let factor = self.skill_cost(rules, &pick.id).points;
                        u32::from(pick.points) * factor + u32::from(pick.specialization_points)
                    })
                    .sum::<u32>();
            // Core p.66 / p.88, GRW p.67: every point must be spent.
            let row = &rules.priority;
            for (name, used, available) in [
                (
                    "attribute points",
                    attribute_points(false),
                    row[&p.attributes].attribute_points,
                ),
                ("skill points", skill_points, row[&p.skills].skill_points),
                (
                    "skill group points",
                    self.skill_groups
                        .iter()
                        .map(|(g, &r)| {
                            u32::from(r.saturating_sub(self.free_group_rating(rules, g)))
                        })
                        .sum(),
                    row[&p.skills].skill_group_points,
                ),
            ] {
                pools.push(Pool {
                    name,
                    used,
                    available: u32::from(available),
                    exact: true,
                });
            }
        }

        pools.push(Pool {
            name: "free knowledge points",
            used: knowledge_used,
            available: free,
            exact: false,
        });
        pools
    }

    /// Karma spent and available. Contacts cost only beyond the free Charisma
    /// allowance; negative qualities give Karma back.
    pub fn karma_budget(&self, rules: &Rules) -> (i64, i64) {
        let karma = self.karma(rules);
        let (budget, contact_rate) = match self.level_rules(rules) {
            None => (
                rules.point_buy.starting_karma,
                rules.point_buy.contact_karma_per_charisma,
            ),
            Some(level) => (level.starting_karma, level.contact_karma_per_charisma),
        };
        let charisma = self.attributes.get(&Attribute::Charisma).copied();
        let free_contacts = u32::from(charisma.unwrap_or(0)) * u32::from(contact_rate);
        // ponytail: gear Karma joins the sum in stage 9.
        let spent = i64::from(
            karma.metatype
                + karma.magic_type
                + karma.attributes
                + karma.spells
                + karma.power_points
                + karma.active_skills
                + karma.specializations
                + karma.knowledge
                + karma.contacts.saturating_sub(free_contacts)
                + karma.positive_qualities,
        ) - i64::from(karma.negative_qualities);
        (spent, i64::from(budget))
    }

    /// Switches a point-buy character to Priority or Sum to Ten: picks the letters
    /// whose points cover the most of its Karma and writes those points. A magic
    /// type takes a letter that offers it at no more than its rating (value: the
    /// type's Karma and the free ranks), else E; free skills are left to the user.
    /// On a tie the better Resources letter wins. Other methods are left alone.
    pub fn convert_from_point_buy(&mut self, rules: &Rules, sum_to_ten: bool) {
        let Creation::PointBuy { level } = self.creation else {
            return;
        };
        let row = |l: Priority| &rules.priority[&l];
        let rate = rules.point_buy.attribute;
        let edge = self.attribute_items(rules, &[Attribute::Edge]);
        let natural: Vec<_> = NATURAL
            .into_iter()
            .filter(|&a| a != Attribute::Edge)
            .collect();
        let attributes = self.attribute_items(rules, &natural);
        let attribute =
            LETTERS.map(|l| knapsack(&attributes, usize::from(row(l).attribute_points)));

        // (letter, value, magic attribute and its special-point items, free aspect group)
        let mut choices = Vec::new();
        let kind = self
            .magic
            .as_ref()
            .and_then(|m| rules.magic_types.iter().find(|t| t.id == m.kind));
        if let (Some(magic), Some(kind)) = (&self.magic, kind) {
            let rating = self.attributes.get(&kind.attribute).copied().unwrap_or(0);
            let karma = rules.point_buy.magic_type_karma.get(&kind.id);
            for l in LETTERS {
                let Some(option) = row(l).magic.get(&kind.id) else {
                    continue;
                };
                let free_group = option
                    .free_skill_groups
                    .as_ref()
                    .zip(magic.aspect.as_deref())
                    .filter(|(c, aspect)| c.groups.iter().any(|g| g == aspect))
                    .map(|(c, aspect)| (aspect, c.rating));
                // Free group ranks must not add to what the character has.
                let covered = free_group.is_none_or(|(g, r)| {
                    rules.members(g).all(|s| {
                        self.skills
                            .iter()
                            .any(|p| p.id == s.id && p.detail.is_none() && p.rating >= r)
                    })
                });
                if option.rating > rating || !covered {
                    continue;
                }
                let value = karma.map_or(0, |&k| u32::from(k))
                    + steps(rules.point_buy.magic_type_rating, option.rating, rate);
                let items: Vec<_> = (0..=rating - option.rating)
                    .map(|p| {
                        (
                            usize::from(p),
                            steps(option.rating, option.rating + p, rate),
                        )
                    })
                    .collect();
                choices.push((l, value, Some((kind.attribute, items)), free_group));
            }
        }
        if choices.is_empty() {
            choices.push((Priority::E, 0, None, None));
        }
        let special: Vec<_> = choices
            .iter()
            .map(|(_, _, magic, _)| {
                let mut items = edge.clone();
                items.extend(magic.iter().map(|(_, i)| i.clone()));
                LETTERS.map(|l| {
                    let points = row(l).special_attribute_points.get(&self.metatype)?;
                    Some(knapsack(&items, usize::from(*points)))
                })
            })
            .collect();
        let skill: Vec<_> = choices
            .iter()
            .map(|&(_, _, _, free)| {
                LETTERS.map(|l| {
                    let r = row(l);
                    self.skill_plan(rules, r.skill_points, r.skill_group_points, free)
                })
            })
            .collect();

        let mut best: Option<((u32, Reverse<Priority>), usize, Priorities)> = None;
        for (c, m, a, s) in (0..choices.len()).flat_map(|c| {
            LETTERS.into_iter().flat_map(move |m| {
                LETTERS
                    .into_iter()
                    .flat_map(move |a| LETTERS.into_iter().map(move |s| (c, m, a, s)))
            })
        }) {
            let (magic, magic_value, ..) = choices[c];
            let resources = if sum_to_ten {
                let cost: u8 = [m, a, s, magic]
                    .map(|l| row(l).sum_to_ten_cost)
                    .iter()
                    .sum();
                rules
                    .creation
                    .sum_to_ten_total
                    .checked_sub(cost)
                    .and_then(|rest| {
                        LETTERS
                            .into_iter()
                            .find(|&l| row(l).sum_to_ten_cost == rest)
                    })
            } else {
                let used = [m, a, s, magic];
                let distinct = BTreeSet::from(used).len() == used.len();
                LETTERS
                    .into_iter()
                    .find(|l| !used.contains(l))
                    .filter(|_| distinct)
            };
            let (Some(resources), Some((meta, _))) = (resources, &special[c][m as usize]) else {
                continue;
            };
            let value = magic_value + meta + attribute[a as usize].0 + skill[c][s as usize].value;
            let key = (value, Reverse(resources));
            if best.as_ref().is_none_or(|(k, ..)| key > *k) {
                let priorities = Priorities {
                    metatype: m,
                    attributes: a,
                    magic,
                    skills: s,
                    resources,
                };
                best = Some((key, c, priorities));
            }
        }
        let Some((_, c, p)) = best else { return };

        self.creation = match sum_to_ten {
            false => Creation::Priority {
                level,
                priorities: p,
            },
            true => Creation::SumToTen {
                level,
                priorities: p,
            },
        };
        let (_, special_points) = special[c][p.metatype as usize]
            .as_ref()
            .expect("checked above");
        let special_attributes = [Attribute::Edge]
            .into_iter()
            .chain(choices[c].2.as_ref().map(|(a, _)| *a));
        let picks = natural
            .iter()
            .copied()
            .zip(&attribute[p.attributes as usize].1);
        self.attribute_points = picks
            .chain(special_attributes.zip(special_points))
            .filter(|(_, n)| **n > 0)
            .map(|(a, &n)| (a, n as u8))
            .collect();
        let plan = &skill[c][p.skills as usize];
        self.skill_groups = plan.groups.iter().cloned().collect();
        for (pick, &(points, specialization_points)) in self.skills.iter_mut().zip(&plan.points) {
            pick.points = points;
            pick.specialization_points = specialization_points;
        }
        // Members at the group rating need no entry unless specialized.
        let in_group: Vec<_> = self
            .skills
            .iter()
            .map(|pick| {
                let skill = rules.skills.iter().find(|s| s.id == pick.id)?;
                let rating = self.group_rating(rules, skill.group.as_ref()?);
                (rating > 0).then_some(rating)
            })
            .collect();
        let mut in_group = in_group.into_iter();
        self.skills.retain(|pick| {
            let in_group = in_group.next().flatten();
            !(pick.detail.is_none()
                && in_group == Some(pick.rating)
                && pick.specializations.is_empty()
                && pick.custom_specializations.is_empty())
        });
    }

    /// Knapsack items for attribute points: option `p` puts `p` points on the
    /// lowest ranks above the metatype minimum.
    fn attribute_items(&self, rules: &Rules, attributes: &[Attribute]) -> Vec<Vec<(usize, u32)>> {
        let metatype = rules.metatypes.iter().find(|m| m.id == self.metatype);
        attributes
            .iter()
            .map(|&a| {
                let min = metatype
                    .and_then(|m| m.attributes.get(a))
                    .map_or(0, |r| r.min);
                let rating = self.attributes.get(&a).copied().unwrap_or(0).max(min);
                (0..=rating - min)
                    .map(|p| {
                        (
                            usize::from(p),
                            steps(min, min + p, rules.point_buy.attribute),
                        )
                    })
                    .collect()
            })
            .collect()
    }

    /// Skill and group points placed to save the most Karma at Priority rates.
    /// A group is bought at its lowest member's rating, only when every member is listed.
    /// `free` is the aspect group the magic priority gives, with its rating.
    fn skill_plan(
        &self,
        rules: &Rules,
        points: u16,
        group_points: u16,
        free: Option<(&str, u8)>,
    ) -> SkillPlan {
        let rate = rules.point_buy.active_skill;
        let free_rating = |g: &str| free.filter(|&(f, _)| f == g).map_or(0, |(_, r)| r);
        let candidates: Vec<(&str, u8)> = rules
            .skill_groups
            .iter()
            .filter_map(|g| {
                let ratings: Option<Vec<u8>> = rules
                    .members(&g.id)
                    .map(|s| {
                        let pick = self
                            .skills
                            .iter()
                            .find(|p| p.id == s.id && p.detail.is_none());
                        pick.map(|p| p.rating)
                    })
                    .collect();
                let lowest = ratings?.into_iter().min()?;
                (lowest > free_rating(&g.id) && self.group_available(rules, &g.id))
                    .then_some((g.id.as_str(), lowest))
            })
            .collect();
        let group_of = |pick: &SkillPick| {
            let skill = rules.skills.iter().find(|s| s.id == pick.id)?;
            skill.group.as_deref().filter(|_| pick.detail.is_none())
        };

        // ponytail: every subset of complete groups, 2^n; fine while n stays small.
        let mut best = SkillPlan::default();
        for mask in 0..1u32 << candidates.len() {
            let bought: Vec<(&str, u8)> = (0..candidates.len())
                .filter(|i| mask & 1 << i != 0)
                .map(|i| candidates[i])
                .collect();
            let cost: u16 = bought
                .iter()
                .map(|&(g, r)| u16::from(r - free_rating(g)))
                .sum();
            if cost > group_points {
                continue;
            }
            let mut value = 0;
            let items: Vec<Vec<(usize, u32)>> = self
                .skills
                .iter()
                .map(|pick| {
                    let cost = self.skill_cost(rules, &pick.id);
                    // Members of a bought or free group take no points (Core p.88, ruling A7).
                    if let Some(g) = group_of(pick) {
                        let bought = bought.iter().find(|&&(b, _)| b == g).map(|&(_, r)| r);
                        let base = bought.unwrap_or(free_rating(g));
                        if base > 0 {
                            value += cost.karma * steps(0, base, rate);
                            return vec![(0, 0)];
                        }
                    }
                    let specs = pick.specializations.len() + pick.custom_specializations.len();
                    (0..=pick.rating)
                        .flat_map(|p| {
                            (0..=specs).map(move |q| {
                                let karma = cost.karma * steps(0, p, rate)
                                    + q as u32
                                        * u32::from(rules.point_buy.specialization)
                                        * cost.specializations;
                                (usize::from(p) * cost.points as usize + q, karma)
                            })
                        })
                        .collect()
                })
                .collect();
            let (covered, options) = knapsack(&items, usize::from(points));
            if mask == 0 || value + covered > best.value {
                best = SkillPlan {
                    value: value + covered,
                    groups: bought.iter().map(|&(g, r)| (g.to_string(), r)).collect(),
                    points: self
                        .skills
                        .iter()
                        .zip(options)
                        .map(|(pick, o)| {
                            let specs =
                                pick.specializations.len() + pick.custom_specializations.len() + 1;
                            ((o / specs) as u8, (o % specs) as u8)
                        })
                        .collect(),
                };
            }
        }
        best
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

    /// Karma per line at the advancement rates (Core p.103-107). Ranks from points
    /// are free and come first. Unknown ids cost nothing; run `check` first.
    pub fn karma(&self, rules: &Rules) -> Karma {
        let rates = &rules.point_buy;
        let point_buy = matches!(self.creation, Creation::PointBuy { .. });
        let mut karma = Karma::default();
        if point_buy {
            karma.metatype = rates
                .metatype_karma
                .get(&self.metatype)
                .copied()
                .map_or(0, u32::from);
            karma.magic_type = self
                .magic
                .as_ref()
                .and_then(|m| rates.magic_type_karma.get(&m.kind))
                .map_or(0, |&k| u32::from(k));
        }
        let (free, _) = self.formula_limits(rules);
        karma.spells = u32::try_from(self.formulae().saturating_sub(free)).unwrap_or(u32::MAX)
            * u32::from(rates.spell);
        karma.power_points = self
            .magic
            .as_ref()
            .and_then(|m| m.power_points)
            .map_or(0, |p| u32::from(p) * u32::from(rates.power_point));

        for &attribute in self.attributes.keys() {
            karma.attributes += self.attribute_karma(rules, attribute);
        }

        for pick in &self.skills {
            let Some(skill) = rules.skills.iter().find(|s| s.id == pick.id) else {
                continue;
            };
            let base = skill
                .group
                .as_ref()
                .map_or(0, |g| self.group_rating(rules, g))
                .max(self.free_skill_rating(rules, &pick.id));
            let cost = self.skill_cost(rules, &skill.id);
            karma.active_skills += cost.karma
                * steps(
                    base.saturating_add(pick.points),
                    pick.rating,
                    rates.active_skill,
                );
            let specializations = pick.specializations.len() + pick.custom_specializations.len();
            karma.specializations += (specializations as u32)
                .saturating_sub(u32::from(pick.specialization_points))
                * u32::from(rates.specialization)
                * cost.specializations;
        }
        // Point-buy creation only: RF p.64 says it works like Character Advancement,
        // so a group is bought up to its lowest member, then members are raised
        // alone, whichever split is cheapest. Career mode (stage 10) does not re-split.
        if point_buy {
            for group in &rules.skill_groups {
                if !self.group_available(rules, &group.id) {
                    continue;
                }
                let ratings: Option<Vec<(u8, u32)>> = rules
                    .members(&group.id)
                    .map(|s| {
                        let pick = self.skills.iter().find(|p| p.id == s.id)?;
                        Some((pick.rating, self.skill_cost(rules, &s.id).karma))
                    })
                    .collect();
                let Some(ratings) = ratings else { continue };
                let alone = |from| -> u32 {
                    ratings
                        .iter()
                        .map(|&(r, factor)| factor * steps(from, r, rates.active_skill))
                        .sum()
                };
                let factor = self
                    .cost(rules, |set, pick| {
                        rules.members(&group.id).any(|s| covers(set, pick, s))
                    })
                    .karma;
                let lowest = ratings.iter().map(|&(r, _)| r).min().unwrap_or(0);
                let best = (0..=lowest)
                    .map(|k| factor * steps(0, k, rates.skill_group) + alone(k))
                    .min()
                    .unwrap_or(0);
                karma.active_skills -= alone(0) - best;
            }
        }

        for k in self.knowledge.iter().filter(|k| !k.native) {
            let factor = self
                .cost(
                    rules,
                    |set, _| matches!(set, SkillSet::Knowledge(kinds) if kinds.contains(&k.kind)),
                )
                .karma;
            karma.knowledge +=
                factor * steps(k.points, k.rating.unwrap_or(0), rates.knowledge_skill);
        }
        for c in &self.contacts {
            karma.contacts += u32::from(c.connection) + u32::from(c.loyalty);
        }

        for pick in &self.qualities {
            let Some(quality) = rules.qualities.iter().find(|q| q.id == pick.id) else {
                continue;
            };
            let cost = quality.karma.unwrap_or_else(|| {
                let rated = pick
                    .rating
                    .and_then(|r| quality.ratings.get(usize::from(r).checked_sub(1)?));
                let parts = pick
                    .parts
                    .iter()
                    .filter_map(|(part, chosen)| {
                        let options = quality.karma_parts.get(part)?;
                        options.iter().find(|o| o.id == *chosen)
                    })
                    .map(|o| o.karma)
                    .sum::<u16>();
                rated.copied().unwrap_or(parts)
            });
            match quality.kind {
                QualityKind::Positive => karma.positive_qualities += u32::from(cost),
                QualityKind::Negative => karma.negative_qualities += u32::from(cost),
            }
        }
        karma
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

    /// Karma for one attribute's ranks above its start plus points. The start is
    /// the metatype minimum, or the magic type's rating for Magic and Resonance.
    pub fn attribute_karma(&self, rules: &Rules, attribute: Attribute) -> u32 {
        let start = match self.magic_start(rules) {
            Some((a, start)) if a == attribute => Some(start),
            _ => rules
                .metatypes
                .iter()
                .find(|m| m.id == self.metatype)
                .and_then(|m| m.attributes.get(attribute))
                .map(|range| range.min),
        };
        let Some(start) = start else { return 0 };
        let rating = self.attributes.get(&attribute).copied().unwrap_or(0);
        let points = self.attribute_points.get(&attribute).copied().unwrap_or(0);
        steps(
            start.saturating_add(points),
            rating,
            rules.point_buy.attribute,
        )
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

    /// The factors of the `cost` effects whose skill set `covers` is true for.
    fn cost(&self, rules: &Rules, covers: impl Fn(&SkillSet, Source) -> bool) -> CostFactors {
        let mut cost = CostFactors::ONE;
        self.each_effect(rules, |effect, pick| {
            if let Effect::Cost {
                skills,
                factor,
                skill_points,
                specializations,
            } = effect
                && covers(skills, pick)
            {
                let factor = u32::from(*factor);
                cost.karma *= factor;
                if *skill_points {
                    cost.points *= factor;
                }
                if *specializations {
                    cost.specializations *= factor;
                }
            }
        });
        cost
    }

    fn skill_cost(&self, rules: &Rules, id: &str) -> CostFactors {
        rules
            .skills
            .iter()
            .find(|s| s.id == id)
            .map_or(CostFactors::ONE, |skill| {
                self.cost(rules, |set, pick| covers(set, pick, skill))
            })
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
            Stat::AttributeMax(AttributeRef::Fixed(a)) => i32::from(*a == attribute),
            Stat::AttributeMax(AttributeRef::Chosen) => {
                i32::from(pick.attribute() == Some(attribute))
            }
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

    /// `base` plus the `modify` effects on `wanted`.
    fn stat(&self, rules: &Rules, base: u8, wanted: Stat) -> u8 {
        let bonus = self.modifier(rules, |stat, pick| match (stat, &wanted) {
            (Stat::Limit(LimitRef::Chosen), Stat::Limit(LimitRef::Fixed(limit))) => {
                i32::from(pick.limit_share(*limit))
            }
            _ => i32::from(*stat == wanted),
        });
        (i32::from(base) + bonus).clamp(0, 255) as u8
    }

    /// Sum of the `modify` effects, each times how often its stat `applies` for the pick.
    fn modifier(&self, rules: &Rules, applies: impl Fn(&Stat, Source) -> i32) -> i32 {
        let mut bonus = 0;
        self.each_effect(rules, |effect, pick| {
            if let Effect::Modify { stat, by } = effect {
                bonus += applies(stat, pick) * amount(by, pick);
            }
        });
        bonus
    }

    /// Visits the effects other than `grant` and `choose` of the metatype, the
    /// picked and granted qualities and the adept powers, with their source.
    fn each_effect<'a>(&'a self, rules: &'a Rules, mut visit: impl FnMut(&'a Effect, Source<'a>)) {
        let quality = |id: &str| rules.qualities.iter().find(|q| q.id == id);
        let mut pending: Vec<(&[Effect], Source)> = rules
            .metatypes
            .iter()
            .filter(|m| m.id == self.metatype)
            .map(|m| (m.effects.as_slice(), Source::Granted))
            .collect();
        for pick in &self.qualities {
            if let Some(q) = quality(&pick.id) {
                pending.push((&q.effects, Source::Quality(pick)));
            }
        }
        for pick in self.magic.iter().flat_map(|m| &m.powers) {
            if let Some(p) = rules.adept_powers.iter().find(|p| p.id == pick.id) {
                pending.push((&p.effects, Source::Power(pick)));
            }
        }
        let mut granted = BTreeSet::new();
        while let Some((effects, pick)) = pending.pop() {
            for effect in effects {
                match effect {
                    Effect::Grant { quality: id } => {
                        if let Some(q) = quality(id).filter(|_| granted.insert(id)) {
                            pending.push((&q.effects, Source::Granted));
                        }
                    }
                    Effect::Choose { then, .. } => pending.push((then, pick)),
                    Effect::Modify { .. }
                    | Effect::Dice { .. }
                    | Effect::Threshold { .. }
                    | Effect::Glitch { .. }
                    | Effect::Unaware(_)
                    | Effect::ForbidSkills(_)
                    | Effect::ForbidGroups(_)
                    | Effect::Cost { .. } => visit(effect, pick),
                }
            }
        }
    }

    /// The skill's dice from natural ratings and effects. Untrained, it defaults to
    /// the attribute - 1 (Core p.130, GRW p.55); `None` for an unknown skill or one
    /// that cannot be defaulted.
    pub fn dice_pool(&self, rules: &Rules, skill: &str, detail: Option<&str>) -> Option<DicePool> {
        let s = rules.skills.iter().find(|s| s.id == skill)?;
        self.skill_pool(rules, s, detail, s.attribute, None)
    }

    /// The Matrix action's test (Core p.237, GRW p.234); `None` for an unknown action,
    /// one without a test, or one whose skill can't be defaulted. Ruling (user): without
    /// a Resonance attribute there is no Erase Matrix Signature.
    pub fn matrix_pool(&self, rules: &Rules, action: &str) -> Option<DicePool> {
        let a = rules.matrix_actions.iter().find(|a| a.id == action)?;
        let test = a.test.as_ref()?;
        self.attributes.get(&test.attribute)?;
        let s = rules.skills.iter().find(|s| s.id == test.skill)?;
        self.skill_pool(rules, s, None, test.attribute, Some(action))
    }

    /// The skill with `attribute`, which may differ from its linked one, as the test of
    /// `action` if given.
    fn skill_pool(
        &self,
        rules: &Rules,
        s: &Skill,
        detail: Option<&str>,
        attribute: Attribute,
        action: Option<&str>,
    ) -> Option<DicePool> {
        let value = i32::from(self.attribute(attribute));
        let base = match self.skill_rating(rules, &s.id, detail) {
            0 if s.defaultable && !self.unaware(rules, s) => value - 1,
            0 => return None,
            rating => i32::from(rating) + value,
        };
        let key = SkillKey::Active(&s.id, detail);
        Some(self.pool(rules, base, |target, pick| match target {
            PoolTarget::Skill(SkillRef::Id(id)) => *id == s.id,
            PoolTarget::Skill(SkillRef::Chosen) => pick.skill_key() == Some(key),
            PoolTarget::Attribute(a) => *a == attribute,
            PoolTarget::Attributes(kind) => kind.attributes().contains(&attribute),
            PoolTarget::Category(c) => *c == s.category,
            PoolTarget::MatrixAction(SkillRef::Id(id)) => action == Some(id.as_str()),
            PoolTarget::MatrixAction(SkillRef::Chosen) => {
                action.is_some() && pick.matrix_action() == action
            }
            PoolTarget::Test(_) => false,
        }))
    }

    pub fn test_pool(&self, rules: &Rules, test: Test) -> DicePool {
        let attributes = test.attributes();
        let mut base = attributes
            .iter()
            .map(|a| i32::from(self.attribute(*a)))
            .sum();
        // ponytail: no protective gear for Toxin Resistance until stage 9.
        if test == Test::DamageResistance {
            base += i32::from(self.armor(rules));
        }
        self.pool(rules, base, |target, _| match target {
            PoolTarget::Skill(_) | PoolTarget::Category(_) | PoolTarget::MatrixAction(_) => false,
            PoolTarget::Attribute(a) => attributes.contains(a),
            PoolTarget::Attributes(kind) => {
                attributes.iter().any(|a| kind.attributes().contains(a))
            }
            PoolTarget::Test(t) => *t == test,
        })
    }

    fn pool(
        &self,
        rules: &Rules,
        base: i32,
        applies: impl Fn(&PoolTarget, Source) -> bool,
    ) -> DicePool {
        let mut pool = DicePool {
            base,
            modifier: 0,
            conditional: Vec::new(),
            threshold: Vec::new(),
            glitch: Vec::new(),
        };
        self.each_effect(rules, |effect, pick| {
            let (target, by, when, list) = match effect {
                Effect::Dice {
                    pool: Some(target),
                    by,
                    when,
                } => (target, by, when, None),
                Effect::Threshold { pool: t, by, when } => (t, by, when, Some(&mut pool.threshold)),
                Effect::Glitch { pool: t, by, when } => (t, by, when, Some(&mut pool.glitch)),
                _ => return,
            };
            let n = amount(by, pick);
            // 0 = a karma part option the effect leaves out.
            if n == 0 || !applies(target, pick) {
                return;
            }
            match (list, when) {
                (Some(list), when) => list.push((when.clone(), n)),
                (None, Some(condition)) => pool.conditional.push((condition.clone(), n)),
                (None, None) => pool.modifier += n,
            }
        });
        pool
    }

    /// Dice for the tests a condition describes rather than a pool: condition id and dice.
    pub fn situational_dice(&self, rules: &Rules) -> Vec<(String, i32)> {
        let mut dice = Vec::new();
        self.each_effect(rules, |effect, pick| {
            if let Effect::Dice {
                pool: None,
                by,
                when: Some(condition),
            } = effect
                && let n = amount(by, pick)
                && n != 0
            {
                dice.push((condition.clone(), n));
            }
        });
        dice
    }

    fn armor(&self, rules: &Rules) -> u8 {
        // ponytail: natural armor only; worn armor joins in stage 9.
        self.stat(rules, 0, Stat::Armor)
    }

    fn attribute(&self, attribute: Attribute) -> u8 {
        self.attributes.get(&attribute).copied().unwrap_or(0)
    }

    /// Core p.101, p.162 and p.169, from the final natural ratings and the
    /// metatype and quality effects. Test pools are [`Self::test_pool`].
    pub fn derived(&self, rules: &Rules) -> Derived {
        let a = |attribute| self.attribute(attribute);
        let stat = |base, wanted| self.stat(rules, base, wanted);
        let limit = |base, limit| stat(base, Stat::Limit(LimitRef::Fixed(limit)));
        let (bod, rea, str, wil) = (
            a(Attribute::Body),
            a(Attribute::Reaction),
            a(Attribute::Strength),
            a(Attribute::Willpower),
        );
        let (log, int, cha) = (
            a(Attribute::Logic),
            a(Attribute::Intuition),
            a(Attribute::Charisma),
        );
        // ponytail: Essence fixed at 6 until augmentations; it is fractional then.
        let essence = 6;
        Derived {
            initiative: Initiative {
                base: int + rea,
                dice: 1,
            },
            astral_initiative: Initiative {
                base: int * 2,
                dice: 2,
            },
            physical_limit: limit((str * 2 + bod + rea).div_ceil(3), Limit::Physical),
            mental_limit: limit((log * 2 + int + wil).div_ceil(3), Limit::Mental),
            social_limit: limit((cha * 2 + wil + essence).div_ceil(3), Limit::Social),
            physical_monitor: bod.div_ceil(2) + 8,
            stun_monitor: wil.div_ceil(2) + 8,
            overflow: stat(bod, Stat::Overflow),
            lift: u16::from(str) * 15,
            carry: u16::from(str) * 10,
            walk: a(Attribute::Agility) * 2,
            run: a(Attribute::Agility) * 4,
            armor: self.armor(rules),
            reach: stat(0, Stat::Reach),
            biofeedback_filtering: stat(0, Stat::BiofeedbackFiltering),
            wound_interval: stat(3, Stat::WoundInterval),
            wound_boxes_ignored: stat(0, Stat::WoundBoxesIgnored),
            notoriety: stat(0, Stat::Notoriety),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Derived {
    /// Also the Matrix AR initiative.
    pub initiative: Initiative,
    pub astral_initiative: Initiative,
    pub physical_limit: u8,
    pub mental_limit: u8,
    pub social_limit: u8,
    pub physical_monitor: u8,
    pub stun_monitor: u8,
    pub overflow: u8,
    /// Kilograms without a test.
    pub lift: u16,
    pub carry: u16,
    /// Meters per Combat Turn; the Sprint bonus is `Metatype::sprint_per_hit`.
    pub walk: u8,
    pub run: u8,
    pub armor: u8,
    pub reach: u8,
    pub biofeedback_filtering: u8,
    /// Damage boxes per -1 wound modifier.
    pub wound_interval: u8,
    /// Damage boxes not counted for wound modifiers.
    pub wound_boxes_ignored: u8,
    pub notoriety: u8,
}

/// A test's dice before situational modifiers.
#[derive(Debug, PartialEq, Eq)]
pub struct DicePool {
    pub base: i32,
    /// Unconditional effects.
    pub modifier: i32,
    /// Condition id and dice; listed, not added, as only the table knows if it applies.
    pub conditional: Vec<(String, i32)>,
    /// Threshold changes, each with its condition if it has one.
    pub threshold: Vec<(Option<String>, i32)>,
    /// Changes to the 1s needed to glitch, each with its condition if it has one.
    pub glitch: Vec<(Option<String>, i32)>,
}

/// Whether the effect's skill set, read for the pick it comes from, holds the skill.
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

/// Where an effect comes from: the metatype or a granted quality, a quality pick,
/// or an adept power pick.
#[derive(Debug, Clone, Copy)]
enum Source<'a> {
    Granted,
    Quality(&'a QualityPick),
    Power(&'a PowerPick),
}

impl<'a> Source<'a> {
    fn name(self) -> &'a str {
        match self {
            Source::Granted => "a granted quality",
            Source::Quality(p) => &p.id,
            Source::Power(p) => &p.id,
        }
    }

    fn skill_key(self) -> Option<SkillKey<'a>> {
        match self {
            Source::Granted => None,
            Source::Quality(p) => p.skill_key(),
            Source::Power(p) => Some(SkillKey::Active(p.skill.as_deref()?, p.detail.as_deref())),
        }
    }

    fn attribute(self) -> Option<Attribute> {
        match self {
            Source::Granted => None,
            Source::Quality(p) => p.attribute,
            Source::Power(p) => p.attribute,
        }
    }

    /// Levels of a `chosen` limit effect that go to `limit`.
    fn limit_share(self, limit: Limit) -> u8 {
        match self {
            Source::Granted => 0,
            Source::Quality(p) => p.limits.get(&limit).copied().unwrap_or(0),
            Source::Power(p) => u8::from(p.limit == Some(limit)),
        }
    }

    fn matrix_action(self) -> Option<&'a str> {
        match self {
            Source::Quality(p) => p.matrix_action.as_deref(),
            Source::Granted | Source::Power(_) => None,
        }
    }

    fn group(self) -> Option<&'a str> {
        match self {
            Source::Quality(p) => p.group.as_deref(),
            Source::Granted | Source::Power(_) => None,
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct CreationReport {
    pub errors: Vec<String>,
    /// Legal, but probably not what the player wants.
    pub warnings: Vec<String>,
}

/// Points over `available` are an error; under it a warning, or an error if `exact`.
#[derive(Debug, PartialEq, Eq)]
pub struct Pool {
    pub name: &'static str,
    pub used: u32,
    pub available: u32,
    pub exact: bool,
}

/// Karma spent per line; budgets and free pools are not applied.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Karma {
    /// Point-buy only.
    pub metatype: u32,
    /// Point-buy only: the magic type's quality.
    pub magic_type: u32,
    pub attributes: u32,
    /// Spells, preparations and rituals beyond the free ones.
    pub spells: u32,
    /// Power Points a mystic adept buys.
    pub power_points: u32,
    pub active_skills: u32,
    pub specializations: u32,
    /// Ranks above the pick's `points`.
    pub knowledge: u32,
    /// Connection + Loyalty of every contact, before the free CHA x 3.
    pub contacts: u32,
    pub positive_qualities: u32,
    /// Karma gained.
    pub negative_qualities: u32,
}

pub const LETTERS: [Priority; 5] = [
    Priority::A,
    Priority::B,
    Priority::C,
    Priority::D,
    Priority::E,
];

/// What `cost` effects multiply: Karma for ranks, skill points for ranks, Karma
/// for specializations.
#[derive(Debug, Clone, Copy)]
struct CostFactors {
    karma: u32,
    points: u32,
    specializations: u32,
}

impl CostFactors {
    const ONE: CostFactors = CostFactors {
        karma: 1,
        points: 1,
        specializations: 1,
    };
}

/// Where `Character::skill_plan` puts the points, and the Karma they cover.
#[derive(Debug, Default)]
struct SkillPlan {
    value: u32,
    /// Group id -> rating bought with group points.
    groups: Vec<(String, u8)>,
    /// (points, specialization points) per entry of `Character::skills`.
    points: Vec<(u8, u8)>,
}

/// Multiple-choice knapsack: one (cost, value) option per item, total cost at
/// most `budget`. Each item's first option must be (0, 0). Returns the best
/// value and the chosen option index per item.
fn knapsack(items: &[Vec<(usize, u32)>], budget: usize) -> (u32, Vec<usize>) {
    let mut best = vec![vec![0; budget + 1]];
    for options in items {
        let prev = best.last().expect("starts non-empty");
        let row = (0..=budget)
            .map(|b| {
                options
                    .iter()
                    .filter(|(cost, _)| *cost <= b)
                    .map(|(cost, value)| prev[b - cost] + value)
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        best.push(row);
    }
    let mut b = budget;
    let mut picks = vec![0; items.len()];
    for (i, options) in items.iter().enumerate().rev() {
        let o = options
            .iter()
            .position(|&(cost, value)| cost <= b && best[i][b - cost] + value == best[i + 1][b])
            .expect("the (0, 0) option always fits");
        picks[i] = o;
        b -= options[o].0;
    }
    (best[items.len()][budget], picks)
}

/// Raising `from` to `to` at new rating x `rate` per step.
fn steps(from: u8, to: u8, rate: u16) -> u32 {
    (u32::from(from) + 1..=u32::from(to)).sum::<u32>() * u32::from(rate)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Initiative {
    pub base: u8,
    /// Number of D6 added.
    pub dice: u8,
}

/// The attributes every metatype rates.
pub const NATURAL: [Attribute; 9] = [
    Attribute::Body,
    Attribute::Agility,
    Attribute::Reaction,
    Attribute::Strength,
    Attribute::Willpower,
    Attribute::Logic,
    Attribute::Intuition,
    Attribute::Charisma,
    Attribute::Edge,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::Amount;

    const PRIORITY: &str = r#"name = "Kyra"
metatype = "elf"

[creation]
method = "priority"
level = "street"

[creation.priorities]
metatype = "C"
attributes = "A"
magic = "E"
skills = "B"
resources = "D"

[attributes]
body = 3
agility = 6
reaction = 5
strength = 4
willpower = 5
logic = 3
intuition = 5
charisma = 4
edge = 4

[attribute-points]
body = 2
agility = 4
reaction = 4
strength = 3
willpower = 4
logic = 2
intuition = 4
charisma = 1
edge = 3

[skill-groups]
athletics = 2
stealth = 3

[[skill]]
id = "pistols"
rating = 6
points = 6
specializations = ["semi-automatics"]
specialization-points = 1

[[skill]]
id = "exotic-ranged-weapon"
detail = "Grapple gun"
rating = 1
points = 1

[[skill]]
id = "perception"
rating = 6
points = 6
specializations = ["visual"]

[[skill]]
id = "etiquette"
rating = 6
points = 6

[[skill]]
id = "con"
rating = 6
points = 6

[[skill]]
id = "first-aid"
rating = 5
points = 5

[[skill]]
id = "unarmed-combat"
rating = 5
points = 5

[[knowledge]]
name = "English"
kind = "language"
native = true

[[knowledge]]
name = "Seattle gangs"
kind = "street"
rating = 4
points = 4

[[knowledge]]
name = "Japanese"
kind = "language"
rating = 6
points = 6

[[knowledge]]
name = "Elven wine"
kind = "interest"
rating = 6
points = 6

[[contact]]
name = "Fixer"
connection = 4
loyalty = 2

[[quality]]
id = "allergy"
detail = "Pollen"

[quality.parts]
prevalence = "common"
severity = "mild"

[[quality]]
id = "exceptional-attribute"
attribute = "agility"
"#;

    const POINT_BUY: &str = r#"name = "Brick"
metatype = "troll"

[creation]
method = "point-buy"

[[quality]]
id = "high-pain-tolerance"
rating = 2
"#;

    /// `text` with a `[magic]` table and extra attribute lines after Edge.
    fn magical(text: &str, magic: &str, attributes: &str) -> String {
        let table = format!("\n[magic]\n{magic}\n\n[attributes]\n");
        assert!(text.contains("\n[attributes]\n"), "no attributes in {text}");
        let edge = text.find("\nedge = ").expect("an Edge rating") + 1;
        let edge = edge + text[edge..].find('\n').unwrap() + 1;
        let text = format!("{}{attributes}{}", &text[..edge], &text[edge..]);
        text.replacen("\n[attributes]\n", &table, 1)
    }

    #[test]
    fn round_trips_byte_identical() {
        let aspected = magical(
            PRIORITY,
            "type = \"aspected-magician\"\naspect = \"sorcery\"",
            "magic = 2\n",
        );
        let adept = magical(
            PRIORITY,
            "type = \"adept\"\nfree-skills = [\"pistols\"]",
            "magic = 6\n",
        );
        let magician = magical(
            PRIORITY,
            "type = \"magician\"\n\n[[magic.spell]]\nid = \"fireball\"\n\n[[magic.spell]]\nid = \"increase-attribute\"\nattribute = \"body\"\n\n[[magic.ritual]]\nid = \"ward\"",
            "magic = 2\n",
        );
        let mystic = magical(
            PRIORITY,
            "type = \"mystic-adept\"\npower-points = 2\n\n[[magic.power]]\nid = \"improved-reflexes\"\nlevel = 1\n\n[[magic.power]]\nid = \"critical-strike\"\nskill = \"blades\"",
            "magic = 2\n",
        );
        for text in [PRIORITY, POINT_BUY, &aspected, &adept, &magician, &mystic] {
            let character = Character::from_toml(text).unwrap();
            assert_eq!(character.to_toml().unwrap(), text);
        }
    }

    #[test]
    fn reads_methods_and_levels() {
        let character = Character::from_toml(PRIORITY).unwrap();
        let Creation::Priority { level, priorities } = &character.creation else {
            panic!("{:?}", character.creation);
        };
        assert_eq!(*level, Some(Level::Street));
        assert_eq!(priorities.attributes, Priority::A);
        assert_eq!(character.attributes[&Attribute::Agility], 6);

        let character = Character::from_toml(POINT_BUY).unwrap();
        assert_eq!(character.creation, Creation::PointBuy { level: None });

        let sum = POINT_BUY.replace(
            "method = \"point-buy\"",
            "method = \"sum-to-ten\"\npriorities = { metatype = \"A\", attributes = \"B\", magic = \"E\", skills = \"C\", resources = \"E\" }",
        );
        assert!(matches!(
            Character::from_toml(&sum).unwrap().creation,
            Creation::SumToTen { level: None, .. }
        ));
    }

    #[track_caller]
    fn assert_rejected(text: &str, message: &str) {
        let error = Character::from_toml(text).unwrap_err().to_string();
        assert!(error.contains(message), "no `{message}` in {error}");
    }

    #[test]
    fn rejects_unknown_fields_and_methods() {
        assert_rejected(&POINT_BUY.replace("name", "nick"), "unknown field `nick`");
        assert_rejected(
            &POINT_BUY.replace(
                "method = \"point-buy\"",
                "method = \"point-buy\"\nkarma = 800",
            ),
            "unknown field `karma`",
        );
        assert_rejected(
            &POINT_BUY.replace("rating = 2", "rating = 2\nlevel = 1"),
            "unknown field `level`",
        );
        assert_rejected(
            &PRIORITY.replace("resources = \"D\"", "resources = \"D\"\nmagics = \"E\""),
            "unknown field `magics`",
        );
        assert_rejected(
            &PRIORITY.replace("edge = 4", "luck = 2"),
            "unknown variant `luck`",
        );
        assert_rejected(
            &POINT_BUY.replace("point-buy", "life-modules"),
            "life-modules",
        );
        assert_rejected(&PRIORITY.replace("\"street\"", "\"elite\""), "elite");
    }

    fn rules() -> Rules {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
        Rules::load(std::path::Path::new(dir)).unwrap_or_else(|e| panic!("{e:#?}"))
    }

    /// Asserts that `PRIORITY` with `from` replaced by `to` fails `check` with `message`.
    #[track_caller]
    fn assert_check(rules: &Rules, from: &str, to: &str, message: &str) {
        assert!(PRIORITY.contains(from), "no `{from}` in the fixture");
        let character = Character::from_toml(&PRIORITY.replacen(from, to, 1)).unwrap();
        let errors = character.check(rules);
        assert!(
            errors.iter().any(|e| e.contains(message)),
            "no `{message}` in {errors:#?}"
        );
    }

    #[test]
    fn check_passes_fixture() {
        let character = Character::from_toml(PRIORITY).unwrap();
        assert_eq!(character.check(&rules()), Vec::<String>::new());
    }

    #[test]
    fn check_unknown_ids() {
        let rules = rules();
        assert_check(&rules, "\"elf\"", "\"gnome\"", "unknown metatype `gnome`");
        assert_check(
            &rules,
            "athletics = 2",
            "sports = 2",
            "unknown skill group `sports`",
        );
        assert_check(&rules, "\"pistols\"", "\"guns\"", "unknown skill `guns`");
        assert_check(
            &rules,
            "\"semi-automatics\"",
            "\"lasers\"",
            "unknown specialization `lasers`",
        );
        assert_check(
            &rules,
            "\"allergy\"",
            "\"lucky-socks\"",
            "unknown quality `lucky-socks`",
        );
    }

    #[test]
    fn check_attributes() {
        let rules = rules();
        assert_check(&rules, "edge = 4\n", "", "Edge: missing");
        assert_check(
            &rules,
            "edge = 4",
            "edge = 4\nmagic = 3",
            "Magic: needs a magic type",
        );
        assert_check(
            &rules,
            "charisma = 4",
            "charisma = 2",
            "Charisma: below metatype minimum 3",
        );
        assert_check(
            &rules,
            "agility = 4",
            "agility = 5",
            "Agility: more points than ranks",
        );
    }

    #[test]
    fn check_magic() {
        let rules = rules();
        let errors = |magic, attributes| {
            Character::from_toml(&magical(PRIORITY, magic, attributes))
                .unwrap()
                .check(&rules)
        };
        assert_eq!(
            errors("type = \"adept\"", "magic = 6\n"),
            Vec::<String>::new()
        );
        assert_eq!(
            errors("type = \"shaman\"", ""),
            ["unknown magic type `shaman`"]
        );
        assert_eq!(
            errors("type = \"aspected-magician\"", "magic = 2\n"),
            ["magic type `aspected-magician`: needs an aspect"]
        );
        assert_eq!(
            errors("type = \"adept\"\naspect = \"sorcery\"", "magic = 6\n"),
            ["magic type `adept`: cannot take aspect `sorcery`"]
        );
        assert_eq!(
            errors("type = \"magician\"", "resonance = 3\n"),
            [
                "Magic: missing",
                "Resonance: not with magic type `magician`"
            ]
        );
        // Adept at B starts at Magic 6; elf C has 3 special attribute points.
        let adept_b = magical(PRIORITY, "type = \"adept\"", "magic = 6\n")
            .replacen("magic = \"E\"", "magic = \"B\"", 1)
            .replacen("edge = 3\n", "edge = 2\nmagic = 1\n", 1);
        assert_eq!(
            Character::from_toml(&adept_b).unwrap().check(&rules),
            ["Magic: more points than ranks above the starting rating"]
        );
    }

    #[test]
    fn check_free_skills() {
        let rules = rules();
        let errors = |free: &str, edits: &[(&str, &str)]| {
            let magic = format!("type = \"adept\"\nfree-skills = {free}");
            let mut text = magical(PRIORITY, &magic, "magic = 6\n").replacen(
                "magic = \"E\"",
                "magic = \"B\"",
                1,
            );
            for (from, to) in edits {
                assert!(text.contains(from), "no `{from}` in the fixture");
                text = text.replacen(from, to, 1);
            }
            Character::from_toml(&text).unwrap().check(&rules)
        };
        // Adept at B: one free skill at 4; pistols is the first rating 6 entry.
        let pistols = "rating = 6\npoints = 6";
        let above_free = [(pistols, "rating = 6\npoints = 2")];
        assert_eq!(errors("[\"pistols\"]", &above_free), Vec::<String>::new());
        assert_eq!(
            errors("[\"pistols\"]", &[]),
            ["skill `pistols`: more points than ranks"]
        );
        assert_eq!(
            errors("[\"pistols\"]", &[(pistols, "rating = 3\npoints = 0")]),
            ["skill `pistols`: below its free rating 4"]
        );
        assert_eq!(errors("[\"guns\"]", &[]), ["unknown free skill `guns`"]);
        assert_eq!(
            errors("[\"archery\"]", &[]),
            ["free skill `archery`: needs exactly one [[skill]] entry"]
        );
        assert_eq!(
            errors("[\"pistols\", \"pistols\"]", &above_free),
            ["free skill `pistols`: listed twice"]
        );

        let techno = magical(
            BRICK,
            "type = \"technomancer\"\nfree-skills = [\"hacking\"]",
            "resonance = 3\n",
        );
        let errors = Character::from_toml(&techno).unwrap().check(&rules);
        assert!(
            errors.contains(
                &"magic type `technomancer`: free skills need priority or sum-to-ten".to_owned()
            ),
            "{errors:#?}"
        );
    }

    #[test]
    fn check_points_need_priority() {
        let rules = rules();
        let point_buy = |field| {
            let text = PRIORITY.replace("method = \"priority\"", "method = \"point-buy\"");
            let start = text.find("[creation.priorities]").unwrap();
            let end = text.find("[attributes]").unwrap();
            let text = format!("{}{}", &text[..start], &text[end..]);
            Character::from_toml(&text)
                .unwrap()
                .check(&rules)
                .into_iter()
                .any(|e| e.starts_with(field) && e.contains("points need priority"))
        };
        assert!(point_buy("attribute-points"));
        assert!(point_buy("skill-groups"));
        assert!(point_buy("skill `pistols`"));
    }

    #[test]
    fn check_skill_picks() {
        let rules = rules();
        let extra = "[[skill]]\nid = \"exotic-ranged-weapon\"\ndetail = \"Grapple gun\"\nrating = 2\n\n[[knowledge]]";
        assert_check(
            &rules,
            "[[knowledge]]",
            extra,
            "(Grapple gun): listed twice",
        );
        assert_check(
            &rules,
            "detail = \"Grapple gun\"\n",
            "",
            "exotic-ranged-weapon`: needs a detail",
        );
        assert_check(
            &rules,
            "id = \"pistols\"",
            "id = \"pistols\"\ndetail = \"Ares Predator\"",
            "(Ares Predator): takes no detail",
        );
        assert_check(
            &rules,
            "rating = 6\npoints = 6",
            "rating = 6\npoints = 7",
            "skill `pistols`: more points than ranks",
        );
        assert_check(
            &rules,
            "specialization-points = 1",
            "specialization-points = 3",
            "more specialization points than specializations",
        );
        let member = "[[skill]]\nid = \"gymnastics\"\nrating = 1\n\n[[knowledge]]";
        assert_check(
            &rules,
            "[[knowledge]]",
            member,
            "gymnastics`: below its group rating 2",
        );
        let member = "[[skill]]\nid = \"gymnastics\"\nrating = 3\npoints = 2\n\n[[knowledge]]";
        assert_check(
            &rules,
            "[[knowledge]]",
            member,
            "gymnastics`: more points than ranks",
        );
    }

    #[test]
    fn check_knowledge() {
        let rules = rules();
        assert_check(
            &rules,
            "native = true",
            "native = true\nrating = 3",
            "native language has no rating",
        );
        assert_check(
            &rules,
            "kind = \"language\"",
            "kind = \"street\"",
            "only a language can be native",
        );
        assert_check(
            &rules,
            "rating = 4\npoints = 4",
            "points = 4",
            "Seattle gangs`: needs a rating",
        );
        assert_check(
            &rules,
            "rating = 4\npoints = 4",
            "rating = 2\npoints = 4",
            "more points than ranks",
        );
    }

    #[test]
    fn check_contacts() {
        assert_check(
            &rules(),
            "loyalty = 2",
            "loyalty = 0",
            "connection and loyalty start at 1",
        );
    }

    #[test]
    fn check_quality_picks() {
        let rules = rules();
        let quality = |extra: &str| {
            format!(
                "[[quality]]\nid = \"high-pain-tolerance\"\n{extra}\n[[quality]]\nid = \"allergy\""
            )
        };
        let allergy = "[[quality]]\nid = \"allergy\"";
        assert_check(
            &rules,
            allergy,
            &quality(""),
            "high-pain-tolerance`: needs a rating",
        );
        assert_check(
            &rules,
            allergy,
            &quality("rating = 4"),
            "rating 4 not in 1-3",
        );
        assert_check(
            &rules,
            "severity = \"mild\"\n",
            "",
            "one option for each karma part",
        );
        assert_check(
            &rules,
            "prevalence = \"common\"",
            "prevalence = \"rare\"",
            "one option for each karma part",
        );
        assert_check(
            &rules,
            allergy,
            &quality("parts = { severity = \"mild\" }"),
            "one option for each karma part",
        );
        assert_check(
            &rules,
            "attribute = \"agility\"\n",
            "",
            "exceptional-attribute`: needs an attribute",
        );
        assert_check(&rules, "\"agility\"\n", "\"edge\"\n", "cannot choose Edge");
        assert_check(
            &rules,
            "detail = \"Pollen\"",
            "attribute = \"body\"",
            "allergy`: takes no attribute",
        );
        let twice = |id: &str, a: &str, b: &str| {
            format!("[[quality]]\nid = \"{id}\"\n{a}\n[[quality]]\nid = \"{id}\"\n{b}\n{allergy}")
        };
        assert_check(
            &rules,
            allergy,
            &twice("bilingual", "", ""),
            "`bilingual`: listed twice",
        );
        let category = |c| format!("parts = {{ category = \"{c}\" }}");
        let home = twice(
            "home-ground",
            &category("digital-turf"),
            &format!("{}\ndetail = \"Another host\"", category("digital-turf")),
        );
        assert_check(&rules, allergy, &home, "`home-ground`: listed twice");
        let home = twice(
            "home-ground",
            &category("street-politics"),
            &category("on-the-lam"),
        );
        let character = Character::from_toml(&PRIORITY.replacen(allergy, &home, 1)).unwrap();
        assert_eq!(character.check(&rules), Vec::<String>::new());
    }

    /// `PRIORITY` with `from` replaced by `to`, checked against the creation limits.
    #[track_caller]
    fn creation_errors(rules: &Rules, from: &str, to: &str) -> Vec<String> {
        assert!(PRIORITY.contains(from), "no `{from}` in the fixture");
        Character::from_toml(&PRIORITY.replacen(from, to, 1))
            .unwrap()
            .creation_report(rules)
            .errors
    }

    #[track_caller]
    fn assert_creation(rules: &Rules, from: &str, to: &str, message: &str) {
        let errors = creation_errors(rules, from, to);
        assert!(
            errors.iter().any(|e| e.contains(message)),
            "no `{message}` in {errors:#?}"
        );
    }

    #[track_caller]
    fn priority_report(rules: &Rules, edits: &[(&str, &str)]) -> CreationReport {
        let mut text = PRIORITY.to_owned();
        for (from, to) in edits {
            assert!(text.contains(from), "no `{from}` in the fixture");
            text = text.replacen(from, to, 1);
        }
        Character::from_toml(&text).unwrap().creation_report(rules)
    }

    #[test]
    fn creation_passes_fixture() {
        let character = Character::from_toml(PRIORITY).unwrap();
        assert_eq!(
            character.creation_report(&rules()),
            CreationReport::default()
        );
    }

    #[test]
    fn creation_attribute_limits() {
        let rules = rules();
        assert_creation(
            &rules,
            "agility = 6",
            "agility = 9",
            "Agility: above maximum 8",
        );
        assert_eq!(
            creation_errors(&rules, "agility = 6", "agility = 8"),
            ["Karma: 86 spent, 13 available"]
        );
        let two = "natural maximum: Body, Agility";
        let body_agility = "body = 3\nagility = 6";
        assert_creation(&rules, body_agility, "body = 6\nagility = 7", two);
        assert_creation(&rules, body_agility, "body = 6\nagility = 8", two);
        assert_eq!(
            creation_errors(&rules, "charisma = 4\nedge = 4", "charisma = 8\nedge = 6"),
            ["Karma: 196 spent, 13 available"]
        );
    }

    #[test]
    fn creation_skill_limits() {
        let rules = rules();
        assert_creation(
            &rules,
            "rating = 6",
            "rating = 7",
            "skill `pistols`: above 6",
        );
        assert_creation(
            &rules,
            "athletics = 2",
            "athletics = 7",
            "skill group `athletics`: above 6",
        );
        assert_creation(
            &rules,
            "specialization-points = 1",
            "custom-specializations = [\"Ares Predator\"]\nspecialization-points = 1",
            "skill `pistols`: only one specialization at creation",
        );
        assert_creation(
            &rules,
            "name = \"Japanese\"\nkind = \"language\"\nrating = 6",
            "name = \"Japanese\"\nkind = \"language\"\nrating = 7",
            "knowledge `Japanese`: above 6",
        );
    }

    #[test]
    fn creation_native_languages() {
        let rules = rules();
        let natives = |edits: &[(&str, &str)]| {
            let report = priority_report(&rules, edits);
            let lines = report.errors.into_iter().chain(report.warnings);
            lines.filter(|l| l.contains("native")).collect::<Vec<_>>()
        };
        let japanese = (
            "kind = \"language\"\nrating = 6\npoints = 6",
            "kind = \"language\"\nnative = true",
        );
        let bilingual = (
            "[[quality]]\nid = \"allergy\"",
            "[[quality]]\nid = \"bilingual\"\n\n[[quality]]\nid = \"allergy\"",
        );
        let wine = (
            "kind = \"interest\"\nrating = 6\npoints = 6",
            "kind = \"language\"\nnative = true",
        );
        let english = ("native = true", "rating = 1");
        assert_eq!(natives(&[]), Vec::<String>::new());
        assert_eq!(natives(&[japanese]), ["native languages: 2, at most 1"]);
        assert_eq!(natives(&[japanese, bilingual]), Vec::<String>::new());
        assert_eq!(
            natives(&[japanese, bilingual, wine]),
            ["native languages: 3, at most 2"]
        );
        assert_eq!(natives(&[english]), ["no native language"]);
    }

    #[test]
    fn creation_quality_requirements() {
        let rules = rules();
        let allergy = "[[quality]]\nid = \"allergy\"";
        let lucky = "[[quality]]\nid = \"lucky\"\n\n[[quality]]\nid = \"allergy\"";
        assert_creation(&rules, allergy, lucky, "`lucky`: requirements not met");
        assert_creation(
            &rules,
            allergy,
            lucky,
            "`exceptional-attribute`: requirements not met",
        );
        let poser = "[[quality]]\nid = \"elf-poser\"\n\n[[quality]]\nid = \"allergy\"";
        assert_creation(&rules, allergy, poser, "`elf-poser`: requirements not met");
    }

    #[test]
    fn creation_magic_requirement() {
        let rules = rules();
        let errors = |magic: &str, attributes: &str, quality: &str| {
            let mut text = BRICK.to_owned();
            if !magic.is_empty() {
                text = magical(&text, magic, attributes);
            }
            text += &format!("\n[[quality]]\nid = \"{quality}\"\n");
            Character::from_toml(&text)
                .unwrap()
                .creation_report(&rules)
                .errors
        };
        let unmet = |q: &str| format!("quality `{q}`: requirements not met");
        let mage = "type = \"magician\"";
        let techno = "type = \"technomancer\"";
        assert!(errors("", "", "astral-chameleon").contains(&unmet("astral-chameleon")));
        assert!(
            errors(techno, "resonance = 1\n", "astral-chameleon")
                .contains(&unmet("astral-chameleon"))
        );
        assert!(
            !errors(mage, "magic = 1\n", "astral-chameleon").contains(&unmet("astral-chameleon"))
        );
        // Still a magic user at Magic 0.
        assert!(
            !errors(mage, "magic = 0\n", "astral-chameleon").contains(&unmet("astral-chameleon"))
        );
        assert!(
            errors(mage, "magic = 1\n", "magic-resistance").contains(&unmet("magic-resistance"))
        );
        assert!(!errors("", "", "magic-resistance").contains(&unmet("magic-resistance")));
    }

    #[test]
    fn creation_skill_restrictions() {
        let rules = rules();
        let blocked = |magic: &str, attributes: &str, skill: &str| {
            let mut text = BRICK.to_owned();
            if !magic.is_empty() {
                text = magical(&text, magic, attributes);
            }
            text += &format!("\n[[skill]]\nid = \"{skill}\"\nrating = 1\n");
            let errors = Character::from_toml(&text)
                .unwrap()
                .creation_report(&rules)
                .errors;
            errors
                .into_iter()
                .find(|e| e.starts_with(&format!("skill `{skill}`: not available")))
        };
        let adept = "type = \"adept\"";
        let conjurer = "type = \"aspected-magician\"\naspect = \"conjuring\"";
        let mage = "type = \"magician\"";
        let techno = "type = \"technomancer\"";
        let magic = "magic = 1\n";
        assert_eq!(
            blocked(adept, magic, "spellcasting").as_deref(),
            Some("skill `spellcasting`: not available to adept")
        );
        assert_eq!(blocked(adept, magic, "astral-combat"), None);
        assert!(blocked(conjurer, magic, "spellcasting").is_some());
        assert_eq!(blocked(conjurer, magic, "summoning"), None);
        assert_eq!(blocked(conjurer, magic, "assensing"), None);
        assert_eq!(blocked("", "", "arcana"), None);
        assert_eq!(
            blocked("", "", "astral-combat").as_deref(),
            Some("skill `astral-combat`: not available to mundanes")
        );
        assert!(blocked(mage, magic, "compiling").is_some());
        assert_eq!(blocked(techno, "resonance = 1\n", "compiling"), None);
        assert_eq!(blocked(mage, magic, "spellcasting"), None);
        // Q7a: adepts and mystic adepts assense only with Astral Perception.
        let perceiving = "power = [{ id = \"astral-perception\" }]";
        for kind in ["adept", "mystic-adept"] {
            let kind = format!("type = \"{kind}\"");
            assert!(blocked(&kind, magic, "assensing").is_some());
            let with = format!("{kind}\n{perceiving}");
            assert_eq!(blocked(&with, magic, "assensing"), None);
        }

        let report = priority_report(
            &rules,
            &[("athletics = 2\n", "athletics = 2\nsorcery = 1\n")],
        );
        assert!(
            report
                .errors
                .contains(&"skill group `sorcery`: not available to mundanes".to_owned())
        );
    }

    #[test]
    fn incompetent_skill_group() {
        let rules = rules();
        let incompetent = |pick: &str, skills: &str| {
            let text = format!("{PRIORITY}{skills}\n[[quality]]\nid = \"incompetent\"\n{pick}\n");
            Character::from_toml(&text).unwrap()
        };
        let errors = |c: &Character| -> Vec<String> {
            let mut errors = c.check(&rules);
            errors.extend(c.creation_report(&rules).errors);
            errors.retain(|e| e.contains("group") || e.contains("ruled out"));
            errors
        };

        // Unaware: no defaulting, not even for a defaultable member.
        let c = incompetent("group = \"electronics\"", "");
        assert_eq!(errors(&c), Vec::<String>::new());
        assert!(
            incompetent("", "")
                .dice_pool(&rules, "computer", None)
                .is_some()
        );
        assert!(c.dice_pool(&rules, "computer", None).is_none());
        assert!(c.dice_pool(&rules, "pistols", None).is_some());
        let computer = rules.skills.iter().find(|s| s.id == "computer").unwrap();
        assert!(!c.skill_available(&rules, computer));

        let c = incompetent(
            "group = \"electronics\"",
            "\n[[skill]]\nid = \"computer\"\nrating = 1\n",
        );
        assert_eq!(errors(&c), ["skill `computer`: ruled out by `incompetent`"]);
        let c = incompetent("group = \"athletics\"", "");
        assert_eq!(
            errors(&c),
            ["skill group `athletics`: ruled out by `incompetent`"]
        );
        let c = incompetent("group = \"sorcery\"", "");
        assert_eq!(
            errors(&c),
            ["quality `incompetent`: skill group `sorcery` not available to mundanes"]
        );

        for (pick, message) in [
            ("", "needs a skill group"),
            ("group = \"nope\"", "unknown skill group `nope`"),
        ] {
            assert!(
                errors(&incompetent(pick, ""))
                    .iter()
                    .any(|e| e.ends_with(message)),
                "{message}"
            );
        }
        let text = format!("{PRIORITY}\n[[quality]]\nid = \"lucky\"\ngroup = \"electronics\"\n");
        let lucky = Character::from_toml(&text).unwrap();
        assert!(
            errors(&lucky)
                .iter()
                .any(|e| e.ends_with("takes no skill group"))
        );
    }

    #[test]
    fn uncouth_and_uneducated() {
        let rules = rules();
        let with = |base: &str, extra: &str, quality: &str| {
            let text = format!("{base}{extra}\n[[quality]]\nid = \"{quality}\"\n");
            Character::from_toml(&text).unwrap()
        };
        let skill_points = |c: &Character| {
            let pools = c.pools(&rules);
            let pool = pools.iter().find(|p| p.name == "skill points").unwrap();
            pool.used
        };

        // Uncouth: Social ranks cost double skill points (etiquette, con 6 each),
        // the Combat spec point does not.
        let kyra = Character::from_toml(PRIORITY).unwrap();
        let uncouth = with(PRIORITY, "", "uncouth");
        assert_eq!(skill_points(&kyra), 36);
        assert_eq!(skill_points(&uncouth), 48);
        assert!(kyra.dice_pool(&rules, "intimidation", None).is_some());
        assert!(uncouth.dice_pool(&rules, "intimidation", None).is_none());
        assert!(
            uncouth
                .situational_dice(&rules)
                .contains(&("resisting-impulsive-acts".to_owned(), -2))
        );
        let acting = PRIORITY.replace("stealth = 3", "acting = 3");
        let errors = with(&acting, "", "uncouth").creation_report(&rules).errors;
        assert!(errors.contains(&"skill group `acting`: ruled out by `uncouth`".to_owned()));
        let acting = |c: &Character| {
            ["athletics", "acting", "influence"].map(|g| c.group_available(&rules, g))
        };
        assert_eq!(acting(&uncouth), [true, false, false]);

        // Point-buy: Acting all at 1 is a group (5) without Uncouth; with it only
        // single ranks at double Karma (3 x 2 x 2).
        let members = "\n[[skill]]\nid = \"con\"\nrating = 1\n\n[[skill]]\nid = \"impersonation\"\nrating = 1\n\n[[skill]]\nid = \"performance\"\nrating = 1\n";
        let brick = Character::from_toml(BRICK)
            .unwrap()
            .karma(&rules)
            .active_skills;
        let plain = with(BRICK, members, "lucky").karma(&rules).active_skills;
        assert_eq!(plain - brick, 5);
        let doubled = with(BRICK, members, "uncouth").karma(&rules).active_skills;
        assert_eq!(doubled - brick, 12);

        // Uneducated: double Karma for Technical ranks and specializations and
        // academic/professional knowledge; Outdoors counts as Technical through
        // Navigation, so its group costs 10 and single ranks (2 x 2 + 2 + 2) win.
        let uneducated = |extra: &str| with(BRICK, extra, "uneducated").karma(&rules);
        let computer =
            "\n[[skill]]\nid = \"computer\"\nrating = 2\nspecializations = [\"hacking\"]\n";
        let karma = uneducated(computer);
        assert_eq!(karma.active_skills - brick, 12);
        assert_eq!(karma.specializations, 14 + 14);
        let academic = "\n[[knowledge]]\nname = \"Chemistry\"\nkind = \"academic\"\nrating = 2\n";
        assert_eq!(uneducated(academic).knowledge, 6 + 6);
        let outdoors = "\n[[skill]]\nid = \"navigation\"\nrating = 1\n\n[[skill]]\nid = \"survival\"\nrating = 1\n\n[[skill]]\nid = \"tracking\"\nrating = 1\n";
        assert_eq!(
            with(BRICK, outdoors, "lucky").karma(&rules).active_skills - brick,
            5
        );
        assert_eq!(uneducated(outdoors).active_skills - brick, 8);
        assert!(
            with(BRICK, "", "uneducated")
                .dice_pool(&rules, "computer", None)
                .is_none()
        );

        // Converting spends double points on Social ranks and never overspends.
        let con = "\n[[skill]]\nid = \"con\"\nrating = 6\n";
        let text = format!("{BRICK}{con}\n[[quality]]\nid = \"uncouth\"\n");
        let c = converted(&rules, &text, false);
        let pools = c.pools(&rules);
        let pool = pools.iter().find(|p| p.name == "skill points").unwrap();
        assert!(pool.used <= pool.available, "{pool:?}");
        assert!(c.skills.iter().any(|p| p.id == "con" && p.points > 0));
    }

    #[test]
    fn creation_contact_limit() {
        let rules = rules();
        assert_creation(
            &rules,
            "loyalty = 2",
            "loyalty = 4",
            "contact `Fixer`: more than 7 Karma",
        );
        assert_eq!(
            creation_errors(&rules, "loyalty = 2", "loyalty = 3"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn creation_point_buy_has_no_level() {
        let text = POINT_BUY.replace(
            "method = \"point-buy\"",
            "method = \"point-buy\"\nlevel = \"street\"",
        );
        let errors = Character::from_toml(&text)
            .unwrap()
            .creation_report(&rules())
            .errors;
        assert_eq!(errors, ["point-buy has no play levels"]);
    }

    #[test]
    fn creation_quality_caps() {
        let rules = rules();
        assert_creation(
            &rules,
            "id = \"exceptional-attribute\"",
            "id = \"lucky\"\n\n[[quality]]\nid = \"exceptional-attribute\"",
            "positive qualities: 26 Karma, at most 25",
        );
        let allergy = "severity = \"mild\"";
        assert_eq!(
            creation_errors(&rules, allergy, "severity = \"extreme\""),
            Vec::<String>::new()
        );
        assert_creation(
            &rules,
            "severity = \"mild\"",
            "severity = \"extreme\"\n\n[[quality]]\nid = \"combat-paralysis\"",
            "negative qualities: 37 Karma, at most 25",
        );
    }

    #[test]
    fn creation_point_buy_budgets() {
        let rules = rules();
        let report = |text: &str| Character::from_toml(text).unwrap().creation_report(&rules);
        // karma_point_buy's lines, contacts less CHA 1 x 3:
        // 90 + 75 + 93 + 14 + 6 + 3 + 14 - 10 = 285.
        assert_eq!(
            report(BRICK),
            CreationReport {
                errors: vec![],
                warnings: vec![
                    "free knowledge points: 4 unspent".to_owned(),
                    "Karma: 515 unspent, lost after creation".to_owned(),
                ],
            }
        );

        // Seattle gangs from 3 free points: knowledge 6 -> 0 Karma.
        let gangs = "kind = \"street\"\nrating = 3";
        let free = BRICK.replace(gangs, &format!("{gangs}\npoints = 3"));
        assert_eq!(
            report(&free).warnings,
            [
                "free knowledge points: 1 unspent",
                "Karma: 521 unspent, lost after creation"
            ]
        );
        let over = BRICK.replace(gangs, "kind = \"street\"\nrating = 5\npoints = 5");
        assert_eq!(
            report(&over).errors,
            ["free knowledge points: 5 spent, 4 available"]
        );

        // + 5 x 93 attribute ranks (Str 6-9 30, Bod 8-9 17, Rea 2-5 14, Wil 2-5 14,
        // Edg 3-6 18), Agi 2-4 45 and a 5 Karma contact = 515.
        let full = BRICK
            .replace("body = 7", "body = 9")
            .replace("agility = 1", "agility = 4")
            .replace("reaction = 1", "reaction = 5")
            .replace("strength = 5", "strength = 9")
            .replace("willpower = 1", "willpower = 5")
            .replace("edge = 2", "edge = 6")
            .replace(
                "[[quality]]\nid = \"high",
                "[[contact]]\nname = \"Bartender\"\nconnection = 3\nloyalty = 2\n\n[[quality]]\nid = \"high",
            );
        assert_eq!(
            report(&full),
            CreationReport {
                errors: vec![],
                warnings: vec!["free knowledge points: 4 unspent".to_owned()],
            }
        );
        let one_over = full.replace("loyalty = 2\n\n[[quality]]", "loyalty = 3\n\n[[quality]]");
        assert_eq!(
            report(&one_over).errors,
            ["Karma: 801 spent, 800 available"]
        );
    }

    #[test]
    fn creation_priority_letters() {
        let rules = rules();
        assert_creation(
            &rules,
            "skills = \"B\"",
            "skills = \"A\"",
            "priority A: chosen more than once",
        );
        assert_creation(
            &rules,
            "metatype = \"C\"",
            "metatype = \"E\"",
            "metatype `elf`: not available at priority E",
        );
    }

    /// `PRIORITY` as an adept at magic B with `magic`, skills dropped to E.
    fn adept_report(rules: &Rules, magic: &str, edits: &[(&str, &str)]) -> CreationReport {
        let mut text = magical(PRIORITY, "type = \"adept\"", &format!("magic = {magic}\n"))
            .replacen("magic = \"E\"", "magic = \"B\"", 1)
            .replacen("skills = \"B\"", "skills = \"E\"", 1);
        for (from, to) in edits {
            assert!(text.contains(from), "no `{from}` in the fixture");
            text = text.replacen(from, to, 1);
        }
        Character::from_toml(&text).unwrap().creation_report(rules)
    }

    #[test]
    fn creation_magic_priority() {
        let rules = rules();
        let magic_errors = |report: CreationReport| -> Vec<String> {
            let magic = |e: &&String| e.contains("Magic") || e.contains("magic");
            report.errors.iter().filter(magic).cloned().collect()
        };
        assert_eq!(
            magic_errors(adept_report(&rules, "6", &[])),
            Vec::<String>::new()
        );
        assert_eq!(
            magic_errors(adept_report(&rules, "7", &[])),
            ["Magic: above maximum 6"]
        );
        let exceptional = [("attribute = \"agility\"", "attribute = \"magic\"")];
        assert_eq!(
            magic_errors(adept_report(&rules, "7", &exceptional)),
            Vec::<String>::new()
        );
        assert_eq!(
            magic_errors(adept_report(&rules, "5", &[])),
            ["Magic: below starting rating 6"]
        );
        // Magic at its maximum does not count toward the one-at-maximum rule.
        let agility_max = [("agility = 6", "agility = 7")];
        let report = adept_report(&rules, "6", &agility_max);
        assert!(!report.errors.iter().any(|e| e.contains("natural maximum")));
        assert_eq!(
            magic_errors(adept_report(
                &rules,
                "6",
                &[("magic = \"B\"", "magic = \"E\"")]
            )),
            ["magic type `adept`: not available at priority E"]
        );
        // Only the free ranks: a magic rating at its start costs nothing.
        let text = magical(PRIORITY, "type = \"adept\"", "magic = 6\n").replacen(
            "magic = \"E\"",
            "magic = \"B\"",
            1,
        );
        let character = Character::from_toml(&text).unwrap();
        assert_eq!(character.attribute_karma(&rules, Attribute::Magic), 0);

        let mundane = priority_report(&rules, &[("magic = \"E\"", "magic = \"D\"")]);
        assert!(
            mundane
                .warnings
                .contains(&"magic priority D: no magic type chosen".to_owned()),
            "{mundane:#?}"
        );
    }

    #[test]
    fn check_spell_picks() {
        let rules = rules();
        let errors = |spells: &str| {
            let magic = format!("type = \"magician\"\n{spells}");
            let text = magical(PRIORITY, &magic, "magic = 2\n");
            let mut e = Character::from_toml(&text).unwrap().check(&rules);
            e.retain(|e| {
                ["spell", "ritual", "preparation"]
                    .iter()
                    .any(|w| e.contains(w))
            });
            e
        };
        assert!(
            errors(
                "spell = [{ id = \"fireball\" }, { id = \"detect-object\", detail = \"guns\" }]"
            )
            .is_empty()
        );
        assert_eq!(
            errors(
                "spell = [{ id = \"nope\" }, { id = \"fireball\" }, { id = \"fireball\" }, { id = \"fireball\", detail = \"x\" }]"
            ),
            [
                "unknown spell `nope`",
                "spell `fireball`: listed twice",
                "spell `fireball`: takes no version",
            ]
        );
        assert_eq!(
            errors(
                "preparation = [{ id = \"increase-attribute\" }, { id = \"increase-attribute\", attribute = \"edge\" }, { id = \"detect-object\", detail = \" \" }]"
            ),
            [
                "preparation `increase-attribute`: needs a physical or mental `attribute`",
                "preparation `increase-attribute`: needs a physical or mental `attribute`",
                "preparation `detect-object`: needs a `detail`",
            ]
        );
        // The same spell as a spell and as a preparation, and per version.
        assert!(
            errors(
                "spell = [{ id = \"heal\" }, { id = \"increase-attribute\", attribute = \"body\" }, { id = \"increase-attribute\", attribute = \"logic\" }]\npreparation = [{ id = \"heal\" }]"
            )
            .is_empty()
        );
        assert_eq!(
            errors("ritual = [{ id = \"ward\" }, { id = \"ward\" }, { id = \"nope\" }]"),
            ["ritual `ward`: listed twice", "unknown ritual `nope`"]
        );
    }

    #[test]
    fn check_power_picks() {
        let rules = rules();
        let errors = |powers: &str| {
            let magic = format!("type = \"adept\"\npower = [{powers}]");
            let text = magical(BRICK, &magic, "magic = 6\n");
            let mut e = Character::from_toml(&text).unwrap().check(&rules);
            e.retain(|e| e.contains("power"));
            e
        };
        let fine = [
            r#"{ id = "astral-perception" }"#,
            r#"{ id = "improved-reflexes", level = 3 }"#,
            r#"{ id = "critical-strike", skill = "blades" }"#,
            r#"{ id = "critical-strike", skill = "exotic-melee-weapon", detail = "Whip" }"#,
            r#"{ id = "enhanced-accuracy", skill = "throwing-weapons" }"#,
            r#"{ id = "improved-ability", skill = "pistols", level = 1 }"#,
            r#"{ id = "improved-physical-attribute", attribute = "body", level = 1 }"#,
            r#"{ id = "improved-physical-attribute", attribute = "agility", level = 1 }"#,
            r#"{ id = "improved-potential", limit = "physical", level = 1 }"#,
            r#"{ id = "improved-sense", detail = "Direction Sense" }"#,
        ];
        assert_eq!(errors(&fine.join(", ")), Vec::<String>::new());
        let cases = [
            (r#"{ id = "nope" }"#, "unknown power `nope`"),
            (
                r#"{ id = "astral-perception", level = 1 }"#,
                "takes no level",
            ),
            (r#"{ id = "combat-sense" }"#, "needs a level"),
            (r#"{ id = "combat-sense", level = 0 }"#, "needs a level"),
            (
                r#"{ id = "improved-reflexes", level = 4 }"#,
                "needs a level from 1 to 3",
            ),
            (
                r#"{ id = "astral-perception", limit = "social" }"#,
                "takes no choice",
            ),
            (
                r#"{ id = "critical-strike", skill = "pistols" }"#,
                "skill `pistols` not allowed",
            ),
            (
                r#"{ id = "enhanced-accuracy", skill = "unarmed-combat" }"#,
                "not allowed",
            ),
            (
                r#"{ id = "critical-strike", skill = "exotic-melee-weapon" }"#,
                "needs a detail",
            ),
            (
                r#"{ id = "critical-strike", skill = "blades", detail = "x" }"#,
                "takes no detail",
            ),
            (
                r#"{ id = "critical-strike", skill = "nah" }"#,
                "unknown skill `nah`",
            ),
            (
                r#"{ id = "critical-strike", limit = "social" }"#,
                "needs a `skill`",
            ),
            (
                r#"{ id = "attribute-boost", attribute = "logic", level = 1 }"#,
                "Physical",
            ),
            (
                r#"{ id = "improved-potential", level = 1 }"#,
                "needs a `limit`",
            ),
            (
                r#"{ id = "improved-sense", detail = " " }"#,
                "needs a `detail`",
            ),
        ];
        for (power, error) in cases {
            let e = errors(power);
            assert!(e.len() == 1 && e[0].contains(error), "{power}: {e:?}");
        }
        // Q5: once per attribute; levels don't make it a different pick.
        let twice = r#"{ id = "improved-physical-attribute", attribute = "body", level = 1 }, { id = "improved-physical-attribute", attribute = "body", level = 2 }"#;
        assert_eq!(
            errors(twice),
            ["power `improved-physical-attribute`: listed twice"]
        );
    }

    #[test]
    fn power_effects() {
        let mut rules = rules();
        // Bought once: counts as level 1.
        let astral = rules
            .adept_powers
            .iter_mut()
            .find(|p| p.id == "astral-perception");
        astral.unwrap().effects.push(Effect::Dice {
            pool: Some(PoolTarget::Test(Test::Defense)),
            by: Amount::PerLevel { per_level: 1 },
            when: None,
        });
        let powers = r#"{ id = "improved-ability", skill = "pistols", level = 2 }, { id = "combat-sense", level = 3 }, { id = "astral-perception" }, { id = "improved-potential", limit = "mental", level = 2 }"#;
        let magic = format!("type = \"adept\"\npower = [{powers}]");
        let brick = Character::from_toml(&magical(BRICK, &magic, "magic = 6\n")).unwrap();
        let plain = Character::from_toml(BRICK).unwrap();
        assert_eq!(brick.check(&rules), Vec::<String>::new());
        let pistols = |c: &Character| c.dice_pool(&rules, "pistols", None).unwrap().modifier;
        assert_eq!(pistols(&brick) - pistols(&plain), 2);
        let defense = brick.test_pool(&rules, Test::Defense);
        let (rea, int) = (Attribute::Reaction, Attribute::Intuition);
        let sum = i32::from(brick.attribute(rea) + brick.attribute(int));
        assert_eq!((defense.base, defense.modifier), (sum, 4));
        let (after, before) = (brick.derived(&rules), plain.derived(&rules));
        assert_eq!(after.mental_limit, before.mental_limit + 2);
        assert_eq!(after.physical_limit, before.physical_limit);
        let tolerant = format!(
            "{}\n[[quality]]\nid = \"high-pain-tolerance\"\nrating = 1\n",
            magical(
                BRICK,
                "type = \"adept\"\npower = [{ id = \"pain-resistance\", level = 1 }]",
                "magic = 6\n"
            )
        );
        let errors = Character::from_toml(&tolerant)
            .unwrap()
            .creation_report(&rules)
            .errors;
        assert!(errors.contains(&"quality `high-pain-tolerance`: requirements not met".to_owned()));
    }

    #[test]
    fn creation_powers() {
        let rules = rules();
        // Brick (point-buy troll): Pistols 5.
        let character = |magic: &str, rating: u8| {
            let text = magical(BRICK, magic, &format!("magic = {rating}\n"));
            Character::from_toml(&text).unwrap()
        };
        let report = |c: &Character| {
            assert_eq!(c.check(&rules), Vec::<String>::new());
            let r = c.creation_report(&rules);
            let lines = r.errors.into_iter().chain(r.warnings);
            lines.filter(|l| l.contains("ower")).collect::<Vec<_>>()
        };
        let adept = |powers: &str, rating| {
            character(&format!("type = \"adept\"\npower = [{powers}]"), rating)
        };
        // 1.5 + 0.5 + 0.25 x 2 = 2.5 of Magic 3.
        let some = r#"{ id = "improved-reflexes", level = 1 }, { id = "critical-strike", skill = "blades" }, { id = "danger-sense", level = 2 }"#;
        let a = adept(some, 3);
        assert_eq!(a.power_points(&rules), (2.5, 3.0));
        assert_eq!(report(&a), ["Power Points: 0.5 unspent"]);
        assert_eq!(
            report(&adept(some, 2)),
            ["Power Points: 2.5 spent, 2 available"]
        );
        assert_eq!(
            report(&adept(r#"{ id = "danger-sense", level = 4 }"#, 3)),
            [
                "power `danger-sense`: level 4, at most Magic 3",
                "Power Points: 2 unspent",
            ]
        );
        // Q3: Pistols 5 allows at most ceil(7.5) - 5 = 3 levels.
        assert_eq!(
            report(&adept(
                r#"{ id = "improved-ability", skill = "pistols", level = 4 }"#,
                6
            )),
            [
                "power `improved-ability`: level 4, at most 3 for `pistols` rated 5",
                "Power Points: 4 unspent",
            ]
        );

        let mystic =
            |rest: &str, rating| character(&format!("type = \"mystic-adept\"\n{rest}"), rating);
        let m = mystic(
            "power-points = 2\npower = [{ id = \"astral-perception\" }]",
            3,
        );
        assert_eq!(m.karma(&rules).power_points, 10);
        assert_eq!(report(&m), ["Power Points: 1 unspent"]);
        assert_eq!(
            report(&mystic("power-points = 4", 3)),
            [
                "power points: 4, at most Magic 3",
                "Power Points: 4 unspent"
            ]
        );
        assert_eq!(
            report(&character("type = \"adept\"\npower-points = 1", 1)),
            [
                "power-points: only mystic adepts buy Power Points",
                "Power Points: 1 unspent",
            ]
        );
        assert_eq!(
            report(&character(
                "type = \"magician\"\npower = [{ id = \"astral-perception\" }]",
                1
            )),
            [
                "adept powers: not available to magician",
                "Power Points: 1 spent, 0 available",
            ]
        );
    }

    #[test]
    fn creation_spells() {
        let rules = rules();
        // Magician at B: Magic 4, 7 free spells, at most 8 (Magic x 2).
        let character = |magic: &str| {
            let text = magical(PRIORITY, magic, "magic = 4\n").replacen(
                "magic = \"E\"",
                "magic = \"B\"",
                1,
            );
            Character::from_toml(&text).unwrap()
        };
        let spells = |n: usize| {
            let ids = [
                "fireball", "heal", "manabolt", "punch", "clout", "blast", "stunbolt",
            ];
            let list: Vec<_> = ids
                .iter()
                .take(n)
                .map(|i| format!("{{ id = \"{i}\" }}"))
                .collect();
            format!("spell = [{}]", list.join(", "))
        };
        let report = |c: &Character| {
            let r = c.creation_report(&rules);
            let lines = r.errors.into_iter().chain(r.warnings);
            lines
                .filter(|l| {
                    ["spell", "ritual", "preparation"]
                        .iter()
                        .any(|w| l.contains(w))
                })
                .collect::<Vec<_>>()
        };
        let magician = |rest: &str| {
            character(&format!(
                "type = \"magician\"\nfree-skills = [\"pistols\"]\n{rest}"
            ))
        };
        let seven = magician(&spells(7));
        assert!(report(&seven).is_empty(), "{:?}", report(&seven));
        assert_eq!(seven.karma(&rules).spells, 0);
        assert_eq!(report(&magician(&spells(5))), ["5 of 7 free spells chosen"]);
        // Two beyond the free seven, 5 Karma each; nine is over the cap.
        let nine = magician(&format!(
            "{}\npreparation = [{{ id = \"heal\" }}]\nritual = [{{ id = \"ward\" }}]",
            spells(7)
        ));
        assert_eq!(nine.karma(&rules).spells, 10);
        assert_eq!(
            report(&nine),
            ["spells, rituals and preparations: 9, at most 8"]
        );

        let aspected = |aspect: &str, rest: &str| {
            character(&format!(
                "type = \"aspected-magician\"\naspect = \"{aspect}\"\n{rest}"
            ))
        };
        assert!(
            report(&aspected(
                "sorcery",
                "spell = [{ id = \"heal\" }]\nritual = [{ id = \"ward\" }]"
            ))
            .is_empty()
        );
        assert_eq!(
            report(&aspected("sorcery", "preparation = [{ id = \"heal\" }]")),
            ["preparations: skill `alchemy` not available to aspected-magician"]
        );
        assert_eq!(
            report(&aspected(
                "enchanting",
                "spell = [{ id = \"heal\" }]\nritual = [{ id = \"ward\" }]"
            )),
            [
                "spells: skill `spellcasting` not available to aspected-magician",
                "rituals: skill `ritual-spellcasting` not available to aspected-magician",
            ]
        );

        // Point-buy: no free spells.
        let text = magical(
            BRICK,
            "type = \"magician\"\nspell = [{ id = \"heal\" }]",
            "magic = 1\n",
        );
        let point_buy = Character::from_toml(&text).unwrap();
        assert_eq!(point_buy.karma(&rules).spells, 5);
        assert!(report(&point_buy).is_empty(), "{:?}", report(&point_buy));
    }

    #[test]
    fn creation_free_skills() {
        let rules = rules();
        let character = |magic: &str, attributes: &str, edits: &[(&str, &str)]| {
            let mut text =
                magical(PRIORITY, magic, attributes).replacen("magic = \"E\"", "magic = \"B\"", 1);
            for (from, to) in edits {
                assert!(text.contains(from), "no `{from}` in the fixture");
                text = text.replacen(from, to, 1);
            }
            Character::from_toml(&text).unwrap()
        };
        let free = |c: Character| {
            let report = c.creation_report(&rules);
            let lines = report.errors.into_iter().chain(report.warnings);
            lines
                .filter(|l| l.contains("free skill"))
                .collect::<Vec<_>>()
        };
        let adept = |skills: &str| format!("type = \"adept\"\nfree-skills = {skills}");
        let six = "magic = 6\n";
        assert_eq!(
            free(character(&adept("[\"pistols\"]"), six, &[])),
            Vec::<String>::new()
        );
        assert_eq!(
            free(character(&adept("[]"), six, &[])),
            ["magic type `adept`: 0 of 1 free skills chosen"]
        );
        assert_eq!(
            free(character(&adept("[\"pistols\", \"perception\"]"), six, &[])),
            ["magic type `adept`: 2 free skills, at most 1"]
        );
        // Ranks 5-6 above the free 4 with Karma: 2 x (5 + 6).
        let karma = character(
            &adept("[\"pistols\"]"),
            six,
            &[("rating = 6\npoints = 6", "rating = 6")],
        )
        .karma(&rules);
        assert_eq!(karma.active_skills, 22);

        let magician = "type = \"magician\"\nfree-skills = [\"pistols\"]";
        assert_eq!(
            free(character(magician, "magic = 4\n", &[])),
            [
                "free skill `pistols`: not allowed for magic type `magician`",
                "magic type `magician`: 1 of 2 free skills chosen",
            ]
        );
        let techno = "type = \"technomancer\"\nfree-skills = [\"hacking\", \"pistols\"]";
        let hacking = "[[skill]]\nid = \"hacking\"\nrating = 4\n\n[[skill]]\nid = \"pistols\"";
        assert_eq!(
            free(character(
                techno,
                "resonance = 4\n",
                &[("[[skill]]\nid = \"pistols\"", hacking)]
            )),
            [
                "free skill `pistols`: not allowed for magic type `technomancer`",
                "magic type `technomancer`: 2 of 3 free skills chosen",
            ]
        );

        // Aspected at B: the aspect group at 4; group points count above it.
        let aspected = "type = \"aspected-magician\"\naspect = \"sorcery\"";
        let c = character(aspected, "magic = 5\n", &[]);
        assert_eq!(c.skill_rating(&rules, "spellcasting", None), 4);
        let group_points = |c: Character| {
            let pools = c.pools(&rules);
            pools
                .into_iter()
                .find(|p| p.name == "skill group points")
                .unwrap()
                .used
        };
        assert_eq!(group_points(c), 5);
        let sorcery = ("stealth = 3", "stealth = 3\nsorcery = 5");
        assert_eq!(
            group_points(character(aspected, "magic = 5\n", &[sorcery])),
            6
        );
        let below = ("stealth = 3", "stealth = 3\nsorcery = 2");
        assert_eq!(
            character(aspected, "magic = 5\n", &[below]).check(&rules),
            ["skill group `sorcery`: below its free rating 4"]
        );
        let raised = (
            "[[skill]]\nid = \"pistols\"",
            "[[skill]]\nid = \"spellcasting\"\nrating = 5\npoints = 1\n\n[[skill]]\nid = \"pistols\"",
        );
        let report = character(aspected, "magic = 5\n", &[raised]).creation_report(&rules);
        assert!(
            report.errors.contains(
                &"skill `spellcasting`: points can't raise the bought group `sorcery`".to_owned()
            ),
            "{report:#?}"
        );
    }

    #[test]
    fn free_skill_allowed_filters() {
        let rules = rules();
        let allowed = |magic: &str, attributes: &str, extra: &str, ids: &[&str]| {
            let text =
                magical(PRIORITY, magic, attributes).replacen("magic = \"E\"", "magic = \"B\"", 1)
                    + extra;
            let c = Character::from_toml(&text).unwrap();
            ids.iter()
                .map(|id| c.free_skill_allowed(&rules, id))
                .collect::<Vec<_>>()
        };
        let ids = ["pistols", "spellcasting", "summoning", "nonexistent"];
        // Any active skill, but adepts can't take Spellcasting.
        assert_eq!(
            allowed("type = \"adept\"", "magic = 6\n", "", &ids),
            [true, false, false, false]
        );
        // Full: one of one chosen.
        let adept = "type = \"adept\"\nfree-skills = [\"pistols\"]";
        assert_eq!(
            allowed(adept, "magic = 6\n", "", &ids),
            [false, false, false, false]
        );
        // Magical only, and not chosen twice.
        let magician = "type = \"magician\"\nfree-skills = [\"spellcasting\"]";
        let spellcasting = "\n[[skill]]\nid = \"spellcasting\"\nrating = 4\n\n";
        assert_eq!(
            allowed(magician, "magic = 4\n", spellcasting, &ids),
            [false, false, true, false]
        );
        // Aspected magicians get a group, not skills.
        let aspected = "type = \"aspected-magician\"\naspect = \"sorcery\"";
        assert_eq!(
            allowed(aspected, "magic = 5\n", "", &ids),
            [false, false, false, false]
        );
    }

    #[test]
    fn creation_technomancer_point_buy() {
        let rules = rules();
        let techno = |resonance: &str| {
            let text = magical(
                BRICK,
                "type = \"technomancer\"",
                &format!("resonance = {resonance}\n"),
            );
            Character::from_toml(&text).unwrap()
        };
        let character = techno("3");
        assert_eq!(character.check(&rules), Vec::<String>::new());
        let karma = character.karma(&rules);
        // Resonance 1 -> 3: 5 x (2 + 3).
        assert_eq!((karma.magic_type, karma.attributes), (15, 75 + 25));
        assert_eq!(
            character.creation_report(&rules),
            CreationReport {
                errors: vec![],
                warnings: vec![
                    "free knowledge points: 4 unspent".to_owned(),
                    "Karma: 475 unspent, lost after creation".to_owned(),
                ],
            }
        );
        assert_eq!(
            techno("7").creation_report(&rules).errors,
            ["Resonance: above maximum 6"]
        );
        assert_eq!(
            techno("0").creation_report(&rules).errors,
            ["Resonance: below starting rating 1"]
        );
    }

    #[test]
    fn creation_sum_to_ten() {
        let rules = rules();
        let report = |from: &str, to: &str| {
            let text = PRIORITY
                .replacen("method = \"priority\"", "method = \"sum-to-ten\"", 1)
                .replacen(from, to, 1);
            Character::from_toml(&text).unwrap().creation_report(&rules)
        };
        // C A E B D = 2 + 4 + 0 + 3 + 1.
        assert_eq!(report("", ""), CreationReport::default());
        assert_eq!(
            report("resources = \"D\"", "resources = \"C\"").errors,
            ["Sum to Ten: 11 points spent, 10 available"]
        );
        // Letters repeat freely: C A E B E = 9.
        let repeated = report("resources = \"D\"", "resources = \"E\"");
        assert_eq!(
            repeated,
            CreationReport {
                errors: vec![],
                warnings: vec!["Sum to Ten: 1 points unspent".to_owned()],
            }
        );
    }

    #[test]
    fn creation_priority_pools() {
        let rules = rules();
        let report = |edits: &[(&str, &str)]| priority_report(&rules, edits);
        let errors = |edits: &[(&str, &str)]| report(edits).errors;
        let unarmed = "id = \"unarmed-combat\"\nrating = 5\npoints = 5";
        let unarmed_4 = "id = \"unarmed-combat\"\nrating = 4\npoints = 4";
        let gangs = "rating = 4\npoints = 4";

        // Elf at metatype C: 3 special attribute points.
        assert_eq!(
            report(&[
                ("charisma = 4\nedge = 4", "charisma = 4\nedge = 2"),
                ("edge = 3\n", "edge = 1\n"),
            ]),
            CreationReport {
                errors: vec![],
                warnings: vec!["special attribute points: 2 unspent".to_owned()],
            }
        );
        assert_eq!(
            errors(&[
                ("charisma = 4\nedge = 4", "charisma = 4\nedge = 5"),
                ("edge = 3\n", "edge = 4\n"),
            ]),
            ["special attribute points: 4 spent, 3 available"]
        );
        assert_eq!(
            errors(&[
                ("charisma = 4\nedge = 4", "charisma = 3\nedge = 4"),
                ("charisma = 1\n", ""),
            ]),
            ["attribute points: 23 spent, 24 available"]
        );
        assert_eq!(
            errors(&[(unarmed, unarmed_4)]),
            ["skill points: 35 spent, 36 available"]
        );
        assert_eq!(
            errors(&[("stealth = 3", "stealth = 2")]),
            ["skill group points: 4 spent, 5 available"]
        );

        // Free knowledge points (INT 5 + LOG 3) x 2 = 16; more come from skill points.
        assert_eq!(
            report(&[(gangs, "rating = 5\npoints = 5"), (unarmed, unarmed_4)]),
            CreationReport::default()
        );
        assert_eq!(
            errors(&[(gangs, "rating = 5\npoints = 5")]),
            ["skill points: 37 spent, 36 available"]
        );
        assert_eq!(
            report(&[(
                "rating = 6\npoints = 6\n\n[[contact]]",
                "rating = 5\npoints = 5\n\n[[contact]]"
            )])
            .warnings,
            ["free knowledge points: 1 unspent"]
        );

        // Core p.88-89: a bought group is not broken with points.
        let gymnastics = |pick: &str| {
            errors(&[
                (unarmed, unarmed_4),
                (
                    "[[knowledge]]",
                    &format!("[[skill]]\nid = \"gymnastics\"\n{pick}\n\n[[knowledge]]"),
                ),
            ])
        };
        let broken = ["skill `gymnastics`: points can't raise the bought group `athletics`"];
        assert_eq!(gymnastics("rating = 3\npoints = 1"), broken);
        assert_eq!(
            gymnastics(
                "rating = 2\ncustom-specializations = [\"Parkour\"]\nspecialization-points = 1"
            ),
            broken
        );
    }

    #[test]
    fn creation_priority_karma() {
        let rules = rules();
        let report = |edits: &[(&str, &str)]| priority_report(&rules, edits);
        let street = "level = \"street\"\n";
        let exceptional = "id = \"exceptional-attribute\"\nattribute = \"agility\"";
        let contact = "[[quality]]\nid = \"allergy\"";
        let second_contact = "[[contact]]\nname = \"Fence\"\nconnection = 4\nloyalty = 3\n\n[[quality]]\nid = \"allergy\"";

        // Street 13 Karma, spent 7 + 14 - 10 = 11 (contacts 6 within CHA 4 x 3): 2 carry over.
        assert_eq!(report(&[]), CreationReport::default());
        // Standard 25: 14 left.
        assert_eq!(
            report(&[(street, "")]).warnings,
            ["Karma: 14 unspent, only 7 carry over"]
        );
        // First Aid 5 -> 6 for 12 Karma.
        assert_eq!(
            report(&[(
                "id = \"first-aid\"\nrating = 5",
                "id = \"first-aid\"\nrating = 6"
            )])
            .errors,
            ["Karma: 23 spent, 13 available"]
        );
        // Contacts 13: 1 Karma beyond CHA 4 x 3 at street, none beyond x 6 at prime.
        assert_eq!(
            report(&[(contact, second_contact)]),
            CreationReport::default()
        );
        assert_eq!(
            report(&[(contact, second_contact), (street, "level = \"prime\"\n")]).warnings,
            ["Karma: 24 unspent, only 7 carry over"]
        );

        // Street pool: 13 + 25 negative - positive <= 26.
        let allergy = ("severity = \"mild\"", "severity = \"extreme\"");
        assert_eq!(
            report(&[allergy, (exceptional, "id = \"first-impression\"")]).errors,
            ["Karma pool: 27, at most 26 (starting + negative - positive qualities)"]
        );
        assert_eq!(
            report(&[
                allergy,
                (
                    exceptional,
                    "id = \"human-looking\"\n\n[[quality]]\nid = \"double-jointed\""
                ),
            ])
            .errors,
            Vec::<String>::new()
        );
    }

    #[test]
    fn karma_budget_totals() {
        let rules = rules();
        let budget = |text: &str| Character::from_toml(text).unwrap().karma_budget(&rules);
        // Totals worked by hand in creation_point_buy_budgets / creation_priority_karma.
        assert_eq!(budget(BRICK), (285, 800));
        assert_eq!(budget(PRIORITY), (11, 13));
    }

    #[test]
    fn pools_totals() {
        let rules = rules();
        let pools = |text: &str| -> Vec<_> {
            Character::from_toml(text)
                .unwrap()
                .pools(&rules)
                .into_iter()
                .map(|p| (p.name, p.used, p.available))
                .collect()
        };
        assert_eq!(pools(BRICK), [("free knowledge points", 0, 4)]);
        // Elf at C, attributes A, skills B (Core p.65); (INT 5 + LOG 3) x 2 free.
        assert_eq!(
            pools(PRIORITY),
            [
                ("special attribute points", 3, 3),
                ("attribute points", 24, 24),
                ("skill points", 36, 36),
                ("skill group points", 5, 5),
                ("free knowledge points", 16, 16),
            ]
        );
    }

    #[test]
    fn skill_rating_counts_groups() {
        let rules = rules();
        let character = Character::from_toml(PRIORITY).unwrap();
        let rating = |id, detail| character.skill_rating(&rules, id, detail);
        assert_eq!(rating("pistols", None), 6);
        assert_eq!(rating("gymnastics", None), 2);
        assert_eq!(rating("exotic-ranged-weapon", Some("Grapple gun")), 1);
        assert_eq!(rating("exotic-ranged-weapon", Some("Bow")), 0);
        assert_eq!(rating("hacking", None), 0);
    }

    fn effects<'a>(rules: &'a mut Rules, quality: &str) -> &'a mut Vec<Effect> {
        &mut rules
            .qualities
            .iter_mut()
            .find(|q| q.id == quality)
            .unwrap()
            .effects
    }

    #[test]
    fn dice_pool_applies_effects() {
        let mut rules = rules();
        let dice = |pool, by, when: Option<&str>| Effect::Dice {
            pool: Some(pool),
            by: Amount::Flat(by),
            when: when.map(str::to_owned),
        };
        effects(&mut rules, "allergy").clear();
        let pistols = || PoolTarget::Skill(SkillRef::Id("pistols".into()));
        effects(&mut rules, "exceptional-attribute").extend([
            dice(pistols(), 2, None),
            dice(PoolTarget::Attribute(Attribute::Agility), 1, None),
            dice(pistols(), 3, Some("in-darkness")),
        ]);
        // Granted by the elf metatype.
        let perception = PoolTarget::Skill(SkillRef::Id("perception".into()));
        effects(&mut rules, "low-light-vision").push(dice(perception, 1, None));
        let kyra = Character::from_toml(PRIORITY).unwrap();
        let pool = |skill, detail| {
            kyra.dice_pool(&rules, skill, detail)
                .map(|p| (p.base, p.modifier, p.conditional))
        };
        let darkness = vec![("in-darkness".to_owned(), 3)];
        assert_eq!(pool("pistols", None), Some((12, 3, darkness)));
        assert_eq!(pool("perception", None), Some((11, 1, vec![])));
        // Athletics 2 + Agility 6.
        assert_eq!(pool("gymnastics", None), Some((8, 1, vec![])));
        assert_eq!(pool("archery", None), Some((5, 1, vec![])));
        assert_eq!(
            pool("exotic-ranged-weapon", Some("Grapple gun")),
            Some((7, 1, vec![]))
        );
        assert_eq!(pool("exotic-ranged-weapon", Some("Bow")), None);
        assert_eq!(pool("arcana", None), None);
        assert_eq!(pool("no-such-skill", None), None);
    }

    #[test]
    fn test_pool_uses_the_formula() {
        let mut rules = rules();
        let dice = |pool| Effect::Dice {
            pool: Some(pool),
            by: Amount::Flat(1),
            when: None,
        };
        effects(&mut rules, "exceptional-attribute").extend([
            dice(PoolTarget::Test(Test::Memory)),
            dice(PoolTarget::Attribute(Attribute::Charisma)),
        ]);
        let kyra = Character::from_toml(PRIORITY).unwrap();
        let pool = |t| {
            let p = kyra.test_pool(&rules, t);
            (p.base, p.modifier)
        };
        let sum = |t: Test| {
            t.attributes()
                .iter()
                .map(|a| i32::from(kyra.attribute(*a)))
                .sum()
        };
        assert_eq!(pool(Test::Composure), (sum(Test::Composure), 1));
        assert_eq!(pool(Test::JudgeIntentions), (sum(Test::JudgeIntentions), 1));
        assert_eq!(pool(Test::Memory), (sum(Test::Memory), 1));
    }

    #[test]
    fn quality_dice() {
        let mut rules = rules();
        effects(&mut rules, "allergy").clear();
        let picks = concat!(
            "\n[[quality]]\nid = \"catlike\"\n",
            "\n[[quality]]\nid = \"natural-athlete\"\n",
            "\n[[quality]]\nid = \"photographic-memory\"\n",
            "\n[[quality]]\nid = \"toughness\"\n",
            "\n[[quality]]\nid = \"guts\"\n",
            "\n[[quality]]\nid = \"magic-resistance\"\nrating = 3\n",
        );
        let brick = Character::from_toml(&format!("{BRICK}{picks}")).unwrap();
        let modifier = |skill| brick.dice_pool(&rules, skill, None).unwrap().modifier;
        assert_eq!(modifier("sneaking"), 2);
        assert_eq!(modifier("running"), 2);
        assert_eq!(modifier("gymnastics"), 2);
        assert_eq!(modifier("escape-artist"), 0);
        assert_eq!(brick.test_pool(&rules, Test::Memory).modifier, 2);
        // Body 7 + troll dermal armor 1, Toughness +1.
        let damage = brick.test_pool(&rules, Test::DamageResistance);
        assert_eq!((damage.base, damage.modifier), (8, 1));
        let mut situational = brick.situational_dice(&rules);
        situational.sort();
        let expected = [("resisting-fear", 2), ("resisting-spells", 3)];
        assert_eq!(situational, expected.map(|(c, n)| (c.to_owned(), n)));

        let dwarf = Character::from_toml(&BRICK.replacen("troll", "dwarf", 1)).unwrap();
        // Body 7 + Willpower 1, dwarf trait +2.
        let toxin = dwarf.test_pool(&rules, Test::ToxinResistance);
        assert_eq!((toxin.base, toxin.modifier), (8, 2));
        let pathogens = [("resisting-pathogens".to_owned(), 2)];
        assert_eq!(dwarf.situational_dice(&rules), pathogens);
    }

    #[test]
    fn conditional_quality_effects() {
        let rules = rules();
        // BRICK has a common, mild allergy.
        let picks = |severity: &str| {
            let picks =
                "\n[[quality]]\nid = \"juryrigger\"\n\n[[quality]]\nid = \"social-stress\"\n";
            let brick = BRICK.replacen("\"mild\"", &format!("\"{severity}\""), 1);
            Character::from_toml(&format!("{brick}{picks}")).unwrap()
        };
        let pool = |c: &Character, skill| c.dice_pool(&rules, skill, None).unwrap();
        let exposure = |n| vec![("allergen-exposure".to_owned(), n)];
        let attack = |n| ("allergen-attack".to_owned(), n);

        let mild = picks("mild");
        assert_eq!(pool(&mild, "running").conditional, exposure(-2));
        assert_eq!(pool(&mild, "perception").conditional, vec![]);
        let surprise = mild.test_pool(&rules, Test::Surprise);
        assert_eq!(surprise.conditional, exposure(-2));
        // Agility 1 + Body 7.
        assert_eq!(mild.test_pool(&rules, Test::UnsteadyHands).base, 8);
        assert_eq!(mild.situational_dice(&rules), vec![attack(-1)]);
        let armorer = pool(&mild, "armorer");
        let juryrigging = Some("juryrigging".to_owned());
        assert_eq!(armorer.conditional, vec![("juryrigging".to_owned(), 2)]);
        assert_eq!(armorer.threshold, vec![(juryrigging, -1)]);
        assert_eq!(pool(&mild, "leadership").glitch, vec![(None, -1)]);
        assert_eq!(pool(&mild, "negotiation").glitch, vec![]);

        let severe = picks("severe");
        assert_eq!(pool(&severe, "running").conditional, vec![]);
        let mut situational = severe.situational_dice(&rules);
        situational.sort();
        assert_eq!(situational, [attack(-3), exposure(-4).remove(0)]);
    }

    #[test]
    fn karma_part_dice() {
        let mut rules = rules();
        effects(&mut rules, "allergy").clear();
        let brick = |resists: &str, category: &str| {
            let picks = format!(
                "\n[[quality]]\nid = \"resistance-to-pathogens-toxins\"\n\
                 parts = {{ resists = \"{resists}\" }}\n\
                 \n[[quality]]\nid = \"home-ground\"\nparts = {{ category = \"{category}\" }}\n"
            );
            Character::from_toml(&format!("{BRICK}{picks}")).unwrap()
        };
        let toxin = |c: &Character| c.test_pool(&rules, Test::ToxinResistance).modifier;
        let situational = |c: &Character| {
            let mut dice = c.situational_dice(&rules);
            dice.sort();
            dice
        };
        let dice = |pairs: &[(&str, i32)]| -> Vec<(String, i32)> {
            pairs.iter().map(|&(c, n)| (c.to_owned(), n)).collect()
        };

        let both = brick("both", "the-transporter");
        assert_eq!(toxin(&both), 1);
        let expected = dice(&[("chasing-on-home-ground", 2), ("resisting-pathogens", 1)]);
        assert_eq!(situational(&both), expected);
        let sneaking = both.dice_pool(&rules, "sneaking", None).unwrap();
        assert_eq!(sneaking.conditional, dice(&[("evading-on-home-ground", 2)]));

        let toxins = brick("toxins", "astral-acclimation");
        assert_eq!(toxin(&toxins), 1);
        assert_eq!(situational(&toxins), vec![]);
        assert_eq!(toxin(&brick("pathogens", "digital-turf")), 0);
    }

    #[test]
    fn addiction_effects() {
        let mut rules = rules();
        effects(&mut rules, "allergy").clear();
        let brick = |severity: &str| {
            let pick = format!(
                "\n[[quality]]\nid = \"addiction\"\nparts = {{ severity = \"{severity}\" }}\n"
            );
            Character::from_toml(&format!("{BRICK}{pick}")).unwrap()
        };
        let social = |c: &Character| {
            let etiquette = c.dice_pool(&rules, "etiquette", None).unwrap().modifier;
            let tests = [Test::Composure, Test::JudgeIntentions, Test::Memory];
            (etiquette, tests.map(|t| c.test_pool(&rules, t).modifier))
        };
        let withdrawal = |c: &Character| c.situational_dice(&rules);

        assert_eq!(social(&brick("mild")), (0, [0, 0, 0]));
        assert_eq!(
            withdrawal(&brick("mild")),
            vec![("in-withdrawal".to_owned(), -2)]
        );
        assert_eq!(social(&brick("severe")), (-2, [-2, -2, 0]));
        assert_eq!(social(&brick("burnout")), (-3, [-3, -3, 0]));
        assert_eq!(
            withdrawal(&brick("burnout")),
            vec![("in-withdrawal".to_owned(), -6)]
        );
    }

    #[test]
    fn first_impression_and_combat_paralysis() {
        let mut rules = rules();
        effects(&mut rules, "allergy").clear();
        let brick = |id: &str| {
            Character::from_toml(&format!("{BRICK}\n[[quality]]\nid = \"{id}\"\n")).unwrap()
        };

        let first = brick("first-impression");
        let etiquette = first.dice_pool(&rules, "etiquette", None).unwrap();
        assert_eq!(etiquette.modifier, 0);
        assert_eq!(etiquette.conditional, vec![("first-meeting".to_owned(), 2)]);

        let frozen = brick("combat-paralysis");
        let surprise = Character::from_toml(BRICK)
            .unwrap()
            .test_pool(&rules, Test::Surprise);
        assert_eq!(
            frozen.test_pool(&rules, Test::Surprise).modifier,
            surprise.modifier - 3
        );
        let composure = frozen.test_pool(&rules, Test::Composure);
        assert_eq!(composure.modifier, 0);
        assert_eq!(composure.threshold, vec![(Some("in-combat".to_owned()), 1)]);
    }

    #[test]
    fn attribute_max_applies_qualities() {
        let rules = rules();
        let character = Character::from_toml(PRIORITY).unwrap();
        let max = |c: &Character, a| c.attribute_max(&rules, a);
        assert_eq!(max(&character, Attribute::Agility), Some(8));
        assert_eq!(max(&character, Attribute::Body), Some(6));
        assert_eq!(max(&character, Attribute::Edge), Some(6));
        assert_eq!(max(&character, Attribute::Magic), Some(6));

        let lucky =
            Character::from_toml(&POINT_BUY.replace("high-pain-tolerance", "lucky")).unwrap();
        assert_eq!(max(&lucky, Attribute::Edge), Some(7));
        assert_eq!(max(&lucky, Attribute::Body), Some(10));
    }

    #[test]
    fn karma_priority_fixture() {
        let rules = rules();
        let character = Character::from_toml(PRIORITY).unwrap();
        assert_eq!(
            character.karma(&rules),
            Karma {
                metatype: 0,
                magic_type: 0,
                spells: 0,
                power_points: 0,
                attributes: 0,
                active_skills: 0,
                // Perception's, bought with Karma.
                specializations: 7,
                knowledge: 0,
                contacts: 6,
                positive_qualities: 14,
                negative_qualities: 10,
            }
        );

        let addicted = PRIORITY.replace(
            "id = \"allergy\"\ndetail = \"Pollen\"\n\n[quality.parts]\nprevalence = \"common\"\nseverity = \"mild\"",
            "id = \"addiction\"\nparts = { severity = \"burnout\" }",
        );
        let addicted = Character::from_toml(&addicted).unwrap();
        assert_eq!(addicted.karma(&rules).negative_qualities, 25);
    }

    /// The Firearms group of Core p.129 at creation: group 5, Automatics 6.
    const BRICK: &str = r#"name = "Brick"
metatype = "troll"

[creation]
method = "point-buy"

[attributes]
body = 7
agility = 1
reaction = 1
strength = 5
willpower = 1
logic = 1
intuition = 1
charisma = 1
edge = 2

[[skill]]
id = "automatics"
rating = 6
specializations = ["assault-rifles"]

[[skill]]
id = "longarms"
rating = 5

[[skill]]
id = "pistols"
rating = 5
specializations = ["semi-automatics"]

[[skill]]
id = "unarmed-combat"
rating = 2

[[knowledge]]
name = "English"
kind = "language"
native = true

[[knowledge]]
name = "Seattle gangs"
kind = "street"
rating = 3

[[contact]]
name = "Fixer"
connection = 4
loyalty = 2

[[quality]]
id = "high-pain-tolerance"
rating = 2

[[quality]]
id = "allergy"
parts = { prevalence = "common", severity = "mild" }
"#;

    #[test]
    fn karma_point_buy() {
        let rules = rules();
        let character = Character::from_toml(BRICK).unwrap();
        assert_eq!(character.check(&rules), Vec::<String>::new());
        assert_eq!(
            character.karma(&rules),
            Karma {
                metatype: 90,
                magic_type: 0,
                spells: 0,
                power_points: 0,
                attributes: 75,
                // Group 5 x (1..=5) = 75, Automatics 12, Unarmed Combat 6.
                active_skills: 93,
                specializations: 14,
                knowledge: 6,
                contacts: 6,
                positive_qualities: 14,
                negative_qualities: 10,
            }
        );
    }

    #[test]
    fn karma_splits_groups_for_point_buy_only() {
        let rules = rules();
        let active = |text: &str| {
            Character::from_toml(text)
                .unwrap()
                .karma(&rules)
                .active_skills
        };
        let no_longarms = BRICK.replace("[[skill]]\nid = \"longarms\"\nrating = 5\n\n", "");
        assert_eq!(active(&no_longarms), 42 + 30 + 6);
        let priority = BRICK.replace(
            "method = \"point-buy\"",
            "method = \"priority\"\npriorities = { metatype = \"A\", attributes = \"B\", magic = \"E\", skills = \"C\", resources = \"D\" }",
        );
        assert_eq!(active(&priority), 42 + 30 + 30 + 6);
    }

    const EXTRA_SKILLS: &str = "[[skill]]\nid = \"perception\"\nrating = 6\n\n\
        [[skill]]\nid = \"sneaking\"\nrating = 6\n\n\
        [[skill]]\nid = \"gymnastics\"\nrating = 6\n\n[[knowledge]]\nname = \"English\"";

    fn converted(rules: &Rules, text: &str, sum_to_ten: bool) -> Character {
        let mut character = Character::from_toml(text).unwrap();
        character.convert_from_point_buy(rules, sum_to_ten);
        assert_eq!(character.check(rules), Vec::<String>::new());
        character
    }

    fn priorities(letters: [Priority; 4]) -> Priorities {
        let [metatype, attributes, skills, resources] = letters;
        Priorities {
            metatype,
            attributes,
            magic: Priority::E,
            skills,
            resources,
        }
    }

    fn points(character: &Character) -> Vec<(&str, u8, u8)> {
        let skills = character.skills.iter();
        skills
            .map(|s| (s.id.as_str(), s.points, s.specialization_points))
            .collect()
    }

    #[test]
    fn convert_brick() {
        use Priority::*;
        let rules = rules();
        // Covered Karma: Edge 2 = 10 (troll special points at A only), Body 6-7 = 65
        // (any letter), skills 42 + 30 + 30 + 6 + two specs 14 = 122 (A-D; E's
        // 18 points leave Unarmed Combat, 6). Best 197 with metatype A; on the
        // tie the better Resources letter wins, then the first in A-E order.
        let brick = converted(&rules, BRICK, false);
        let p = priorities([A, C, D, B]);
        assert_eq!(
            brick.creation,
            Creation::Priority {
                level: None,
                priorities: p
            }
        );
        let attributes = [(Attribute::Body, 2), (Attribute::Edge, 1)];
        assert_eq!(brick.attribute_points, BTreeMap::from(attributes));
        assert!(brick.skill_groups.is_empty());
        let skills = [
            ("automatics", 6, 1),
            ("longarms", 5, 0),
            ("pistols", 5, 1),
            ("unarmed-combat", 2, 0),
        ];
        assert_eq!(points(&brick), skills);
        let karma = brick.karma(&rules);
        assert_eq!(
            karma.attributes + karma.active_skills + karma.specializations,
            0
        );

        // Metatype A costs 4: Resources A needs attributes + skills to cost 2.
        let brick = converted(&rules, BRICK, true);
        let p = priorities([A, D, D, A]);
        assert_eq!(
            brick.creation,
            Creation::SumToTen {
                level: None,
                priorities: p
            }
        );
        assert_eq!(points(&brick), skills);

        // Edge at minimum, 38 skill points: skills A covers all, B loses 6, so
        // skills take A and the troll, at A or B only, takes B.
        let busy = BRICK
            .replace("edge = 2", "edge = 1")
            .replace("[[knowledge]]\nname = \"English\"", EXTRA_SKILLS);
        let busy = converted(&rules, &busy, false);
        let p = priorities([B, D, A, C]);
        assert_eq!(
            busy.creation,
            Creation::Priority {
                level: None,
                priorities: p
            }
        );
    }

    #[test]
    fn convert_buys_complete_groups() {
        use Priority::*;
        let rules = rules();
        // Firearms 5/5/5 without specs, 37 skill points: skills B (36 + 5 group
        // points) covers all only with the group, A covers all without it.
        // Metatype A for Edge, so skills B.
        let text = BRICK
            .replace(
                "rating = 6\nspecializations = [\"assault-rifles\"]",
                "rating = 5",
            )
            .replace(
                "rating = 5\nspecializations = [\"semi-automatics\"]",
                "rating = 5",
            )
            .replace(
                "id = \"unarmed-combat\"\nrating = 2",
                "id = \"unarmed-combat\"\nrating = 4",
            )
            .replace("[[knowledge]]\nname = \"English\"", EXTRA_SKILLS);
        let c = converted(&rules, &text, false);
        let p = priorities([A, D, B, C]);
        assert_eq!(
            c.creation,
            Creation::Priority {
                level: None,
                priorities: p
            }
        );
        assert_eq!(
            c.skill_groups,
            BTreeMap::from([("firearms".to_string(), 5)])
        );
        let skills = [
            ("unarmed-combat", 4, 0),
            ("perception", 6, 0),
            ("sneaking", 6, 0),
            ("gymnastics", 6, 0),
        ];
        assert_eq!(points(&c), skills);
        assert_eq!(c.karma(&rules).active_skills, 0);
    }

    #[test]
    fn convert_picks_magic_letter() {
        use Priority::*;
        let rules = rules();
        let brick_skills = [
            ("automatics", 6, 1),
            ("longarms", 5, 0),
            ("pistols", 5, 1),
            ("unarmed-combat", 2, 0),
        ];
        // Adept Magic 3: only D (rating 2) fits; type 20 + rank 2 = 30. Metatype A's
        // 5 special points take Edge 2 and Magic 3. Skills C (122), attributes E (65),
        // so Resources B.
        let adept = magical(BRICK, "type = \"adept\"", "magic = 3\n");
        let c = converted(&rules, &adept, false);
        let p = Priorities {
            magic: D,
            ..priorities([A, E, C, B])
        };
        assert_eq!(
            c.creation,
            Creation::Priority {
                level: None,
                priorities: p
            }
        );
        let attributes = [
            (Attribute::Body, 2),
            (Attribute::Edge, 1),
            (Attribute::Magic, 1),
        ];
        assert_eq!(c.attribute_points, BTreeMap::from(attributes));
        assert_eq!(points(&c), brick_skills);
        let karma = c.karma(&rules);
        assert_eq!((karma.magic_type, karma.attributes), (0, 0));

        // Magic 1 is below every adept option: magic stays E, as for Brick.
        let low = magical(BRICK, "type = \"adept\"", "magic = 1\n");
        let c = converted(&rules, &low, false);
        assert_eq!(
            c.creation,
            Creation::Priority {
                level: None,
                priorities: priorities([A, C, D, B])
            }
        );
        assert!(
            c.creation_report(&rules)
                .errors
                .contains(&"magic type `adept`: not available at priority E".to_owned())
        );

        // Aspected sorcery, Magic 5, members at 4. Magic B: 15 + ranks 2-5 (70)
        // + free group 3 x 20 = 145; Edge 10 (metatype A), attributes E 65,
        // skills D 122 = 342, Resources C. Magic D (skills B, Resources C) ties
        // at 342 but comes later; Magic C reaches 342 only with Resources D.
        let sorcery = "[[skill]]\nid = \"spellcasting\"\nrating = 4\n\n\
            [[skill]]\nid = \"counterspelling\"\nrating = 4\n\n\
            [[skill]]\nid = \"ritual-spellcasting\"\nrating = 4\n\n[[knowledge]]";
        let aspected = magical(
            &BRICK.replacen("[[knowledge]]", sorcery, 1),
            "type = \"aspected-magician\"\naspect = \"sorcery\"",
            "magic = 5\n",
        );
        let c = converted(&rules, &aspected, false);
        let p = Priorities {
            magic: B,
            ..priorities([A, E, D, C])
        };
        assert_eq!(
            c.creation,
            Creation::Priority {
                level: None,
                priorities: p
            }
        );
        assert!(c.skill_groups.is_empty());
        assert_eq!(points(&c), brick_skills);
        assert_eq!(c.skill_rating(&rules, "spellcasting", None), 4);
        let karma = c.karma(&rules);
        assert_eq!(
            karma.attributes + karma.active_skills + karma.specializations,
            0
        );
        // Only Brick's unspent pools; nothing about magic or the free group.
        assert_eq!(
            c.creation_report(&rules).errors,
            [
                "attribute points: 2 spent, 12 available",
                "skill points: 20 spent, 22 available"
            ]
        );
    }

    #[test]
    fn derived_applies_quality_stats() {
        let rules = rules();
        let brick = Character::from_toml(BRICK).unwrap();
        let plain = brick.derived(&rules);
        // Troll traits; High Pain Tolerance 2.
        assert_eq!((plain.reach, plain.armor), (1, 1));
        assert_eq!((plain.wound_interval, plain.wound_boxes_ignored), (3, 2));
        let picks = concat!(
            "\n[[quality]]\nid = \"will-to-live\"\nrating = 2\n",
            "\n[[quality]]\nid = \"low-pain-tolerance\"\n",
            "\n[[quality]]\nid = \"natural-hardening\"\n",
        );
        let d = Character::from_toml(&format!("{BRICK}{picks}"))
            .unwrap()
            .derived(&rules);
        assert_eq!(d.overflow, plain.overflow + 2);
        assert_eq!((d.wound_interval, d.wound_boxes_ignored), (2, 2));
        assert_eq!(d.biofeedback_filtering, 1);
    }

    #[test]
    fn notoriety_and_chosen_limits() {
        let rules = rules();
        let with = |picks: &str| Character::from_toml(&format!("{BRICK}{picks}")).unwrap();
        let plain = with("").derived(&rules);
        assert_eq!(plain.notoriety, 0);
        let picks = concat!(
            "\n[[quality]]\nid = \"bad-rep\"\n",
            "\n[[quality]]\nid = \"lucky\"\n",
            "\n[[quality]]\nid = \"sinner-layered\"\nparts = { sin = \"criminal\" }\n",
            "\n[[quality]]\nid = \"indomitable\"\nrating = 3\nlimits = { physical = 2, social = 1 }\n",
        );
        let character = with(picks);
        assert_eq!(character.check(&rules), Vec::<String>::new());
        let d = character.derived(&rules);
        assert_eq!(d.notoriety, 3);
        assert_eq!(
            (d.physical_limit, d.mental_limit, d.social_limit),
            (
                plain.physical_limit + 2,
                plain.mental_limit,
                plain.social_limit + 1
            )
        );
        let national = with(&picks.replace("criminal", "national")).derived(&rules);
        assert_eq!(national.notoriety, 2);
        // Positive qualities never take it below 0.
        let bland = with("\n[[quality]]\nid = \"blandness\"\n").derived(&rules);
        assert_eq!(bland.notoriety, 0);

        let errors = with(&picks.replace("social = 1", "social = 0")).check(&rules);
        assert!(
            errors
                .iter()
                .any(|e| e.contains("`limits` must add up to the rating"))
        );
        let errors = with("\n[[quality]]\nid = \"lucky\"\nlimits = { mental = 1 }\n").check(&rules);
        assert!(errors.iter().any(|e| e.contains("takes no limits")));
    }

    #[test]
    fn chosen_skill_qualities() {
        let rules = rules();
        let with = |edits: &[(&str, &str)], picks: &str| {
            let mut text = PRIORITY.to_owned();
            for (from, to) in edits {
                assert!(text.contains(from), "no `{from}` in the fixture");
                text = text.replacen(from, to, 1);
            }
            Character::from_toml(&format!("{text}{picks}")).unwrap()
        };
        let quality = |id: &str, pick: &str| format!("\n[[quality]]\nid = \"{id}\"\n{pick}\n");
        let above = |c: &Character| -> Vec<String> {
            let report = c.creation_report(&rules);
            report
                .errors
                .into_iter()
                .filter(|e| e.contains("above"))
                .collect()
        };

        // Aptitude: 7 for the named skill only, active or knowledge.
        let pistols_7 = [("rating = 6", "rating = 7")];
        let japanese_7 = [(
            "kind = \"language\"\nrating = 6",
            "kind = \"language\"\nrating = 7",
        )];
        let c = with(&pistols_7, &quality("aptitude", "skill = \"pistols\""));
        assert_eq!(c.check(&rules), Vec::<String>::new());
        assert_eq!(above(&c), Vec::<String>::new());
        let c = with(
            &japanese_7,
            &quality("aptitude", "knowledge = \"Japanese\""),
        );
        assert_eq!(above(&c), Vec::<String>::new());
        let c = with(&japanese_7, &quality("aptitude", "skill = \"pistols\""));
        assert_eq!(above(&c), ["knowledge `Japanese`: above 6"]);
        let grapple = quality(
            "aptitude",
            "skill = \"exotic-ranged-weapon\"\ndetail = \"Grapple gun\"",
        );
        let c = with(&[], &grapple);
        assert_eq!(c.check(&rules), Vec::<String>::new());
        let exotic = |detail| SkillKey::Active("exotic-ranged-weapon", Some(detail));
        assert_eq!(c.skill_max(&rules, exotic("Grapple gun")), 7);
        assert_eq!(c.skill_max(&rules, exotic("Net gun")), 6);

        // Loss of Confidence: -2 dice on the named skill, rated 4 or more.
        let plain = with(&[], "").dice_pool(&rules, "perception", None).unwrap();
        let c = with(
            &[],
            &quality("loss-of-confidence", "skill = \"perception\""),
        );
        let pool = c.dice_pool(&rules, "perception", None).unwrap();
        assert_eq!(pool.modifier, plain.modifier - 2);
        let pistols = |c: &Character| c.dice_pool(&rules, "pistols", None).unwrap().modifier;
        assert_eq!(pistols(&c), pistols(&with(&[], "")));
        let low = |c: &Character| {
            let report = c.creation_report(&rules);
            report
                .errors
                .into_iter()
                .any(|e| e.contains("skill rated below 4"))
        };
        assert!(!low(&c));
        assert!(!low(&with(
            &[],
            &quality("loss-of-confidence", "knowledge = \"Seattle gangs\"")
        )));
        let c = with(
            &[],
            &quality("loss-of-confidence", "knowledge = \"English\""),
        );
        assert!(low(&c));
        let grapple = grapple.replace("aptitude", "loss-of-confidence");
        assert!(low(&with(&[], &grapple)));

        let errors = |pick: &str| with(&[], pick).check(&rules);
        let cases = [
            (quality("aptitude", ""), "needs a skill"),
            (quality("lucky", "skill = \"pistols\""), "takes no skill"),
            (
                quality("aptitude", "skill = \"juggling\""),
                "unknown skill `juggling`",
            ),
            (
                quality("aptitude", "skill = \"exotic-ranged-weapon\""),
                "needs a detail",
            ),
            (
                quality("aptitude", "skill = \"pistols\"\ndetail = \"Hold-outs\""),
                "takes no detail",
            ),
            (
                quality("aptitude", "knowledge = \"Klingon\""),
                "no knowledge skill `Klingon`",
            ),
            (
                quality("aptitude", "skill = \"pistols\"\nknowledge = \"Japanese\""),
                "names both a skill and a knowledge skill",
            ),
        ];
        for (pick, message) in cases {
            let errors = errors(&pick);
            assert!(
                errors.iter().any(|e| e.contains(message)),
                "no `{message}` in {errors:#?}"
            );
        }
    }

    #[test]
    fn matrix_action_qualities() {
        let rules = rules();
        let brick = |picks: &str| Character::from_toml(&format!("{BRICK}{picks}")).unwrap();
        let quality = |id: &str, pick: &str| format!("\n[[quality]]\nid = \"{id}\"\n{pick}\n");
        let slinger = |id: &str| quality(id, "matrix-action = \"brute-force\"");
        let pool = |c: &Character, action| c.matrix_pool(&rules, action).unwrap();

        // The test's attribute replaces the skill's linked one (Control Device: Intuition).
        let plain = brick("");
        let attribute = |a| i32::from(plain.attributes[&a]);
        let decker = brick("\n[[skill]]\nid = \"electronic-warfare\"\nrating = 1\n");
        let ew = decker
            .dice_pool(&rules, "electronic-warfare", None)
            .unwrap();
        assert_eq!(
            pool(&decker, "control-device").base - ew.base,
            attribute(Attribute::Intuition) - attribute(Attribute::Logic)
        );

        // Codeslinger and Codeblock: +2 / -2 on the named action only.
        let cybercombat = |c: &Character| c.dice_pool(&rules, "cybercombat", None).unwrap();
        for (id, by) in [("codeslinger", 2), ("codeblock", -2)] {
            let c = brick(&slinger(id));
            assert_eq!(c.check(&rules), Vec::<String>::new());
            assert_eq!(pool(&c, "brute-force").modifier, by);
            assert_eq!(pool(&c, "crash-program").modifier, 0);
            assert_eq!(cybercombat(&c), cybercombat(&plain));
        }

        let errors = |pick: &str| brick(pick).check(&rules);
        let cases = [
            (quality("codeslinger", ""), "needs a Matrix action"),
            (slinger("lucky"), "takes no Matrix action"),
            (
                quality("codeslinger", "matrix-action = \"juggling\""),
                "unknown Matrix action `juggling`",
            ),
            (
                quality("codeblock", "matrix-action = \"change-icon\""),
                "Matrix action `change-icon` has no test",
            ),
        ];
        for (pick, error) in cases {
            let errors = errors(&pick);
            assert!(errors.iter().any(|e| e.ends_with(error)), "{errors:?}");
        }

        // Ruling (user): only a character with Resonance erases Matrix signatures.
        let erase = quality("codeslinger", "matrix-action = \"erase-matrix-signature\"");
        let c = brick(&erase);
        assert_eq!(c.matrix_pool(&rules, "erase-matrix-signature"), None);
        assert!(c.creation_report(&rules).errors.contains(
            &"matrix action `erase-matrix-signature`: not available to mundanes".to_owned()
        ));
        let techno = magical(BRICK, "type = \"technomancer\"", "resonance = 3\n");
        let c = Character::from_toml(&format!("{techno}{erase}")).unwrap();
        assert_eq!(pool(&c, "erase-matrix-signature").modifier, 2);
        assert!(
            !c.creation_report(&rules)
                .errors
                .iter()
                .any(|e| e.starts_with("matrix action"))
        );
    }

    /// Mega Pulse, Core p.108; Resonance left out.
    #[test]
    fn derived_matches_core_sample() {
        let character = Character::from_toml(
            r#"name = "Mega Pulse"
metatype = "human"

[creation]
method = "point-buy"

[attributes]
body = 3
agility = 2
reaction = 2
strength = 3
willpower = 3
logic = 4
intuition = 4
charisma = 3
edge = 3
"#,
        )
        .unwrap();
        assert_eq!(
            character.derived(&rules()),
            Derived {
                initiative: Initiative { base: 6, dice: 1 },
                astral_initiative: Initiative { base: 8, dice: 2 },
                physical_limit: 4,
                mental_limit: 5,
                social_limit: 5,
                physical_monitor: 10,
                stun_monitor: 10,
                overflow: 3,
                lift: 45,
                carry: 30,
                walk: 4,
                run: 8,
                armor: 0,
                reach: 0,
                biofeedback_filtering: 0,
                wound_interval: 3,
                wound_boxes_ignored: 0,
                notoriety: 0,
            }
        );
        let test = |t| character.test_pool(&rules(), t).base;
        assert_eq!(
            [Test::Composure, Test::JudgeIntentions, Test::Memory].map(test),
            [6, 7, 7]
        );
    }
}
