//! English display names of the rules data and of what a character picked from it.

use crate::character::{ComplexFormPick, Formula, GearPick, PowerPick, RitualPick, ritual_spirit};
use crate::rules::{MatrixAttribute, Rules};

/// The English name from the language files, or the id when there is none.
pub fn display_name(rules: &Rules, category: &str, id: &str) -> String {
    rules
        .text("en", category, id)
        .map_or(id.to_string(), |t| t.name.clone())
}

/// The English name of one of an entry's choices, or its id when there is none.
pub fn choice_name(rules: &Rules, category: &str, id: &str, choice: &str) -> String {
    let name = rules
        .text("en", category, id)
        .and_then(|t| t.choices.get(choice));
    name.map_or(choice, |n| n).to_owned()
}

pub fn counted(count: u16, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

/// A skill's name, with the exotic skill's detail.
pub fn skill_label(rules: &Rules, id: &str, detail: &Option<String>) -> String {
    let name = display_name(rules, "skills", id);
    match detail {
        Some(d) => format!("{name} ({d})"),
        None => name,
    }
}

/// The item's name with the skill it is for.
pub fn gear_label(rules: &Rules, pick: &GearPick) -> String {
    let mut label = display_name(rules, "gear", &pick.id);
    if let Some(skill) = &pick.skill {
        // A specific skill's detail has its own button.
        label += &format!(" ({})", display_name(rules, "skills", skill));
    }
    label
}

/// The power's name with its choice.
pub fn power_label(rules: &Rules, pick: &PowerPick) -> String {
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let choice = pick
        .attribute
        .map(|a| format!("{a:?}"))
        .or(pick
            .skill
            .as_deref()
            .map(|s| skill_label(rules, s, &pick.detail)))
        .or(pick.limit.map(|l| format!("{l:?}")))
        .or(pick.element.as_deref().map(|e| name("elements", e)))
        .or(pick.detail.clone());
    // Book names like "Improved Ability (Skill)" name the choice; the pick fills it in.
    let power = name("adept-powers", &pick.id);
    match choice {
        Some(c) => {
            let base = power.strip_suffix(')').and_then(|p| p.rsplit_once(" ("));
            format!("{} ({c})", base.map_or(power.as_str(), |(b, _)| b))
        }
        None => power,
    }
}

/// "Name (version)" for a learned spell, ritual or complex form.
fn versioned(name: String, version: Option<String>) -> String {
    match version {
        Some(v) => format!("{name} ({v})"),
        None => name,
    }
}

pub fn formula_label(rules: &Rules, f: &Formula) -> String {
    let version = f.attribute.map(|a| format!("{a:?}")).or(f.detail.clone());
    versioned(display_name(rules, "spells", &f.id), version)
}

pub fn ritual_label(rules: &Rules, pick: &RitualPick) -> String {
    let detail = match ritual_spirit(rules, pick) {
        Some(spirit) => Some(display_name(rules, "spirits", spirit)),
        None => pick.detail.clone(),
    };
    versioned(display_name(rules, "rituals", &pick.id), detail)
}

pub fn form_label(rules: &Rules, pick: &ComplexFormPick) -> String {
    let name = display_name(rules, "complex-forms", &pick.id);
    let version = pick.matrix_attribute.map(matrix_attribute_name);
    versioned(name, version.map(str::to_owned))
}

pub fn matrix_attribute_name(a: MatrixAttribute) -> &'static str {
    match a {
        MatrixAttribute::Attack => "Attack",
        MatrixAttribute::Sleaze => "Sleaze",
        MatrixAttribute::DataProcessing => "Data Processing",
        MatrixAttribute::Firewall => "Firewall",
    }
}
