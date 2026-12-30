//! What weapons, their accessories and ammunition do, in the words of the book tables.

use super::*;
use persona_sr5_core::character::{Control, ToxinValues, Unarmed, UnarmedKind, WeaponModification};
use persona_sr5_core::rules::{
    Accuracy, Autosoft, Blast, FiringRange, Load, SpecialDamage, Speed, ToxinDamage, Vector, Weapon,
};

/// A way to attack, or what an accessory or ammunition does for one.
pub(super) struct AttackText<'a> {
    /// The skill's name.
    pub(super) title: String,
    pub(super) lines: Vec<String>,
    pub(super) pool: Option<DicePool<'a>>,
    /// The kinds of bonuses the lines have already.
    pub(super) counted: &'static [BonusKind],
}

/// In the hands of `character`, as part of `host`: the lines "Pistols · Accuracy 5 (7)" and "DV 8P · AP -1 · SA ·
/// 15 (c)" for each way to attack with it, and what it does for the weapon it goes on or is
/// fired from.
pub(super) fn weapon_texts<'a>(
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

pub(super) fn way_text(mut way: WeaponWay) -> AttackText {
    AttackText {
        lines: weapon_lines(&way),
        title: way.skill,
        pool: way.pool.take(),
        counted: way.counted,
    }
}

/// A way to attack with a weapon, its values as the book tables write them.
pub(super) struct WeaponWay<'a> {
    /// The skill's name.
    pub(super) skill: String,
    /// Which way it is where there are several.
    pub(super) usage: Option<String>,
    /// Only for what a vehicle or a platform carries; all ways but the first leave out the values
    /// that are the same.
    pub(super) control: Option<Control>,
    /// With values of its own nonetheless.
    pub(super) differs: bool,
    pub(super) accuracy: Option<String>,
    /// What else changes the limit.
    pub(super) limits: Vec<String>,
    pub(super) damage: Option<String>,
    pub(super) ap: i32,
    pub(super) reach: i8,
    pub(super) blast: Option<String>,
    pub(super) modes: String,
    pub(super) recoil: Option<String>,
    pub(super) ammo: String,
    pub(super) range: Option<String>,
    pub(super) loaded: Option<String>,
    /// A line for its values, then one for each thing it does.
    pub(super) toxin: Vec<String>,
    pub(super) pool: Option<DicePool<'a>>,
    /// The kinds of bonuses the values have already.
    pub(super) counted: &'static [BonusKind],
}

/// Each way to attack with the weapon `pick`, which is part of `host`.
pub(super) fn weapon_ways<'a>(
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
pub(super) fn itemless_ways<'a>(
    rules: &'a Rules,
    character: &'a Character,
) -> impl Iterator<Item = (String, WeaponWay<'a>)> {
    let natural = character.natural_attacks(rules);
    let natural = natural.map(|(quality, weapon, attack)| {
        let name = display_name(rules, "qualities", &quality.id);
        (name, weapon_way(rules, None, weapon, attack))
    });
    let powers = character.power_attacks(rules);
    natural.chain(powers.map(|(power, weapon, attack)| {
        let way = weapon_way(rules, None, weapon, attack);
        (power_label(rules, power), way)
    }))
}

/// `None` for the usual way.
pub(super) fn control_title(control: Option<Control>) -> Option<&'static str> {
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
        None => display_name(rules, "skills", &weapon.skill),
        Some(Control::Itself) => Autosoft::Targeting.name().to_owned(),
        Some(_) => display_name(rules, "skills", GUNNERY),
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
        usage: usage.map(|id| display_name(rules, "gear-features", id)),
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
        true => format!("{}: {text}", display_name(rules, "gear", &values.gear.id)),
        false => text,
    }
}

