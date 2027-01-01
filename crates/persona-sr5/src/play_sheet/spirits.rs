//! What the character can summon, in numbers for the Forces around their Magic.

use super::*;
use persona_sr5_core::character::Scope;
use persona_sr5_core::names::{sense_name, skills_name};
use persona_sr5_core::rules::{ENHANCED_SENSES, SKILL_POWER, Sense, Senses, Spirit, SpiritStats};

pub(super) static SUMMONING: SkillId = SkillId::new("skill/summoning");
pub(super) static BINDING: SkillId = SkillId::new("skill/binding");
/// How far the Forces of the tables are from the Magic.
const AROUND: u8 = 2;
/// In the order of the columns.
const ATTRIBUTES: [Attribute; 8] = [
    Attribute::Body,
    Attribute::Agility,
    Attribute::Reaction,
    Attribute::Strength,
    Attribute::Willpower,
    Attribute::Logic,
    Attribute::Intuition,
    Attribute::Charisma,
];

#[derive(Debug, Serialize)]
pub(super) struct Spirits {
    magic: u8,
    /// The highest Force.
    highest: u8,
    summoning: Conjuring,
    /// Only for who has learned it.
    binding: Option<Conjuring>,
    /// What all types have alike.
    forces: Vec<Alike>,
    types: Vec<Kind>,
    /// Boxes enough for any type at the highest of these Forces, to fill in by hand.
    physical_boxes: u8,
    stun_boxes: u8,
}

#[derive(Debug, Serialize)]
struct Conjuring {
    name: String,
    dice: i32,
    /// But for what is about one type.
    remarks: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Alike {
    force: u8,
    astral_initiative: String,
    stun: u8,
    armor: u8,
    optional_powers: u8,
    /// Whether the Drain is Physical.
    physical_drain: bool,
    /// Drams to bind it.
    reagents: u32,
}

/// A type of spirits.
#[derive(Debug, Serialize)]
struct Kind {
    name: String,
    source: Option<String>,
    /// The categories of spells it helps with; none if it is a further type.
    helps: Vec<&'static str>,
    /// What the character has for this type only.
    remarks: Vec<String>,
    /// But for those that all types have.
    skills: String,
    powers: String,
    optional: String,
    notes: Vec<String>,
    forces: Vec<Values>,
}

#[derive(Debug, Serialize)]
struct Values {
    force: u8,
    /// In the order of `ATTRIBUTES`.
    attributes: Vec<u8>,
    initiative: String,
    physical: u8,
    unarmed: u8,
}

impl Spirits {
    /// `None` for who can't summon.
    pub(super) fn of(rules: &Rules, character: &Character) -> Option<Self> {
        let magic = character.attribute(rules, Attribute::Magic);
        let summoning = conjuring(rules, character, &SUMMONING).filter(|_| magic > 0)?;
        let highest = character.highest_force(rules);
        let forces = magic.saturating_sub(AROUND).max(1)..=(magic + AROUND).min(highest);
        let top = *forces.end();
        let alike = forces.clone().map(|force| Alike {
            force,
            astral_initiative: initiative_text(&Spirit::astral_initiative(force)),
            stun: Spirit::stun_monitor(force),
            armor: Spirit::armor(force),
            optional_powers: Spirit::optional_powers(force),
            physical_drain: force > magic,
            reagents: Spirit::binding_reagents(force),
        });
        let types = character.spirit_types(rules).into_iter();
        let types = types.filter_map(|(spirit, helps)| {
            let stats = spirit.stats.as_ref()?;
            let values = forces.clone().map(|force| Values {
                force,
                attributes: ATTRIBUTES.map(|a| stats.attribute(a, force)).into(),
                initiative: initiative_text(&stats.initiative(force)),
                physical: stats.physical_monitor(force),
                unarmed: stats.unarmed(force),
            });
            Some(Kind {
                name: display_name(rules, Category::Spirits, &spirit.id),
                source: page_reference(rules, Category::Spirits, &spirit.id, |book| &book.code),
                helps: helps.into_iter().map(category_title).collect(),
                remarks: about_type(rules, character, &spirit.id),
                skills: skill_names(rules, &stats.skills, &shared(rules, |s| &s.skills)),
                powers: power_names(rules, spirit, &stats.powers, &shared(rules, |s| &s.powers)),
                optional: power_names(rules, spirit, &stats.optional, &[]),
                notes: notes(rules, Category::Spirits, &spirit.id).to_vec(),
                forces: values.collect(),
            })
        });
        let all = rules.spirits.iter().filter_map(|s| s.stats.as_ref());
        Some(Self {
            magic,
            highest,
            summoning,
            binding: conjuring(rules, character, &BINDING),
            forces: alike.collect(),
            types: types.collect(),
            physical_boxes: all.map(|s| s.physical_monitor(top)).max().unwrap_or(0),
            stun_boxes: Spirit::stun_monitor(top),
        })
    }
}

/// `None` for who has not learned it.
fn conjuring(rules: &Rules, character: &Character, skill: &SkillId) -> Option<Conjuring> {
    let pool = character.dice_pool(rules, skill, None)?;
    is_trained(rules, character, skill, None).then(|| {
        let general = pool.bonuses.iter().filter(|b| !is_about_types(b)).cloned();
        Conjuring {
            name: display_name(rules, Category::Skills, skill),
            dice: pool.total(),
            remarks: left_out(rules, &general.collect::<Vec<_>>(), &[]),
        }
    })
}

/// Whether it always applies, but only to some types.
fn is_about_types(bonus: &Bonus) -> bool {
    bonus.when.is_none() && matches!(bonus.scope, Scope::Spirit(_) | Scope::OtherSpirits(_))
}

/// "Summoning: +2 dice"
fn about_type(rules: &Rules, character: &Character, spirit: &str) -> Vec<String> {
    let skills = [&SUMMONING, &BINDING].into_iter();
    let skills = skills.filter(|skill| is_trained(rules, character, skill, None));
    let mut all: Vec<_> = skills
        .filter_map(|skill| {
            let pool = character.dice_pool(rules, skill, None)?;
            let own = pool.bonuses.iter().filter(|bonus| {
                is_about_types(bonus)
                    && match bonus.scope {
                        Scope::Spirit(id) => id == spirit,
                        Scope::OtherSpirits(not) => not.iter().all(|id| id != spirit),
                        _ => false,
                    }
            });
            let own: Vec<_> = own.map(|bonus| by_text(bonus.kind, bonus.by)).collect();
            let name = display_name(rules, Category::Skills, skill);
            (!own.is_empty()).then(|| format!("{name}: {}", own.join(", ")))
        })
        .collect();
    let services = character.spirit_services(rules, spirit);
    if services != 0 {
        let by = format!("{services:+}");
        all.push(tr!("Services: {by}", by));
    }
    all
}

type Listing<T> = fn(&SpiritStats) -> &Vec<T>;

/// The skills or powers that all types have.
fn shared<T: PartialEq>(rules: &Rules, of: Listing<T>) -> Vec<&T> {
    let mut all = rules.spirits.iter().filter_map(|s| s.stats.as_ref());
    let first = all.next().into_iter().flat_map(of);
    first
        .filter(|id| all.clone().all(|stats| of(stats).contains(id)))
        .collect()
}

pub(super) fn shared_skills(rules: &Rules) -> String {
    skill_names(rules, shared(rules, |s| &s.skills), &[])
}

pub(super) fn shared_powers(rules: &Rules) -> String {
    let ids = shared(rules, |s| &s.powers).into_iter();
    sorted(ids.map(|id| display_name(rules, Category::CritterPowers, id)))
}

fn skill_names<'a>(
    rules: &Rules,
    ids: impl IntoIterator<Item = &'a SkillId>,
    without: &[&SkillId],
) -> String {
    let ids = ids.into_iter().filter(|id| !without.contains(id));
    sorted(ids.map(|id| display_name(rules, Category::Skills, id)))
}

