use super::weapons::{speed_text, vectors_text};
use persona_sr5_core::character::{Character, DrugPhase, GearPick, Habit};
use persona_sr5_core::described::bonus_texts;
use persona_sr5_core::names::{capitalized, counted, feature_names, gear_label};
use persona_sr5_core::rules::{Attribute, Dependency, Drug, Duration, Rules};
use persona_sr5_core::tr;

/// The states to choose from, `None` = not taken.
pub(crate) fn phases(drug: &Drug) -> Vec<(String, Option<DrugPhase>)> {
    let afterwards = drug.has_aftermath().then_some(Some(DrugPhase::Afterwards));
    let phases = [None, Some(DrugPhase::InEffect)].into_iter();
    let phases = phases.chain(afterwards);
    phases.map(|p| (phase_title(p), p)).collect()
}

pub(crate) fn phase_title(phase: Option<DrugPhase>) -> String {
    capitalized(match phase {
        None => tr!("Not taken"),
        Some(DrugPhase::InEffect) => tr!("In effect"),
        Some(DrugPhase::Afterwards) => tr!("Afterwards"),
    })
}

/// What a drug does, each part as single texts.
pub(crate) struct DrugTexts {
    /// "Inhalation", "Immediate", "Lasts 10 × 1D6 minutes"
    pub(crate) taken: [String; 3],
    pub(crate) in_effect: Vec<String>,
    pub(crate) afterwards: Vec<String>,
    /// How it gets along with what else is in use.
    pub(crate) beside: Vec<String>,
}

/// `None` for what is no drug, such as a BTL.
pub(crate) fn drug_texts(
    rules: &Rules,
    character: &Character,
    pick: &GearPick,
) -> Option<DrugTexts> {
    let gear = pick.gear(rules)?;
    let drug = gear.drug.as_ref()?;
    let body = character.attribute(rules, Attribute::Body);
    let phase = |phase| bonus_texts(rules, &pick.drug_bonuses(rules, phase));
    let crash =
        (drug.crash > 0).then(|| tr!("{damage} Stun damage, unresisted", damage = drug.crash));
    let outdone = character.drug_outdone_by(rules, pick).map(|implant| {
        let implant = gear_label(rules, implant);
        tr!(
            "Doesn't raise Reaction or Initiative beside {implant}, which is in use",
            implant
        )
    });
    // What has worn off already did its harm.
    let overdose = character.overdose(rules, pick);
    let overdose = overdose.filter(|_| pick.taken != Some(DrugPhase::Afterwards));
    let overdose = overdose.map(|(others, damage)| {
        let others: Vec<_> = others.iter().map(|p| gear_label(rules, p)).collect();
        let others = others.join(", ");
        tr!(
            "Overdose if taken while on {others}: DV {damage}S, resisted with Body + Willpower",
            others,
            damage
        )
    });
    let second = character.second_dose(rules, pick);
    let second = second.map(|damage| {
        tr!(
            "Overdose with another dose: DV {damage}S, resisted with Body + Willpower",
            damage
        )
    });
    Some(DrugTexts {
        taken: [
            vectors_text(gear),
            speed_text(drug.speed),
            duration_text(drug.duration, body),
        ],
        in_effect: phase(DrugPhase::InEffect),
        afterwards: crash
            .into_iter()
            .chain(phase(DrugPhase::Afterwards))
            .collect(),
        beside: outdone.into_iter().chain(overdose).chain(second).collect(),
    })
}

/// "Inhalation · Immediate · Lasts 10 × 1D6 minutes · Addiction 8, threshold 3, …", what it does
/// in effect and afterwards, then how it gets along with what else is in use; only the addiction
/// of a BTL.
pub(crate) fn drug_lines(rules: &Rules, character: &Character, pick: &GearPick) -> Vec<String> {
    let addiction = habit_text(&character.habit(rules, &pick.id));
    let Some(drug) = drug_texts(rules, character, pick) else {
        return addiction.into_iter().collect();
    };
    let about: Vec<_> = drug.taken.into_iter().chain(addiction).collect();
    let phases = [
        (DrugPhase::InEffect, drug.in_effect),
        (DrugPhase::Afterwards, drug.afterwards),
    ];
    let phases = phases.into_iter().filter(|(_, texts)| !texts.is_empty());
    let phases = phases.map(|(phase, texts)| {
        let title = phase_title(Some(phase));
        format!("{title}: {}", texts.join(" · "))
    });
    std::iter::once(about.join(" · "))
        .chain(phases)
        .chain(drug.beside)
        .collect()
}

/// "In effect", also of a drug in the item.
pub(crate) fn taken_title(rules: &Rules, pick: &GearPick) -> Option<String> {
    let dose = || pick.dose(rules).and_then(|dose| dose.taken);
    let phase = pick.taken.or_else(dose)?;
    Some(phase_title(Some(phase)))
}

/// The same with its features, for the drug in the item if it is none itself.
pub(crate) fn drug_notes(rules: &Rules, character: &Character, pick: &GearPick) -> Vec<String> {
    let addictive = |p: &&GearPick| p.gear(rules).is_some_and(|g| g.addiction.is_some());
    let Some(drug) = std::iter::once(pick)
        .chain(pick.dose(rules))
        .find(addictive)
    else {
        return Vec::new();
    };
    let mut lines = drug_lines(rules, character, drug);
    if drug.id != pick.id
        && let Some(first) = lines.first_mut()
    {
        *first = format!("{}: {first}", gear_label(rules, drug));
    }
    let features = drug.gear(rules).map_or(&[][..], |g| &g.features);
    lines.extend(feature_names(rules, features));
    lines
}

fn duration_text(duration: Duration, body: u8) -> String {
    match duration {
        Duration::Hours(most) => {
            let hours = Duration::hours_left(most, body);
            tr!(
                "Lasts {time}",
                time = counted(hours.into(), tr!("hour"), tr!("hours"))
            )
        }
        Duration::TensOfMinutes => tr!("Lasts 10 × 1D6 minutes").to_owned(),
        Duration::Days(days) => tr!(
            "Lasts {time}",
            time = counted(days.into(), tr!("day"), tr!("days"))
        ),
    }
}

/// "Addiction 8, threshold 3, psychological, test after 3 weeks of use in a row", as far as the
/// books say it.
pub(crate) fn habit_text(habit: &Habit) -> Option<String> {
    habit_with(habit, |n| tr!("Addiction {n}", n))
}

/// The same with the Rating named by `rating`.
pub(crate) fn habit_with(habit: &Habit, rating: impl Fn(u32) -> String) -> Option<String> {
    let weeks = habit.weeks().and_then(|n| u16::try_from(n).ok());
    let threshold = habit.threshold?;
    let texts = [
        habit.rating.map(rating),
        Some(tr!("threshold {threshold}", threshold)),
        habit.kind.map(|kind| dependency_name(kind).to_owned()),
        weeks.map(|n| {
            tr!(
                "test after {time} of use in a row",
                time = counted(n, tr!("week"), tr!("weeks"))
            )
        }),
    ];
    Some(texts.into_iter().flatten().collect::<Vec<_>>().join(", "))
}

pub(crate) fn dependency_name(kind: Dependency) -> &'static str {
    match kind {
        Dependency::Psychological => tr!("psychological"),
        Dependency::Physiological => tr!("physiological"),
        Dependency::Both => tr!("psychological and physiological"),
    }
}

#[cfg(test)]
mod tests;
