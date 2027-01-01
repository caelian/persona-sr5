//! What weapons, their accessories and ammunition do, in the words of the book tables.

use persona_sr5_core::character::{
    AttackValues, BonusKind, Character, Control, DicePool, GUNNERY, GearPick, Picked, ToxinValues,
    Unarmed, UnarmedKind, WeaponModification,
};
use persona_sr5_core::language::in_sentence;
use persona_sr5_core::names::{
    ammo_label, capitalized, counted, display_name, feature_names, power_label, skill_label,
};
use persona_sr5_core::rules::{
    Accuracy, Autosoft, Blast, Category, FiringRange, Gear, Load, Rules, SpecialDamage, Speed,
    ToxinDamage, Vector, Weapon,
};
use persona_sr5_core::tr;

/// A way to attack, or what an accessory or ammunition does for one.
pub(crate) struct AttackText<'a> {
    /// The skill's name.
    pub(crate) title: String,
    pub(crate) lines: Vec<String>,
    pub(crate) pool: Option<DicePool<'a>>,
    /// The kinds of bonuses the lines have already.
    pub(crate) counted: &'static [BonusKind],
}

/// In the hands of `character`, as part of `host`: the lines "Pistols · Accuracy 5 (7)" and "DV 8P · AP -1 · SA ·
/// 15 (c)" for each way to attack with it, and what it does for the weapon it goes on or is
/// fired from.
pub(crate) fn weapon_texts<'a>(
    rules: &'a Rules,
    character: &'a Character,
    pick: &'a GearPick,
    host: Option<&GearPick>,
) -> Vec<AttackText<'a>> {
    let Some(gear) = pick.gear(rules) else {
        return Vec::new();
    };
    let ways = weapon_ways(rules, character, pick, gear, host);
    let mut texts: Vec<_> = ways.map(way_text).collect();
    let mut helps = Vec::new();
    // Built-in ones are in the weapon's own lines.
    if let Some(aim) = gear.aim.filter(|_| gear.weapons.is_empty()) {
        let link = if aim.smartgun {
            tr!(" with a smartlink")
        } else {
            ""
        };
        helps.push(tr!(
            "Accuracy +{accuracy}{link}",
            accuracy = aim.accuracy,
            link
        ));
    }
    let recoil = gear.recoil_at(pick.rating);
    if recoil > 0 {
        helps.push(tr!("RC +{recoil}", recoil));
    }
    if let Some(load) = &gear.load {
        helps.extend(load_texts(load));
    }
    // What holds one has it below as a part.
    let toxin = character.toxin(rules, pick).filter(|_| gear.is_substance());
    let toxin = toxin.map(|t| toxin_text(rules, &t, false));
    let helps = (!helps.is_empty()).then(|| helps.join(" · "));
    texts.extend(helps.into_iter().chain(toxin).map(|line| AttackText {
        title: String::new(),
        lines: vec![line],
        pool: None,
        counted: &[],
    }));
    texts
}

pub(crate) fn way_text(mut way: WeaponWay) -> AttackText {
    AttackText {
        lines: weapon_lines(&way),
        title: way.skill,
        pool: way.pool.take(),
        counted: way.counted,
    }
}

/// A way to attack with a weapon, its values as the book tables write them.
pub(crate) struct WeaponWay<'a> {
    /// The skill's name.
    pub(crate) skill: String,
    /// Which way it is where there are several.
    pub(crate) usage: Option<String>,
    /// Only for what a vehicle or a platform carries; all ways but the first leave out the values
    /// that are the same.
    pub(crate) control: Option<Control>,
    /// With values of its own nonetheless.
    pub(crate) differs: bool,
    pub(crate) accuracy: Option<String>,
    /// What else changes the limit.
    pub(crate) limits: Vec<String>,
    pub(crate) damage: Option<String>,
    pub(crate) ap: i32,
    pub(crate) reach: i8,
    pub(crate) blast: Option<String>,
    pub(crate) modes: String,
    pub(crate) recoil: Option<String>,
    pub(crate) ammo: String,
    pub(crate) range: Option<String>,
    pub(crate) loaded: Option<String>,
    /// A line for its values, then one for each thing it does.
    pub(crate) toxin: Vec<String>,
    pub(crate) pool: Option<DicePool<'a>>,
    /// The kinds of bonuses the values have already.
    pub(crate) counted: &'static [BonusKind],
}