/// "Contact, inhalation"
pub(super) fn vectors_text(gear: &Gear) -> String {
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

pub(super) fn speed_text(speed: Speed) -> String {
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
pub(super) fn toxin_notes(rules: &Rules, character: &Character, pick: &GearPick) -> Vec<String> {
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
pub(super) fn modification_text(what: WeaponModification, times: usize) -> String {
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
pub(super) fn modifications_text(pick: &GearPick) -> Option<String> {
    let texts = WeaponModification::ALL.map(|what| {
        let times = pick.modifications.iter().filter(|m| **m == what).count();
        (times > 0).then(|| modification_text(what, times))
    });
    let texts: Vec<_> = texts.into_iter().flatten().collect();
    (!texts.is_empty()).then(|| tr!("Modified: {list}", list = texts.join(", ")))
}

/// "Concealability +4", "Concealability +2 (compact +0)"
pub(super) fn concealability_text(rules: &Rules, pick: &GearPick) -> Option<String> {
    let usual = pick.concealability(rules)?;
    let compact = pick.concealability_compact(rules);
    let compact = compact.map(|n| tr!(" (compact {by})", by = format!("{n:+}")));
    let (by, compact) = (format!("{usual:+}"), compact.unwrap_or_default());
    Some(tr!("Concealability {by}{compact}", by, compact))
}

/// "Accuracy Physical limit · DV 5P or S · AP -2", "Left arm · DV 9P": the attacks without a
/// weapon, the body's first.
pub(super) fn unarmed_texts<'a>(rules: &'a Rules, character: &'a Character) -> Vec<AttackText<'a>> {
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
pub(super) fn unarmed_damage(attack: &Unarmed) -> String {
    let value = attack.damage;
    match attack.kind {
        UnarmedKind::Stun => tr!("{value}S", value),
        UnarmedKind::Physical => tr!("{value}P", value),
        UnarmedKind::Either => tr!("{value}P or S", value),
    }
}

/// "5 (7)": the value with everything in use in brackets, as the books print it.
pub(super) fn bracketed(plain: i32, full: i32) -> String {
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
        // Lines without a smartlink, and with one after this.
        let unlinked =
            |id: &str| lines(weapon_texts(&rules, &human, &pick(id), None))[0][0].clone();
        assert_eq!(
            unlinked("weapon/ares-predator-v"),
            "Pistols · Accuracy 5 (7 with a smartlink)"
        );
        assert_eq!(unlinked("weapon/steyr-tmp"), "Automatics · Accuracy 4 (5)");
        human.gear.push(pick("cyber/smartlink"));
        let weapon_texts = |pick: &GearPick| lines(weapon_texts(&rules, &human, pick, None));
        let texts = |id: &str| weapon_texts(&pick(id));
        assert_eq!(
            texts("weapon/ares-predator-v"),
            [[
                "Pistols · Accuracy 5 (7)",
                "DV 8P · AP -1 · SA · RC 3 · 15 (c) · Range 5/20/40/60 m"
            ]]
        );
        assert_eq!(
            texts("weapon/ares-alpha"),
            [
                vec![
                    "Automatics · Accuracy 5 (7)",
                    "DV 11P · AP -2 · SA/BF/FA · RC 5 · 42 (c) · Range 25/150/350/550 m"
                ],
                vec![
                    "Grenade launcher",
                    "Heavy Weapons · Accuracy 4 (6)",
                    "DV as loaded · SS · RC 3 · 6 (c) · Range 5-50/100/150/500 m"
                ]
            ]
        );
        assert_eq!(
            texts("weapon/katana"),
            [["Blades · Accuracy 7", "DV 7P · AP -3 · Reach 1"]]
        );
        assert_eq!(
            texts("cyber/submachine-gun"),
            [[
                "Automatics · Accuracy 4 (6)",
                "DV 7P · SA/BF · RC 5 · 18 (m) or 32 (c) · Range 10/40/80/150 m"
            ]]
        );
        assert_eq!(
            texts("cyber/spurs"),
            [["Unarmed Combat · Accuracy Physical limit", "DV 7P · AP -2"]]
        );
        assert_eq!(
            texts("weapon/ingram-valiant"),
            [[
                "Heavy Weapons · Accuracy 5 (6)",
                "DV 9P · AP -2 · BF/FA · RC 5 (6) · 50 (c) or 100 (belt) · Range 25/200/400/800 m"
            ]]
        );
        assert_eq!(
            texts("explosive/fragmentation-grenade"),
            [[
                "Throwing Weapons · Accuracy Physical limit",
                "DV 18P(f) · AP +5 · Blast -1/m · Range 8/16/24/40 m"
            ]]
        );
        assert_eq!(
            texts("ammo/stick-n-shock"),
            [["DV -2S(e) · AP -5 in place of the weapon's"]]
        );
        assert_eq!(texts("ammo/gel-rounds"), [["DV +0S · AP +1"]]);
        assert_eq!(
            texts("accessory/smartgun-system-external"),
            [["Accuracy +2 with a smartlink"]]
        );
        assert!(texts("ammo/regular-ammo").is_empty() && texts("vision/goggles").is_empty());
        // Rating / 4, rounded up. Strength 4 is all there is for damage and range.
        let mut bow = pick("weapon/bow");
        bow.rating = Some(5);
        assert_eq!(
            weapon_texts(&bow),
            [[
                "Archery · Accuracy 6",
                "DV 6P · AP -2 · Range 4/40/120/240 m"
            ]]
        );
        // A sight bought for it counts like a built-in one, and smartgun and laser never add up.
        let mut ak = pick("weapon/ak-97");
        ak.with.push(pick("accessory/laser-sight"));
        assert!(weapon_texts(&ak)[0][0].contains("Accuracy 5 (6)"));
        ak.with.push(pick("accessory/smartgun-system-internal"));
        assert!(weapon_texts(&ak)[0][0].contains("Accuracy 5 (7)"));
    }

    #[test]
    fn mounted_weapons_show_how_they_are_fired() {
        let (rules, mut c) = rules_and_human();
        let pick = |id: &str| new_pick(rules.gear.iter().find(|g| g.id == id).unwrap());
        let boat = pick("vehicle/morgan-cutlass");
        persona_sr5_core::edit::gear::buy(&rules, &mut c, &vec![], boat);
        c.gear[0].with[0].with.push(pick("weapon/stoner-ares-m202"));
        let mount = &c.gear[0].with[0];
        assert_eq!(
            lines(weapon_texts(&rules, &c, &mount.with[0], Some(mount))),
            [
                vec![
                    "Gunnery · Accuracy 5 · Sensor 5 with passive targeting",
                    "DV 10P · AP -3 · FA · RC 16 · 50 (c) or 100 (belt) · Range 40/250/750/1200 m"
                ],
                vec!["Gunnery · By hand · Accuracy 5"]
            ]
        );
    }

    #[test]
    fn what_is_loaded_shows() {
        let (rules, mut human) = rules_and_human();
        let pick = |id: &str, class| {
            let gear = rules.gear.iter().find(|g| g.id == id).unwrap();
            let pick = new_pick(gear);
            GearPick { class, ..pick }
        };
        let rifles = Some(GearCategory::AssaultRifles);
        human.gear = vec![
            pick("ammo/tracer-rounds", rifles),
            pick("explosive/fragmentation-grenade", None),
        ];
        let mut alpha = pick("weapon/ares-alpha", None);
        alpha.loaded = human.gear.iter().map(|a| Loaded::with(&rules, a)).collect();
        let texts = lines(weapon_texts(&rules, &human, &alpha, None)).concat();
        assert!(texts[0].ends_with(" · +1 for more than one bullet"));
        assert!(texts[1].starts_with("DV 11P · AP -2 · "));
        assert!(texts[1].ends_with(" · Loaded: Tracer rounds"));
        assert!(texts[4].starts_with("DV 18P(f) · AP +5 · Blast -1/m · SS"));
        assert!(texts[4].ends_with(" · Loaded: Fragmentation grenade"));
    }

    #[test]
    fn toxins_show_what_they_do() {
        let (rules, human) = rules_and_human();
        let pick = |id: &str| new_pick(rules.gear.iter().find(|g| g.id == id).unwrap());
        let holding = |id: &str, dose: &str| GearPick {
            with: vec![pick(dose)],
            ..pick(id)
        };
        let texts = |pick: &GearPick| lines(weapon_texts(&rules, &human, pick, None)).concat();
        let seven = "Power 12 · Penetration -2 · Physical damage · Contact, inhalation · \
            After 1 Combat Turn";
        assert_eq!(texts(&pick("toxin/seven-7")), [seven]);
        let patch = holding("medical/chem-patch", "toxin/seven-7");
        assert!(texts(&patch).is_empty());
        let effects = [
            "Disorientation: -2 dice for 10 minutes",
            "Nausea: no actions for 3 Combat Turns if more Power is left than Willpower; \
                wound modifiers doubled for 10 minutes",
            "Inert after 10 minutes in air",
        ];
        let notes = toxin_notes(&rules, &human, &patch);
        assert_eq!(notes[0], format!("Seven-7: {seven}"));
        assert_eq!(notes[1..], effects);
        let grenade = texts(&holding("explosive/gas-grenade", "toxin/seven-7"));
        assert!(grenade[1].starts_with("DV 12P · Blast 10 m radius"));
        assert_eq!(grenade[2..], notes[..1]);
        // Without a dose it is only the grenade.
        assert_eq!(texts(&pick("explosive/gas-grenade")).len(), 2);
    }

    #[test]
    fn powers_change_the_attacks_with_their_skill() {
        let (rules, mut adept) = rules_and_human();
        adept.attributes = NATURAL.map(|a| (a, 4)).into();
        assert_eq!(
            lines(unarmed_texts(&rules, &adept)),
            [["Accuracy Physical limit · DV 4S"]]
        );
        adept.rules.books = vec!["book/sg".to_owned()];
        set_magic_type(&rules, &mut adept, Some(ADEPT.into()));
        adept.attributes.insert(Attribute::Magic, 6);
        let power = |id: &str, skill: Option<&str>, level| PowerPick {
            id: id.into(),
            skill: skill.map(str::to_owned),
            level,
            ..Default::default()
        };
        adept.magic.as_mut().unwrap().powers = vec![
            power("adept-power/enhanced-accuracy", Some("skill/pistols"), None),
            power(
                "adept-power/enhanced-accuracy",
                Some("skill/throwing-weapons"),
                None,
            ),
            power("adept-power/critical-strike", Some("skill/blades"), None),
            power(
                "adept-power/critical-strike",
                Some("skill/unarmed-combat"),
                None,
            ),
            power("adept-power/killing-hands", None, None),
            power("adept-power/penetrating-strike", None, Some(2)),
            power("adept-power/missile-mastery", None, None),
        ];
        assert_eq!(adept.check(&rules), Vec::new());
        let pick = |id: &str| new_pick(rules.gear.iter().find(|g| g.id == id).unwrap());
        let texts = |id: &str| {
            let pick = pick(id);
            let texts = weapon_texts(&rules, &adept, &pick, None);
            lines(texts).concat().join(" / ")
        };
        assert!(
            texts("weapon/ares-predator-v")
                .starts_with("Pistols · Accuracy 6 (8 with a smartlink) / DV 8P")
        );
        assert!(
            texts("weapon/ares-alpha")
                .starts_with("Automatics · Accuracy 5 (7 with a smartlink) / DV 11P")
        );
        assert!(texts("weapon/katana").contains("Accuracy 7 / DV 8P"));
        // Its skill is Unarmed Combat, but it is a weapon with an AP of its own.
        assert!(texts("weapon/shock-gloves").contains("DV 9S(e) · AP -5"));
        // Missile Mastery leaves explosives alone, Enhanced Accuracy doesn't.
        let grenade = texts("explosive/fragmentation-grenade");
        assert!(grenade.contains("Accuracy Physical limit +1 / DV 18P"));
        assert!(texts("weapon/throwing-knife").contains("DV 6P"));
        assert_eq!(
            lines(unarmed_texts(&rules, &adept)),
            [["Accuracy Physical limit · DV 5P or S · AP -2"]]
        );
        let mut arm = pick("cyber/obvious-full-arm");
        (arm.side, arm.strength) = (Some(Side::Left), Some(6));
        adept.gear.push(arm);
        assert_eq!(
            lines(unarmed_texts(&rules, &adept))[1..],
            [["Left arm · DV 7P or S · AP -2"]]
        );
    }
}
