//! What weapons, their accessories and ammunition do, in the words of the book tables.

use super::*;
use persona_sr5_core::rules::{Accuracy, Blast, Damage, DamageBase, Load, SpecialDamage, Weapon};

/// The lines "Pistols · Accuracy 5 (7)" and "DV 8P · AP -1 · SA · 15 (c)" for each way to
/// attack with it, and what it does for the weapon it goes on or is fired from.
pub(super) fn weapon_texts(rules: &Rules, pick: &GearPick) -> Vec<Vec<String>> {
    let Some(gear) = pick.gear(rules) else {
        return Vec::new();
    };
    let ways = gear.weapons.iter().map(|w| weapon_lines(rules, pick, w));
    let mut texts: Vec<_> = ways.collect();
    let mut helps = Vec::new();
    if gear.aim > 0 {
        helps.push(format!("Accuracy +{}", gear.aim));
    }
    let recoil = gear.recoil_at(pick.rating);
    if recoil > 0 {
        helps.push(format!("RC +{recoil}"));
    }
    if let Some(load) = &gear.load {
        helps.extend(load_texts(load));
    }
    if !helps.is_empty() {
        texts.push(vec![helps.join(" · ")]);
    }
    texts
}

/// Which way it is where there are several, what it is rolled with, then the rest.
fn weapon_lines(rules: &Rules, pick: &GearPick, weapon: &Weapon) -> Vec<String> {
    let mut parts = vec![display_name(rules, "skills", &weapon.skill)];
    if let Some(Accuracy::Limit(_)) = weapon.accuracy {
        parts.push("Accuracy Physical limit".into());
    } else if let Some([plain, aimed]) = pick.accuracy(rules, weapon) {
        parts.push(format!("Accuracy {}", bracketed(plain, aimed)));
    }
    let mut rest = Vec::new();
    match &weapon.damage {
        Some(damage) => rest.push(damage_text(damage, pick.rating)),
        None if !weapon.ammo.is_empty() => rest.push("DV as loaded".into()),
        None => {}
    }
    let ap = weapon.ap_at(pick.rating);
    if ap != 0 {
        rest.push(format!("AP {ap:+}"));
    }
    if weapon.reach > 0 {
        rest.push(format!("Reach {}", weapon.reach));
    }
    match weapon.blast {
        Some(Blast::PerMeter(less)) => rest.push(format!("Blast -{less}/m")),
        Some(Blast::Radius(meters)) => rest.push(format!("Blast {meters} m radius")),
        None => {}
    }
    if !weapon.modes.is_empty() {
        let modes: Vec<_> = weapon.modes.iter().map(|m| m.name()).collect();
        rest.push(modes.join("/"));
    }
    let [plain, full] = weapon.recoil;
    if full > 0 {
        rest.push(format!("RC {}", bracketed(plain, full)));
    }
    if !weapon.ammo.is_empty() {
        let ammo = weapon.ammo.iter();
        let ammo = ammo.map(|m| format!("{} {}", m.rounds, m.feed.name()));
        rest.push(ammo.collect::<Vec<_>>().join(" or "));
    }
    let usage = weapon.usage.iter();
    let usage = usage.map(|id| display_name(rules, "gear-features", id));
    let values = [parts, rest].into_iter().filter(|p| !p.is_empty());
    usage.chain(values.map(|p| p.join(" · "))).collect()
}

/// "5 (7)": the value with everything in use in brackets, as the books print it.
pub(super) fn bracketed(plain: u8, full: u8) -> String {
    if plain == full {
        plain.to_string()
    } else {
        format!("{plain} ({full})")
    }
}

/// "DV STR + 3P", "DV 9S(e)".
fn damage_text(damage: &Damage, rating: Option<u8>) -> String {
    let kind = if damage.stun { "S" } else { "P" };
    let mark = damage.special.map_or("", SpecialDamage::mark);
    let value = match damage.plus {
        Some(DamageBase::Strength) => format!("STR + {}", damage.value),
        Some(DamageBase::Rating) => damage.value.saturating_add(rating.unwrap_or(0)).to_string(),
        None => damage.value.to_string(),
    };
    format!("DV {value}{kind}{mark}")
}

/// "DV -2S(e)", "AP -5 in place of the weapon's".
fn load_texts(load: &Load) -> Vec<String> {
    let mut texts = Vec::new();
    let kind = if load.stun { "S" } else { "" };
    let mark = load.special.map_or("", SpecialDamage::mark);
    if load.damage != 0 || load.stun {
        texts.push(format!("DV {:+}{kind}{mark}", load.damage));
    }
    if load.flat_ap {
        texts.push(format!("AP {} in place of the weapon's", load.ap));
    } else if load.ap != 0 {
        texts.push(format!("AP {:+}", load.ap));
    }
    texts
}

#[cfg(test)]
mod tests {
    use super::*;
    use persona_sr5_core::edit::gear::new_pick;

    #[test]
    fn weapons_read_like_the_book_tables() {
        let (rules, _) = rules_and_human();
        let pick = |id: &str| new_pick(rules.gear.iter().find(|g| g.id == id).unwrap());
        let texts = |id: &str| weapon_texts(&rules, &pick(id));
        assert_eq!(
            texts("ares-predator-v"),
            [["Pistols · Accuracy 5 (7)", "DV 8P · AP -1 · SA · 15 (c)"]]
        );
        assert_eq!(
            texts("ares-alpha"),
            [
                vec![
                    "Automatics · Accuracy 5 (7)",
                    "DV 11P · AP -2 · SA/BF/FA · RC 2 · 42 (c)"
                ],
                vec![
                    "Grenade launcher",
                    "Heavy Weapons · Accuracy 4 (6)",
                    "DV as loaded · SS · 6 (c)"
                ]
            ]
        );
        assert_eq!(
            texts("katana"),
            [["Blades · Accuracy 7", "DV STR + 3P · AP -3 · Reach 1"]]
        );
        assert_eq!(
            texts("ingram-valiant"),
            [[
                "Heavy Weapons · Accuracy 5 (6)",
                "DV 9P · AP -2 · BF/FA · RC 2 (3) · 50 (c) or 100 (belt)"
            ]]
        );
        assert_eq!(
            texts("fragmentation-grenade"),
            [[
                "Throwing Weapons · Accuracy Physical limit",
                "DV 18P(f) · AP +5 · Blast -1/m"
            ]]
        );
        assert_eq!(
            texts("stick-n-shock"),
            [["DV -2S(e) · AP -5 in place of the weapon's"]]
        );
        assert_eq!(texts("gel-rounds"), [["DV +0S · AP +1"]]);
        assert_eq!(texts("smartgun-system-external"), [["Accuracy +2"]]);
        assert!(texts("regular-ammo").is_empty() && texts("goggles").is_empty());
        // Rating / 4, rounded up.
        let mut bow = pick("bow");
        bow.rating = Some(5);
        assert_eq!(
            weapon_texts(&rules, &bow),
            [["Archery · Accuracy 6", "DV 7P · AP -2"]]
        );
        // A sight bought for it counts like a built-in one, and smartgun and laser never add up.
        let mut ak = pick("ak-97");
        ak.with.push(pick("laser-sight"));
        assert!(weapon_texts(&rules, &ak)[0][0].contains("Accuracy 5 (6)"));
        ak.with.push(pick("smartgun-system-internal"));
        assert!(weapon_texts(&rules, &ak)[0][0].contains("Accuracy 5 (7)"));
    }
}