/// Each way to attack with the weapon `pick`, which is part of `host`.
pub(crate) fn weapon_ways<'a>(
    rules: &'a Rules,
    character: &'a Character,
    pick: &'a GearPick,
    gear: &'a Gear,
    host: Option<&GearPick>,
) -> impl Iterator<Item = WeaponWay<'a>> {
    gear.weapons.iter().flat_map(move |w| {
        let by_hand = character.attack_by_hand(rules, pick, host, w);
        let by_itself = character.attack_by_itself(rules, pick, host, w);
        let attacks = std::iter::once(character.attack(rules, pick, host, w));
        let attacks = attacks.chain(by_hand).chain(by_itself);
        attacks.map(|attack| weapon_way(rules, Some(pick), w, attack))
    })
}

/// The attacks with what is no item, each with the name of the quality or power it comes from:
/// natural weapons, then what powers allow with whatever is at hand.
pub(crate) fn itemless_ways<'a>(
    rules: &'a Rules,
    character: &'a Character,
) -> impl Iterator<Item = (String, WeaponWay<'a>)> {
    let natural = character.natural_attacks(rules);
    let natural = natural.map(|(quality, weapon, attack)| {
        let name = display_name(rules, Category::Qualities, &quality.id);
        (name, weapon_way(rules, None, weapon, attack))
    });
    let powers = character.power_attacks(rules);
    natural.chain(powers.map(|(power, weapon, attack)| {
        let way = weapon_way(rules, None, weapon, attack);
        (power_label(rules, power), way)
    }))
}

/// `None` for the usual way.
pub(crate) fn control_title(control: Option<Control>) -> Option<&'static str> {
    match control? {
        Control::Remote => None,
        Control::ByHand => Some(tr!("By hand")),
        Control::Itself => Some(tr!("By itself")),
    }
}

