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
mod tests;
