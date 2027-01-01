use persona_sr5_core::character::{Character, MagicalGroup, Source};
use persona_sr5_core::described::effect_lines;
use persona_sr5_core::language::{grouped, nuyen};
use persona_sr5_core::names::{
    attribute_losses, attribute_name, capitalized, display_name, notes, penalty_name, picked_name,
    stricture_name,
};
use persona_sr5_core::rules::{
    ANY_SPIRIT, Category, Effect, FormTarget, PowerChoice, Rules, Spell, SpellCategory,
    SpellDamage, SpellDuration, SpellRange, SpellRule, SpellType, Tradition,
};
use persona_sr5_core::tr;

/// The spirits that metamagics and masteries let the character summon besides.
pub(crate) fn further_spirits(
    rules: &Rules,
    character: &Character,
) -> Option<(&'static str, String)> {
    let spirits = character.further_spirits(rules).into_iter();
    let names: Vec<_> = spirits
        .map(|id| display_name(rules, Category::Spirits, id))
        .collect();
    (!names.is_empty()).then(|| (tr!("Further spirits"), names.join(", ")))
}

/// The Drain attributes and the spirits of a tradition.
pub(crate) fn tradition_lines(rules: &Rules, tradition: &Tradition) -> Vec<(&'static str, String)> {
    let [a, b] = tradition.drain;
    let mut lines = vec![(tr!("Drain"), [a, b].map(attribute_name).join(" + "))];
    if let Some(spirits) = &tradition.spirits {
        let names = |ids: &[String]| {
            let names: Vec<_> = ids
                .iter()
                .map(|id| match id == ANY_SPIRIT {
                    true => tr!("Any").into(),
                    false => display_name(rules, Category::Spirits, id),
                })
                .collect();
            names.join(", ")
        };
        lines.extend([
            (tr!("Combat"), names(&spirits.combat)),
            (tr!("Detection"), names(&spirits.detection)),
            (tr!("Health"), names(&spirits.health)),
            (tr!("Illusion"), names(&spirits.illusion)),
            (tr!("Manipulation"), names(&spirits.manipulation)),
        ]);
    }
    lines
}

/// What a play sheet says of a magical group: its dues, strictures and penalties.
pub(crate) fn group_lines(
    rules: &Rules,
    character: &Character,
    group: &MagicalGroup,
) -> Vec<String> {
    let broken = character.broken_strictures(group);
    let strictures = group.strictures.keys().map(|s| match broken.contains(s) {
        true => tr!("{stricture} (broken)", stricture = stricture_name(*s)),
        false => stricture_name(*s).to_owned(),
    });
    let strictures = strictures.collect::<Vec<_>>().join(", ");
    let drain = i32::try_from(broken.len()).unwrap_or(i32::MAX);
    let drain = (drain > 0).then(|| tr!("+{drain} Drain for broken strictures", drain));
    let penalties = group.penalties.iter().map(|p| penalty_name(*p));
    let penalties = penalties.collect::<Vec<_>>().join(", ");
    let penalties = (!penalties.is_empty()).then(|| {
        tr!(
            "Penalties for each broken stricture: {penalties}",
            penalties
        )
    });
    let losses = attribute_losses(&character.group_losses(group));
    let losses =
        (!losses.is_empty()).then(|| tr!("Until atoned for: {losses} (counted in)", losses));
    let lines = [dues_text(rules, group), strictures]
        .into_iter()
        .chain(penalties)
        .chain(drain)
        .chain(losses);
    lines.filter(|line| !line.is_empty()).collect()
}

/// "100¥ a year" or "150 Euro a month"; nothing without dues.
pub(crate) fn dues_text(rules: &Rules, group: &MagicalGroup) -> String {
    let dues = dues_amount(rules, group, group.dues);
    match (group.dues, group.dues_per_year) {
        (0, _) => String::new(),
        (_, true) => tr!("{dues} a year", dues),
        (_, false) => tr!("{dues} a month", dues),
    }
}

/// So much in the currency of the group's dues.
pub(crate) fn dues_amount(rules: &Rules, group: &MagicalGroup, amount: u32) -> String {
    match &group.currency {
        Some(currency) => {
            let currency = picked_name(rules, Category::Currencies, currency);
            format!("{} {currency}", grouped(amount))
        }
        None => nuyen(amount),
    }
}

/// What something an initiate learns adds at the grade, and its rules that no value shows.
pub(crate) fn what_it_does(
    rules: &Rules,
    (category, id): (Category, &str),
    effects: &[Effect],
    grade: u8,
    unmodelled: bool,
) -> Vec<(&'static str, String)> {
    let bonuses = effects_told(rules, (category, id), effects, grade);
    let notes = notes(rules, category, id);
    let unnoted = unmodelled && notes.is_empty();
    let unnoted = unnoted.then(|| tr!("Does more, not calculated by the app").to_owned());
    let also = notes.iter().cloned().chain(unnoted);
    bonuses.chain(also.map(|n| (tr!("Also"), n))).collect()
}

/// The effects, a line each.
pub(crate) fn effects_told(
    rules: &Rules,
    (category, id): (Category, &str),
    effects: &[Effect],
    level: u8,
) -> impl Iterator<Item = (&'static str, String)> {
    let source = Source::learned(category, id, level);
    let bonuses = effect_lines(rules, effects, source, &[]).into_iter();
    bonuses.map(|(to, by)| (tr!("Bonus"), format!("{to}: {by}")))
}