/// Without a `pick` for what is no item.
fn weapon_way<'a>(
    rules: &Rules,
    pick: Option<&GearPick>,
    weapon: &Weapon,
    attack: AttackValues<'a>,
) -> WeaponWay<'a> {
    let control = attack.mounted.map(|m| m.control);
    let skill = match control {
        None if weapon.exotic_skill(rules).is_some() => {
            let detail = attack.detail.clone();
            let detail = detail.unwrap_or(Picked::custom(tr!("untrained")));
            skill_label(rules, &weapon.skill, Some(&detail))
        }
        None => display_name(rules, Category::Skills, &weapon.skill),
        Some(Control::Itself) => Autosoft::Targeting.name().to_owned(),
        Some(_) => display_name(rules, Category::Skills, &GUNNERY),
    };
    let mut limits = Vec::new();
    if attack.burst_accuracy > 0 {
        let more = attack.burst_accuracy;
        limits.push(tr!("+{more} for more than one bullet", more));
    }
    if let Some(sensor) = attack.mounted.and_then(|m| m.sensor) {
        limits.push(tr!("Sensor {sensor} with passive targeting", sensor));
    }
    if let Some(processing) = attack.mounted.and_then(|m| m.remote) {
        limits.push(tr!(
            "By remote control at most Data Processing {processing}",
            processing
        ));
    }
    if let Some(more) = attack.mounted.map(|m| m.jumped_in).filter(|n| *n > 0) {
        limits.push(tr!("Limit +{more} jumped in", more));
    }
    let modes: Vec<_> = weapon.modes.iter().map(|m| m.name()).collect();
    let ammo = weapon.ammo.iter();
    let ammo = ammo.map(|m| {
        let rounds = pick.map_or(m.rounds.into(), |p| p.capacity_of(m.rounds));
        format!("{rounds} {}", m.feed.name())
    });
    let usage = weapon.usage.as_ref();
    WeaponWay {
        skill,
        usage: usage.map(|id| display_name(rules, Category::GearFeatures, id)),
        control,
        // Modifications work in the owner's hands only.
        differs: control == Some(Control::Itself)
            && pick.is_some_and(|p| !p.modifications.is_empty()),
        accuracy: weapon.accuracy.map(|accuracy| match accuracy {
            Accuracy::Limit(_) => match attack.accuracy {
                0 => tr!("Physical limit").into(),
                n => tr!("Physical limit {by}", by = format!("{n:+}")),
            },
            Accuracy::Fixed(own) => accuracy_text(own, &attack),
        }),
        limits,
        damage: match attack.dealt() {
            Some(damage) => Some(damage.to_string()),
            None if weapon.fires.is_some() && attack.loaded.is_none() => {
                Some(tr!("as loaded").into())
            }
            None => None,
        },
        ap: attack.ap,
        reach: attack.reach,
        blast: attack.blast.map(|blast| match blast {
            Blast::PerMeter(less) => format!("-{less}/m"),
            Blast::Radius(meters) => tr!("{meters} m radius", meters),
        }),
        modes: modes.join("/"),
        // By hand it is the same as by remote control.
        recoil: attack
            .recoil
            .filter(|_| control != Some(Control::ByHand))
            .map(|[plain, full]| bracketed(plain, full)),
        ammo: ammo.collect::<Vec<_>>().join(tr!(" or ")),
        range: attack.range.map(range_text),
        loaded: attack.loaded.map(|a| ammo_label(rules, a)),
        toxin: attack
            .toxin
            .map_or(Vec::new(), |t| toxin_lines(rules, &t, true)),
        counted: AttackValues::COUNTED,
        pool: attack.pool,
    }
}

/// Which way it is where there are several, what it is rolled with, then the rest.
fn weapon_lines(way: &WeaponWay) -> Vec<String> {
    let mut parts = vec![way.skill.clone()];
    let control = control_title(way.control);
    parts.extend(control.map(str::to_owned));
    parts.extend(way.accuracy.iter().map(|a| tr!("Accuracy {a}", a)));
    parts.extend(way.limits.iter().cloned());
    if control.is_some() && !way.differs {
        // The rest is above, as it is the same.
        parts.extend(way.recoil.iter().map(|r| tr!("RC {r}", r)));
        return vec![parts.join(" · ")];
    }
    let mut rest = Vec::new();
    rest.extend(way.damage.iter().map(|d| tr!("DV {d}", d)));
    if way.ap != 0 {
        rest.push(ap_text(way.ap));
    }
    if way.reach != 0 {
        rest.push(tr!("Reach {reach}", reach = way.reach));
    }
    rest.extend(way.blast.iter().map(|b| tr!("Blast {b}", b)));
    rest.push(way.modes.clone());
    rest.extend(way.recoil.iter().map(|r| tr!("RC {r}", r)));
    rest.push(way.ammo.clone());
    rest.extend(way.range.iter().map(|r| tr!("Range {r}", r)));
    rest.extend(way.loaded.iter().map(|name| tr!("Loaded: {name}", name)));
    rest.retain(|text| !text.is_empty());
    let values = [parts, rest].into_iter().filter(|p| !p.is_empty());
    let usage = way.usage.iter().cloned();
    let values = values.map(|p| p.join(" · "));
    usage
        .chain(values)
        // The ammunition's own row says what else it does.
        .chain(way.toxin.first().cloned())
        .collect()
}

