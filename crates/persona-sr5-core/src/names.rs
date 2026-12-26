//! English display names of the rules data and of what a character picked from it.

use crate::character::{
    Bonus, Character, ComplexFormPick, CreationMethod, EntertainmentPick, Formula, GearPick,
    LifestylePick, PowerPick, RitualPick, Scope, Side, Source, Specialized, ritual_spirit,
};
use crate::rules::{AdeptPower, MatrixAttribute, RAW, Rules, Test};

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

/// The entry's rules that no value shows, in English.
pub fn notes<'a>(rules: &'a Rules, category: &str, id: &str) -> &'a [String] {
    rules
        .text("en", category, id)
        .map_or(&[], |t| t.notes.as_slice())
}

/// What a habit is of: the name of the item or addiction, or the text itself.
pub fn habit_name(rules: &Rules, of: &str) -> String {
    let mut categories = ["gear", "addictions"].into_iter();
    let category = categories.find(|category| rules.text("en", category, of).is_some());
    category.map_or(of.to_owned(), |category| display_name(rules, category, of))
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

/// The name of one of the skill's usual specializations; any other names itself.
pub fn specialization_name(rules: &Rules, skill: &str, specialization: &str) -> String {
    let text = rules.text("en", "skills", skill);
    let name = text.and_then(|t| t.specializations.get(specialization));
    name.map_or(specialization, |n| n).to_owned()
}

/// What a listed specialization such as "[Team]" asks for; any other is one itself.
pub fn asked_detail(specialization: &str) -> Option<&str> {
    specialization.strip_prefix('[')?.strip_suffix(']')
}

/// The names of these gear features.
pub fn feature_names<'a>(rules: &'a Rules, ids: &'a [String]) -> impl Iterator<Item = String> + 'a {
    ids.iter()
        .map(|id| display_name(rules, "gear-features", id))
}

/// The item's name with what it is for, or the side it is on.
pub fn gear_label(rules: &Rules, pick: &GearPick) -> String {
    let mut label = display_name(rules, "gear", &pick.id);
    if let Some(skill) = &pick.skill {
        // A specific skill's detail has its own button.
        label += &format!(" ({})", display_name(rules, "skills", skill));
    }
    if let Some(class) = pick.class {
        label += &format!(" ({})", class.title());
    }
    if let Some(spells) = pick.spells {
        label += &format!(" ({spells:?} spells)");
    }
    if let Some(spirit) = &pick.spirit {
        label += &format!(" ({})", display_name(rules, "spirits", spirit));
    }
    if let Some(model) = &pick.model {
        label += &format!(" [{}]", display_name(rules, "gear", model));
    }
    if let Some(power) = &pick.power {
        label += &format!(": {}", power_label(rules, power));
    }
    if let Some(side) = pick.side {
        label += &format!(" ({})", side.name());
    }
    label
}

/// "Gas grenade (Pepper punch)": the ammunition with the substance in it.
pub fn ammo_label(rules: &Rules, ammo: &GearPick) -> String {
    let dose = ammo.dose(rules);
    let dose = dose.map(|p| display_name(rules, "gear", &p.id));
    with_choice(
        display_name(rules, "gear", &ammo.id),
        &dose.unwrap_or_default(),
    )
}

/// The lifestyle with the name of the home.
pub fn lifestyle_label(rules: &Rules, pick: &LifestylePick) -> String {
    with_choice(display_name(rules, "lifestyles", &pick.id), &pick.name)
}

/// The entertainment with which one it is.
pub fn entertainment_label(rules: &Rules, pick: &EntertainmentPick) -> String {
    with_choice(
        display_name(rules, "entertainments", &pick.id),
        &pick.detail,
    )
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
        .or(pick
            .detail
            .as_deref()
            .map(|d| choice_name(rules, "adept-powers", &pick.id, d)));
    with_choice(name("adept-powers", &pick.id), &choice.unwrap_or_default())
}

/// The id of a detail the power offers under the name `typed`; any other is one itself.
pub fn power_detail(rules: &Rules, power: &AdeptPower, typed: &str) -> String {
    let mut details = power.details.iter();
    let named = details.find(|d| {
        choice_name(rules, "adept-powers", &power.id, d).to_lowercase() == typed.to_lowercase()
    });
    named.map_or(typed, |d| d).to_owned()
}

/// "Improved Ability (Pistols)", or the name alone without a choice. Book names like
/// "Improved Ability (Skill)" name the choice, which takes its place.
pub fn with_choice(name: String, choice: &str) -> String {
    if choice.is_empty() {
        return name;
    }
    let base = name.strip_suffix(')').and_then(|n| n.rsplit_once(" ("));
    format!("{} ({choice})", base.map_or(name.as_str(), |(b, _)| b))
}

/// A name such as "Detect [Life Form], Extended", split around what its brackets ask for.
pub fn split_brackets(name: &str) -> Option<[&str; 3]> {
    let (before, rest) = name.split_once('[')?;
    let (asked, after) = rest.split_once(']')?;
    Some([before, asked, after])
}

/// A learned spell, ritual or complex form: the version goes where the name asks for it,
/// else after it, as in "Name (version)".
fn versioned(name: String, version: Option<String>) -> String {
    match (version, split_brackets(&name)) {
        (Some(v), Some([before, _, after])) => format!("{before}{v}{after}"),
        (Some(v), None) => format!("{name} ({v})"),
        (None, _) => name,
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

pub fn method_name(method: CreationMethod) -> &'static str {
    match method {
        CreationMethod::Priority => "Priority",
        CreationMethod::SumToTen => "Sum to Ten",
        CreationMethod::PointBuy => "Point-buy",
    }
}

/// The name of an option's choice; none is the rules as written.
pub fn chosen_name(rules: &Rules, option: &str, choice: Option<&str>) -> String {
    match choice {
        None | Some(RAW) => "As written".to_string(),
        Some(choice) => choice_name(rules, "options", option, choice),
    }
}

/// What playing by `new` instead of `old` changes, by name.
pub fn rule_changes(rules: &Rules, old: &Character, new: &Character) -> Vec<String> {
    let books = rules.books.iter().filter_map(|book| {
        let on = new.rules.allows(&book.id);
        let state = if on { "allowed" } else { "not allowed" };
        (on != old.rules.allows(&book.id)).then(|| format!("{}: {state}", book.name))
    });
    let [old, new] = [old, new].map(|c| c.rule_choices(rules).unwrap_or_default());
    let options = rules.options.iter().filter_map(|option| {
        let [was, now] = [&old, &new]
            .map(|c| chosen_name(rules, &option.id, c.get(&option.id).map(String::as_str)));
        (was != now).then(|| {
            let name = display_name(rules, "options", &option.id);
            format!("{name}: {now}")
        })
    });
    books.chain(options).collect()
}

/// When the bonus counts; `None` = always. A condition names its tests itself.
pub fn bonus_condition(rules: &Rules, bonus: &Bonus) -> Option<String> {
    let spirits = |id: &str| display_name(rules, "spirits", id);
    let scope = match bonus.scope {
        Scope::All => None,
        Scope::Action(id) => Some(display_name(rules, "matrix-actions", id)),
        Scope::Spirit(id) => Some(spirits(id)),
        Scope::OtherSpirits(not) => {
            let not: Vec<_> = not.iter().map(|id| spirits(id)).collect();
            Some(format!("All but {}", not.join(", ")))
        }
        Scope::Spell(category) => Some(format!("{category:?} spells")),
        Scope::Specialization {
            covers: Specialized::Always,
            ..
        } => None,
        Scope::Specialization { name, covers } => {
            let skill = match bonus.source {
                Source::Granted { id, .. } => id,
                _ => "",
            };
            let name = specialization_name(rules, skill, name);
            Some(match covers {
                Specialized::LearnedInstead => format!("{name}, learned instead (Edge)"),
                _ => name,
            })
        }
    };
    let when = bonus.when.map(|c| display_name(rules, "conditions", c));
    when.or(scope)
}

/// What the bonus comes from; the specialization itself where it always counts.
pub fn bonus_source(rules: &Rules, bonus: &Bonus) -> String {
    match (bonus.scope, bonus.source) {
        (
            Scope::Specialization {
                name,
                covers: Specialized::Always,
            },
            Source::Granted { id, .. },
        ) => specialization_name(rules, id, name),
        _ => source_label(rules, bonus.source),
    }
}

/// "Vision enhancement 2 (Glasses)".
pub fn source_label(rules: &Rules, source: Source) -> String {
    let rated = |name: String, rating: Option<u8>| match rating {
        Some(n) => format!("{name} {n}"),
        None => name,
    };
    match source {
        Source::Granted { category, id, .. } => display_name(rules, category, id),
        Source::Quality(pick) => {
            let label = rated(display_name(rules, "qualities", &pick.id), pick.rating);
            let label = with_choice(label, pick.hand.map_or("", Side::name));
            // One can have several addictions.
            match pick
                .detail
                .as_deref()
                .filter(|_| pick.depends(rules).is_some())
            {
                Some(of) => with_choice(label, &habit_name(rules, of)),
                None => label,
            }
        }
        Source::Mentor(pick) => {
            let mentor = pick.mentor.as_deref().unwrap_or_default();
            display_name(rules, "mentor-spirits", mentor)
        }
        Source::Power(power) => {
            let label = rated(power_label(rules, power.pick), power.level);
            match power.focus {
                Some(focus) => format!("{label} ({})", display_name(rules, "gear", &focus.id)),
                None => label,
            }
        }
        Source::Gear { pick, host, .. } => {
            let label = rated(gear_label(rules, pick), pick.rating);
            match host {
                Some(host) => format!("{label} ({})", gear_label(rules, host)),
                None => label,
            }
        }
    }
}

pub fn test_name(test: Test) -> &'static str {
    match test {
        Test::Composure => "Composure",
        Test::JudgeIntentions => "Judge Intentions",
        Test::Memory => "Memory",
        Test::DamageResistance => "Damage Resistance",
        Test::ToxinResistance => "Toxin Resistance",
        Test::Surprise => "Surprise",
        Test::Defense => "Defense",
        Test::UnsteadyHands => "Unsteady Hands",
        Test::SensitiveSystem => "Sensitive System",
        Test::Attunement => "Attunement",
        Test::Drain => "Drain",
        Test::AdeptDrain => "Adept Drain",
        Test::Fading => "Fading",
        Test::Mentor => "Mentor",
        Test::PsychologicalAddiction => "Addiction (psychological)",
        Test::PhysiologicalAddiction => "Addiction (physiological)",
        Test::MatrixDamage => "Resisting Matrix damage",
        Test::BiofeedbackDamage => "Resisting biofeedback damage",
        Test::TraceDefense => "Defense against Trace Icon",
    }
}

pub fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_goes_where_the_name_asks_for_it() {
        let shown = |name: &str, v: Option<&str>| versioned(name.into(), v.map(str::to_owned));
        let extended = "Detect [Life Form], Extended";
        assert_eq!(shown(extended, Some("Orks")), "Detect Orks, Extended");
        assert_eq!(shown("[Sense] Link", Some("Taste")), "Taste Link");
        assert_eq!(shown("Watcher", Some("Guard")), "Watcher (Guard)");
        assert_eq!(shown(extended, None), extended);
    }
}