/// What the choice of a power is called.
pub(crate) fn choice_title(choice: PowerChoice) -> &'static str {
    match choice {
        PowerChoice::Attribute => tr!("Attribute"),
        PowerChoice::Skill => tr!("Skill"),
        PowerChoice::Limit => tr!("Limit"),
        PowerChoice::Element => tr!("Element"),
        PowerChoice::Detail => tr!("Name"),
    }
}

pub(crate) fn category_title(category: SpellCategory) -> &'static str {
    match category {
        SpellCategory::Combat => tr!("Combat"),
        SpellCategory::Detection => tr!("Detection"),
        SpellCategory::Health => tr!("Health"),
        SpellCategory::Illusion => tr!("Illusion"),
        SpellCategory::Manipulation => tr!("Manipulation"),
    }
}

pub(crate) fn duration_text(duration: SpellDuration) -> String {
    capitalized(match duration {
        SpellDuration::Instant => tr!("Instant"),
        SpellDuration::Sustained => tr!("Sustained"),
        SpellDuration::Permanent => tr!("Permanent"),
        SpellDuration::Special => tr!("Special"),
    })
}

pub(crate) fn spell_type(kind: SpellType) -> &'static str {
    match kind {
        SpellType::Physical => tr!("Physical spell"),
        SpellType::Mana => tr!("Mana spell"),
    }
}

/// What a spell is and does, by title; `drain` is added to the Force.
pub(crate) fn spell_values(
    rules: &Rules,
    spell: &Spell,
    drain: i8,
) -> impl Iterator<Item = (&'static str, String)> {
    let damage = spell_damage(spell).map(|d| (tr!("Damage"), d));
    let ap = spell_ap(spell).map(|ap| (tr!("AP"), ap));
    let keywords = keyword_text(rules, &spell.keywords, |rule| rule.applies_to(spell));
    [
        (tr!("Type"), spell_type(spell.kind).into()),
        (tr!("Range"), range_text(spell.range).into()),
    ]
    .into_iter()
    .chain(damage)
    .chain(ap)
    .chain([
        (tr!("Duration"), duration_text(spell.duration)),
        (tr!("Drain"), level_text(tr!("Force"), drain)),
    ])
    .chain(keywords.map(|k| (tr!("Keywords"), k)))
}

/// What the applying rules say, each after its keyword.
pub(crate) fn spell_rule_lines(
    rules: &Rules,
    applies: impl Fn(&SpellRule) -> bool,
) -> impl Iterator<Item = (&'static str, String)> {
    let applying = rules.spell_rules.iter().filter(move |rule| applies(rule));
    applying.map(|rule| {
        let name = display_name(rules, Category::SpellRules, &rule.id);
        let text = notes(rules, Category::SpellRules, &rule.id).join(" ");
        (tr!("Rule"), format!("{name}: {text}"))
    })
}

/// "Force + net hits P" of an indirect spell, "Net hits S" of a direct one.
pub(crate) fn spell_damage(spell: &Spell) -> Option<String> {
    let value = if spell.is_indirect() {
        let force = level_text(tr!("Force"), spell.dv_modifier);
        tr!("{force} + net hits", force)
    } else {
        tr!("Net hits").into()
    };
    Some(match spell.damage? {
        SpellDamage::Physical => tr!("{value} P", value),
        SpellDamage::Stun => tr!("{value} S", value),
        SpellDamage::Special => tr!("Special").into(),
    })
}

/// "-Force"; no armor helps against a direct spell.
pub(crate) fn spell_ap(spell: &Spell) -> Option<String> {
    (spell.damage.is_some() && spell.is_indirect()).then(|| {
        if spell.ignores_armor {
            tr!("No armor").into()
        } else {
            level_text(&format!("-{}", tr!("Force")), spell.ap_modifier)
        }
    })
}

pub(crate) fn range_text(range: SpellRange) -> &'static str {
    match range {
        SpellRange::Touch => tr!("Touch"),
        SpellRange::LineOfSight => tr!("LOS"),
        SpellRange::LineOfSightArea => tr!("LOS (A)"),
        SpellRange::Caster => tr!("Self"),
        SpellRange::CasterArea => tr!("Self (A)"),
        SpellRange::Special => tr!("Special"),
    }
}

/// Drain or Fading, such as "Force - 3".
pub(crate) fn level_text(of: &str, added: i8) -> String {
    match added {
        0 => of.into(),
        1.. => format!("{of} + {added}"),
        _ => format!("{of} - {}", added.unsigned_abs()),
    }
}

pub(crate) fn target_text(target: FormTarget) -> &'static str {
    match target {
        FormTarget::Persona => tr!("Persona"),
        FormTarget::Device => tr!("Device"),
        FormTarget::File => tr!("File"),
        FormTarget::Sprite => tr!("Sprite"),
        FormTarget::Technomancer => tr!("Self"),
    }
}

/// Without the code in "Touch (T)".
pub(crate) fn rule_name(rules: &Rules, rule: &SpellRule) -> String {
    let name = display_name(rules, Category::SpellRules, &rule.id);
    name.split(" (").next().unwrap_or(&name).to_owned()
}

/// The keywords by the names of the rules that explain them and apply, as one may be called
/// something else in another category; `None` without keywords.
pub(crate) fn keyword_text(
    rules: &Rules,
    keywords: &[String],
    applies: impl Fn(&SpellRule) -> bool,
) -> Option<String> {
    let names = keywords.iter().map(|keyword| {
        let mut applying = rules.spell_rules.iter().filter(|rule| applies(rule));
        let rule = applying.find(|rule| rule.explains(keyword));
        rule.map_or_else(|| capitalized(keyword), |rule| rule_name(rules, rule))
    });
    let names: Vec<_> = names.collect();
    (!names.is_empty()).then(|| names.join(", "))
}

#[cfg(test)]
mod tests;