/// "Seven-7: Power 12 · Penetration -2 · Physical damage · Contact, inhalation · After 1 Combat Turn"
fn toxin_text(rules: &Rules, values: &ToxinValues, named: bool) -> String {
    let toxin = values.toxin;
    let mut parts = vec![tr!("Power {power}", power = values.power)];
    if toxin.penetration != 0 {
        parts.push(tr!(
            "Penetration {penetration}",
            penetration = toxin.penetration
        ));
    }
    parts.extend(toxin.damage.map(|damage| match damage {
        ToxinDamage::Physical => tr!("Physical damage").to_owned(),
        ToxinDamage::Stun => tr!("Stun damage").to_owned(),
    }));
    parts.push(vectors_text(values.gear));
    parts.push(speed_text(toxin.speed));
    let text = parts.join(" · ");
    match named {
        true => format!(
            "{}: {text}",
            display_name(rules, Category::Gear, &values.gear.id)
        ),
        false => text,
    }
}

/// "Contact, inhalation"
pub(crate) fn vectors_text(gear: &Gear) -> String {
    let vectors = gear.vectors.iter();
    let vectors = vectors.map(|vector| match vector {
        Vector::Contact => tr!("Contact"),
        Vector::Ingestion => tr!("Ingestion"),
        Vector::Inhalation => tr!("Inhalation"),
        Vector::Injection => tr!("Injection"),
    });
    let vectors: Vec<_> = vectors.map(in_sentence).collect();
    capitalized(&vectors.join(", "))
}

pub(crate) fn speed_text(speed: Speed) -> String {
    let after = |time| tr!("After {time}", time);
    match speed {
        Speed::Turns(0) => tr!("Immediate").to_owned(),
        Speed::Turns(turns) => after(counted(
            turns.into(),
            tr!("Combat Turn"),
            tr!("Combat Turns"),
        )),
        Speed::Minutes { minutes } => after(counted(minutes.into(), tr!("minute"), tr!("minutes"))),
    }
}

fn toxin_lines(rules: &Rules, values: &ToxinValues, named: bool) -> Vec<String> {
    let features = feature_names(rules, &values.gear.features);
    std::iter::once(toxin_text(rules, values, named))
        .chain(features)
        .collect()
}

/// The same for what is no weapon, without its name for a toxin itself.
pub(crate) fn toxin_notes(rules: &Rules, character: &Character, pick: &GearPick) -> Vec<String> {
    let values = character.toxin(rules, pick);
    values.map_or(Vec::new(), |v| toxin_lines(rules, &v, v.gear.id != pick.id))
}

/// "5 (7)", "5 (6, 7 with a smartlink)".
fn accuracy_text(own: u8, attack: &AttackValues) -> String {
    let plain = plus(own, attack.accuracy);
    let linked = attack.aim_smartlinked;
    let linked = linked.map(|n| {
        tr!(
            "{accuracy} with a smartlink",
            accuracy = plain.saturating_add(n)
        )
    });
    let aimed = (attack.aim > 0).then(|| plain.saturating_add(attack.aim).to_string());
    let more: Vec<_> = aimed.into_iter().chain(linked).collect();
    match more.is_empty() {
        true => plain.to_string(),
        false => format!("{plain} ({})", more.join(", ")),
    }
}

fn plus(value: u8, bonus: i32) -> u8 {
    (i32::from(value) + bonus).clamp(0, 255) as u8
}

/// "AP -2": what `times` the modification does.
pub(crate) fn modification_text(what: WeaponModification, times: usize) -> String {
    match what {
        WeaponModification::Damage => tr!("DV +{times}", times),
        WeaponModification::ArmorPenetration => tr!("AP -{times}", times),
        WeaponModification::Accuracy => tr!("Accuracy +{times}", times),
        WeaponModification::RecoilCompensation => tr!("RC +{times}", times),
        WeaponModification::Ammunition => tr!("Ammunition +{times}%", times = 50 * times),
        WeaponModification::Concealability => tr!("Concealability -{times}", times),
        WeaponModification::Reach => tr!("Reach +{times}", times),
    }
}

