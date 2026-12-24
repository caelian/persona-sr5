//! What weapons, their accessories and ammunition do, in the words of the book tables.

use super::*;
use persona_sr5_core::character::UnarmedKind;
use persona_sr5_core::rules::{Accuracy, Blast, Damage, DamageBase, Load, SpecialDamage, Weapon};

/// A way to attack, or what an accessory or ammunition does for one.
pub(super) struct AttackText<'a> {
    /// The skill's name.
    pub(super) title: String,
    pub(super) lines: Vec<String>,
    pub(super) pool: Option<DicePool<'a>>,
}

/// In the hands of `character`, as part of `host`: the lines "Pistols · Accuracy 5 (7)" and "DV 8P · AP -1 · SA ·
/// 15 (c)" for each way to attack with it, and what it does for the weapon it goes on or is
/// fired from.
pub(super) fn weapon_texts<'a>(
    rules: &'a Rules,
    character: &'a Character,
    pick: &GearPick,
    host: Option<&GearPick>,
) -> Vec<AttackText<'a>> {
    let Some(gear) = pick.gear(rules) else {
        return Vec::new();
    };
    let ways = gear.weapons.iter().map(|w| {
        let attack = character.attack(rules, pick, host, w);
        AttackText {
            title: display_name(rules, "skills", &w.skill),
            lines: weapon_lines(rules, pick, w, &attack),
            pool: attack.pool,
        }
    });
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
        texts.push(AttackText {
            title: String::new(),
            lines: vec![helps.join(" · ")],
            pool: None,
        });
    }
    texts
}

