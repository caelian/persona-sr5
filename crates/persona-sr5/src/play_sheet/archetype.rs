//! What kind of runner a character is, as the play sheet names, colors and orders itself by it.

use super::sheet::known_gear;
use super::*;
use persona_sr5_core::character::{ADEPT, MYSTIC_ADEPT};
use persona_sr5_core::rules::SkillCategory;

const STEALTH: [&str; 6] = [
    "skill/disguise",
    "skill/escape-artist",
    "skill/locksmith",
    "skill/palming",
    "skill/sneaking",
    "skill/tracking",
];
const TALK: [&str; 6] = [
    "skill/con",
    "skill/etiquette",
    "skill/impersonation",
    "skill/leadership",
    "skill/negotiation",
    "skill/performance",
];
const MATRIX: [&str; 6] = [
    "skill/computer",
    "skill/cybercombat",
    "skill/electronic-warfare",
    "skill/hacking",
    "skill/hardware",
    "skill/software",
];
/// Nobody buys a cyberdeck or a rigger console for another trade: worth two high skills.
const TOOL: usize = 12;

/// All of them, as the layouts know them and as they are shown.
pub(super) fn names() -> [(&'static str, &'static str); 10] {
    [
        ("samurai", tr!("Street Samurai")),
        ("infiltrator", tr!("Infiltrator")),
        ("face", tr!("Face")),
        ("decker", tr!("Decker")),
        ("rigger", tr!("Rigger")),
        ("mage", tr!("Mage")),
        ("shaman", tr!("Shaman")),
        ("adept", tr!("Adept")),
        ("mystic-adept", tr!("Mystic Adept")),
        ("technomancer", tr!("Technomancer")),
    ]
}

/// A guess: being awakened or emerged decides, and else what most ratings are in.
pub(super) fn archetype(rules: &Rules, character: &Character) -> &'static str {
    let magic = character.magic.as_ref();
    if magic.is_some_and(|m| m.kind == MYSTIC_ADEPT) {
        return "mystic-adept";
    }
    if magic.is_some_and(|m| m.kind == ADEPT || !m.powers.is_empty()) {
        return "adept";
    }
    if character.living_persona(rules).is_some() {
        return "technomancer";
    }
    if character.follows_tradition(rules) {
        // The hermetic way resists Drain with Logic.
        let tradition = character.tradition(rules);
        let logic = tradition.is_none_or(|t| t.drain.contains(&Attribute::Logic));
        return if logic { "mage" } else { "shaman" };
    }
    let ratings = |counts: &dyn Fn(&Skill) -> bool| -> usize {
        let skills = rules.skills.iter().filter(|s| counts(s));
        let details = skills.flat_map(|s| {
            let details = character.skill_details(rules, s).into_iter();
            details.map(move |detail| (s, detail))
        });
        let ratings = details.map(|(s, d)| character.skill_rating(rules, &s.id, d.as_ref()));
        ratings.map(usize::from).sum()
    };
    let named = |ids: &[&str]| ratings(&|s| ids.contains(&&*s.id));
    let gear = || known_gear(rules, character);
    let tool = |category| {
        let has = gear().any(|(_, g)| g.category == category);
        if has { TOOL } else { 0 }
    };
    let implants = gear().filter(|(_, g)| g.is_implant()).count().min(4);
    let vehicles = character.vehicles(rules).count().min(4);
    let scores = [
        (
            "samurai",
            implants + ratings(&|s| s.category == SkillCategory::Combat),
        ),
        ("infiltrator", named(&STEALTH)),
        ("face", named(&TALK)),
        ("decker", tool(GearCategory::Cyberdecks) + named(&MATRIX)),
        (
            "rigger",
            tool(GearCategory::RiggerConsoles)
                + 4 * vehicles
                + ratings(&|s| s.category == SkillCategory::Vehicle),
        ),
    ];
    // The first of the best.
    let best = scores.into_iter().rev().max_by_key(|(_, score)| *score);
    best.map_or("samurai", |(name, _)| name)
}

#[cfg(test)]
mod tests;
