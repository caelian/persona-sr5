use persona_sr5_core::character::{BonusTo, Character, QualityPick, Source, SourceBonus};
use persona_sr5_core::described::{attack_text, bonus_text};
use persona_sr5_core::names::display_name;
use persona_sr5_core::rules::{Attribute, Category, Drake, DrakeAttack, DrakePower, Rules};
use persona_sr5_core::tr;

/// "Natural Weapon (Claws): STR + 1P, AP -1", or "Vestigial Wings (Jumping)" and "+2 dice".
pub(crate) fn power_line(rules: &Rules, power: &DrakePower, name: String) -> (String, String) {
    if let Some(DrakeAttack::Natural { damage, ap, reach }) = power.attack {
        let attack = attack_text(&tr!("STR + {damage}", damage), ap.into(), reach.into());
        return (format!("{name}: {attack}"), String::new());
    }
    let source = Source::entry(Category::DrakePowers, &power.id);
    let bonus = power
        .effects
        .iter()
        .find_map(|e| SourceBonus::of(e, source));
    let Some(bonus) = bonus else {
        return (name, String::new());
    };
    let (label, by) = bonus_text(rules, &bonus);
    match bonus.to {
        // The power is named after it.
        BonusTo::Stat(_) => (name, by),
        _ => (format!("{name}: {label}"), by),
    }
}

/// The element of the dracoform's Elemental Attack.
pub(crate) fn drake_element(rules: &Rules, pick: &QualityPick, drake: &Drake) -> String {
    let element = pick.element.as_ref().unwrap_or(&drake.element);
    display_name(rules, Category::Elements, element)
}

/// What shifting takes and how long it lasts.
pub(crate) fn shift_text(rules: &Rules, form: &Character) -> (String, String) {
    let lasts = form
        .shift_turns(rules)
        .map_or(tr!("no limit").into(), |turns| {
            tr!("{turns} Combat Turns, then 2S unresisted per turn", turns)
        });
    (tr!("Shift (Complex Action)").into(), lasts)
}

/// The attacks and the movement of the dracoform `form`.
pub(crate) fn drake_moves(rules: &Rules, form: &Character, element: &str) -> Vec<(String, String)> {
    let name = |id: &str| display_name(rules, Category::DrakePowers, id);
    let mut moves = Vec::new();
    for attack in form.drake_attacks(rules) {
        let power = rules.drake_powers.iter().find(|p| p.id == attack.power);
        let elemental = power.is_some_and(|p| matches!(p.attack, Some(DrakeAttack::Elemental)));
        let mut value = attack_text(&attack.damage.to_string(), attack.ap, attack.reach.into());
        if elemental {
            value += &format!(", {element}");
        }
        moves.push((name(attack.power), value));
    }
    let agility = u16::from(form.attribute(rules, Attribute::Agility));
    for (power, _) in form.drake_powers(rules) {
        if let Some(m) = &power.movement {
            let [walk, run] = [m.walk, m.run].map(|by| agility * u16::from(by));
            let value = tr!(
                "{walk} / {run} m, +{sprint} m per Sprint hit",
                walk,
                run,
                sprint = m.sprint
            );
            moves.push((name(&power.id), value));
        }
    }
    moves
}