/// Which way it is where there are several, what it is rolled with, then the rest.
fn weapon_lines(
    rules: &Rules,
    pick: &GearPick,
    weapon: &Weapon,
    attack: &AttackValues,
) -> Vec<String> {
    let mut parts = vec![display_name(rules, "skills", &weapon.skill)];
    if let Some(Accuracy::Limit(_)) = weapon.accuracy {
        let more = match attack.accuracy {
            0 => String::new(),
            n => format!(" {n:+}"),
        };
        parts.push(format!("Accuracy Physical limit{more}"));
    } else if let Some(accuracy) = pick.accuracy(rules, weapon) {
        let [plain, aimed] = accuracy.map(|n| plus(n, attack.accuracy));
        parts.push(format!("Accuracy {}", bracketed(plain, aimed)));
    }
    let mut rest = Vec::new();
    match &weapon.damage {
        Some(damage) => rest.push(damage_text(damage, pick.rating, attack)),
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

fn plus(value: u8, bonus: i32) -> u8 {
    (i32::from(value) + bonus).clamp(0, 255) as u8
}

/// "Accuracy Physical limit · DV 5P or S · AP -2", "Left arm · DV 9P": the attacks without a
/// weapon, the body's first.
pub(super) fn unarmed_texts<'a>(rules: &'a Rules, character: &'a Character) -> Vec<AttackText<'a>> {
    let texts = character.unarmed(rules).into_iter().map(|attack| {
        let with = attack.limb.map(|limb| capitalized(&limb));
        let with = with.unwrap_or_else(|| "Accuracy Physical limit".to_owned());
        let kind = match attack.kind {
            UnarmedKind::Stun => "S",
            UnarmedKind::Physical => "P",
            UnarmedKind::Either => "P or S",
        };
        let ap = match attack.ap {
            0 => String::new(),
            ap => format!(" · AP {ap:+}"),
        };
        AttackText {
            title: "Unarmed".to_owned(),
            lines: vec![format!("{with} · DV {}{kind}{ap}", attack.damage)],
            pool: attack.pool,
        }
    });
    texts.collect()
}

/// "5 (7)": the value with everything in use in brackets, as the books print it.
pub(super) fn bracketed(plain: u8, full: u8) -> String {
    if plain == full {
        plain.to_string()
    } else {
        format!("{plain} ({full})")
    }
}

/// "DV 9S(e)", with the Strength used and the Rating worked in.
fn damage_text(damage: &Damage, rating: Option<u8>, attack: &AttackValues) -> String {
    let kind = if damage.stun { "S" } else { "P" };
    let mark = damage.special.map_or("", SpecialDamage::mark);
    let base = match damage.plus {
        Some(DamageBase::Strength) => attack.strength,
        Some(DamageBase::Rating) => rating.unwrap_or(0).into(),
        None => 0,
    };
    let value = plus(damage.value, attack.damage + base);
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

    fn lines(texts: Vec<AttackText>) -> Vec<Vec<String>> {
        texts.into_iter().map(|t| t.lines).collect()
    }

    #[test]
    fn weapons_read_like_the_book_tables() {
        let (rules, mut human) = rules_and_human();
        human.attributes = NATURAL.map(|a| (a, 4)).into();
        let pick = |id: &str| new_pick(rules.gear.iter().find(|g| g.id == id).unwrap());
        let weapon_texts = |pick: &GearPick| lines(weapon_texts(&rules, &human, pick, None));
        let texts = |id: &str| weapon_texts(&pick(id));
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
            [["Blades · Accuracy 7", "DV 7P · AP -3 · Reach 1"]]
        );
        assert_eq!(
            texts("cyber-submachine-gun"),
            [[
                "Automatics · Accuracy 4 (6)",
                "DV 7P · SA/BF · RC 2 · 18 (m) or 32 (c)"
            ]]
        );
        assert_eq!(
            texts("spurs"),
            [["Unarmed Combat · Accuracy Physical limit", "DV 7P · AP -2"]]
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
            weapon_texts(&bow),
            [["Archery · Accuracy 6", "DV 7P · AP -2"]]
        );
        // A sight bought for it counts like a built-in one, and smartgun and laser never add up.
        let mut ak = pick("ak-97");
        ak.with.push(pick("laser-sight"));
        assert!(weapon_texts(&ak)[0][0].contains("Accuracy 5 (6)"));
        ak.with.push(pick("smartgun-system-internal"));
        assert!(weapon_texts(&ak)[0][0].contains("Accuracy 5 (7)"));
    }

    #[test]
    fn powers_change_the_attacks_with_their_skill() {
        let (rules, mut adept) = rules_and_human();
        adept.attributes = NATURAL.map(|a| (a, 4)).into();
        assert_eq!(
            lines(unarmed_texts(&rules, &adept)),
            [["Accuracy Physical limit · DV 4S"]]
        );
        adept.rules.books = vec!["sg".to_owned()];
        set_magic_type(&rules, &mut adept, Some(ADEPT.into()));
        adept.attributes.insert(Attribute::Magic, 6);
        let power = |id: &str, skill: Option<&str>, level| PowerPick {
            id: id.into(),
            skill: skill.map(str::to_owned),
            level,
            ..Default::default()
        };
        adept.magic.as_mut().unwrap().powers = vec![
            power("enhanced-accuracy", Some("pistols"), None),
            power("enhanced-accuracy", Some("throwing-weapons"), None),
            power("critical-strike", Some("blades"), None),
            power("critical-strike", Some("unarmed-combat"), None),
            power("killing-hands", None, None),
            power("penetrating-strike", None, Some(2)),
            power("missile-mastery", None, None),
        ];
        assert_eq!(adept.check(&rules), Vec::<String>::new());
        let pick = |id: &str| new_pick(rules.gear.iter().find(|g| g.id == id).unwrap());
        let texts = |id: &str| {
            let texts = weapon_texts(&rules, &adept, &pick(id), None);
            lines(texts).concat().join(" / ")
        };
        assert!(texts("ares-predator-v").starts_with("Pistols · Accuracy 6 (8) / DV 8P"));
        assert!(texts("ares-alpha").starts_with("Automatics · Accuracy 5 (7) / DV 11P"));
        assert!(texts("katana").contains("Accuracy 7 / DV 8P"));
        // Its skill is Unarmed Combat, but it is a weapon with an AP of its own.
        assert!(texts("shock-gloves").contains("DV 9S(e) · AP -5"));
        // Missile Mastery leaves explosives alone, Enhanced Accuracy doesn't.
        let grenade = texts("fragmentation-grenade");
        assert!(grenade.contains("Accuracy Physical limit +1 / DV 18P"));
        assert!(texts("throwing-knife").contains("DV 6P"));
        assert_eq!(
            lines(unarmed_texts(&rules, &adept)),
            [["Accuracy Physical limit · DV 5P or S · AP -2"]]
        );
        let mut arm = pick("obvious-full-arm");
        (arm.side, arm.strength) = (Some(Side::Left), Some(6));
        adept.gear.push(arm);
        assert_eq!(
            lines(unarmed_texts(&rules, &adept))[1..],
            [["Left arm · DV 7P or S · AP -2"]]
        );
    }
}