/// With what they cover for this spirit: "Natural Weapon (DV Force P)".
fn power_names(rules: &Rules, spirit: &Spirit, ids: &[String], without: &[&String]) -> String {
    let ids = ids.iter().filter(|id| !without.contains(id));
    sorted(ids.map(|id| {
        let name = display_name(rules, Category::CritterPowers, id);
        match covers(rules, spirit, id) {
            Some(what) => format!("{name} ({what})"),
            None => name,
        }
    }))
}

fn covers(rules: &Rules, spirit: &Spirit, power: &str) -> Option<String> {
    let stats = spirit.stats.as_ref()?;
    let one_of = |options: Vec<&str>| tr!("one of: {options}", options = options.join(", "));
    let names = |senses: &[Sense]| senses.iter().copied().map(sense_name).collect::<Vec<_>>();
    match power {
        ENHANCED_SENSES => stats.senses.as_ref().map(|senses| match senses {
            Senses::All(senses) => names(senses).join(", "),
            Senses::One(senses) => one_of(names(senses)),
        }),
        SKILL_POWER => Some(one_of(
            stats.skill_of.iter().copied().map(skills_name).collect(),
        )),
        _ => {
            let short = power.trim_start_matches("critter-power/");
            let told = stats.details.iter().any(|detail| detail == short);
            told.then(|| choice_name(rules, Category::Spirits, &spirit.id, short))
        }
    }
}

fn sorted(names: impl Iterator<Item = String>) -> String {
    let mut names: Vec<_> = names.collect();
    names.sort_by_key(|name| sort_key(name));
    names.join(", ")
}

#[cfg(test)]
mod tests;