/// "Modified: AP -2, RC +1"
pub(crate) fn modifications_text(pick: &GearPick) -> Option<String> {
    let texts = WeaponModification::ALL.map(|what| {
        let times = pick.modifications.iter().filter(|m| **m == what).count();
        (times > 0).then(|| modification_text(what, times))
    });
    let texts: Vec<_> = texts.into_iter().flatten().collect();
    (!texts.is_empty()).then(|| tr!("Modified: {list}", list = texts.join(", ")))
}

/// "Concealability +4", "Concealability +2 (compact +0)"
pub(crate) fn concealability_text(rules: &Rules, pick: &GearPick) -> Option<String> {
    let usual = pick.concealability(rules)?;
    let compact = pick.concealability_compact(rules);
    let compact = compact.map(|n| tr!(" (compact {by})", by = format!("{n:+}")));
    let (by, compact) = (format!("{usual:+}"), compact.unwrap_or_default());
    Some(tr!("Concealability {by}{compact}", by, compact))
}

/// "Accuracy Physical limit · DV 5P or S · AP -2", "Left arm · DV 9P": the attacks without a
/// weapon, the body's first.
pub(crate) fn unarmed_texts<'a>(rules: &'a Rules, character: &'a Character) -> Vec<AttackText<'a>> {
    let texts = character.unarmed(rules).into_iter().map(|attack| {
        let with = attack.limb.as_ref().map(|limb| capitalized(limb));
        let with = with.unwrap_or_else(|| tr!("Accuracy Physical limit").to_owned());
        let ap = match attack.ap {
            0 => String::new(),
            ap => format!(" · {}", ap_text(ap)),
        };
        let damage = tr!("DV {d}", d = unarmed_damage(&attack));
        AttackText {
            title: tr!("Unarmed").to_owned(),
            lines: vec![format!("{with} · {damage}{ap}")],
            pool: attack.pool,
            counted: Unarmed::COUNTED,
        }
    });
    texts.collect()
}

/// "AP -2"
fn ap_text(ap: i32) -> String {
    tr!("AP {ap}", ap = format!("{ap:+}"))
}

/// "5S", "7P or S".
pub(crate) fn unarmed_damage(attack: &Unarmed) -> String {
    let value = attack.damage;
    match attack.kind {
        UnarmedKind::Stun => tr!("{value}S", value),
        UnarmedKind::Physical => tr!("{value}P", value),
        UnarmedKind::Either => tr!("{value}P or S", value),
    }
}

/// "5 (7)": the value with everything in use in brackets, as the books print it.
pub(crate) fn bracketed(plain: i32, full: i32) -> String {
    if plain == full {
        plain.to_string()
    } else {
        format!("{plain} ({full})")
    }
}

/// "5/20/40/60 m", "5-50/100/150/500 m": where short to extreme range end.
fn range_text(range: FiringRange) -> String {
    let from = match range.from {
        0 => String::new(),
        from => format!("{from}-"),
    };
    format!("{from}{} m", range.to.map(|n| n.to_string()).join("/"))
}

/// "DV -2S(e)", "AP -5 in place of the weapon's".
fn load_texts(load: &Load) -> Vec<String> {
    let mut texts = Vec::new();
    let value = format!("{:+}", load.damage);
    let value = if load.stun {
        tr!("{value}S", value)
    } else {
        value
    };
    let mark = load.special.map_or("", SpecialDamage::mark);
    if load.damage != 0 || load.stun {
        texts.push(tr!("DV {value}{mark}", value, mark));
    }
    if load.flat_ap {
        texts.push(tr!("AP {ap} in place of the weapon's", ap = load.ap));
    } else if load.ap != 0 {
        texts.push(ap_text(load.ap.into()));
    }
    texts
}

#[cfg(test)]
mod tests;
