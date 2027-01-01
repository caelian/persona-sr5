use std::collections::BTreeMap;

use persona_sr5_core::character::{
    AttackValues, Character, DicePool, GUNNERY, GearPick, Habit, Initiative, ToxinValues, Unarmed,
};
use persona_sr5_core::names::{
    by_name, display_name, feature_names, focus_text, gear_detail, gear_label, habit_name,
    initiative_text, item_label, power_label,
};
use persona_sr5_core::rules::{
    Attribute, Category, Dependency, Duration, MatrixAttribute, Rules, Speed, Weapon,
};
use serde_json::{Value, json};

use super::matrix::device_defense;
use super::{pool_beside, pool_value};

/// The gear with the place of each.
pub(super) fn items<'a>(rules: &Rules, c: &'a Character) -> Vec<(usize, &'a GearPick)> {
    by_name(c.gear.iter().enumerate(), |(_, pick)| {
        item_label(rules, pick)
    })
}

pub(super) fn gear(rules: &Rules, c: &Character) -> Vec<Value> {
    let gear = items(rules, c).into_iter();
    gear.map(|(i, p)| item_value(rules, &[i], p)).collect()
}

pub(super) fn weapons(rules: &Rules, c: &Character) -> Vec<Value> {
    let weapons = by_name(c.weapons(rules), |(pick, ..)| item_label(rules, pick));
    weapons.into_iter().flat_map(|(pick, gear, host)| {
        gear.weapons.iter().map(move |weapon| {
            let attack = c.attack(rules, pick, host, weapon);
            let range = attack.range;
            let carrier = c.carrier(rules, pick, host);
            let by_hand = c.attack_by_hand(rules, pick, host, weapon);
            let by_itself = c.attack_by_itself(rules, pick, host, weapon);
            let by_itself = by_itself.map(|a| {
                json!({
                    "dice": attack_dice(rules, &a),
                    "accuracy-bonus": a.accuracy + i32::from(a.aim),
                    "limit-with-sensor-targeting": a.mounted.and_then(|m| m.sensor),
                    "recoil-compensation": a.recoil.map(|[plain, _]| plain),
                })
            });
            let platforms = pick.with.iter();
            let platform = platforms.filter_map(|p| autopilot(rules, c, p)).next();
            let mounted = attack.mounted;
            json!({
                "weapon": gear_label(rules, pick),
                "vehicle": carrier.map(|v| gear_label(rules, v)),
                "vehicle-item": carrier.and_then(|v| item(c, v)),
                "skill": mounted.map_or(&*weapon.skill, |_| &GUNNERY),
                "skill-detail": attack.detail,
                "dice-by-hand": by_hand.and_then(|a| a.pool).map(|pool| pool_value(rules, &pool)),
                "by-itself": by_itself,
                "firing-platform": platform,
                "limit-with-sensor-targeting": mounted.and_then(|m| m.sensor),
                "limit-at-most-by-remote-control": mounted.and_then(|m| m.remote),
                "limit-bonus-jumped-in": mounted.map(|m| m.jumped_in),
                "dice": attack_dice(rules, &attack),
                "strength": mounted.is_none().then_some(attack.strength),
                "accuracy-bonus": attack.accuracy,
                "accuracy-aimed-bonus": attack.accuracy + i32::from(attack.aim),
                "recoil-compensation": attack.recoil.map(|[plain, _]| plain),
                "recoil-compensation-deployed": attack.recoil.map(|[_, full]| full),
                "accuracy-burst-bonus": attack.burst_accuracy,
                "damage": attack.dealt().map(|d| d.to_string()),
                "toxin": attack.toxin.map(|t| toxin(rules, &t)),
                "ap": attack.ap,
                "reach": attack.reach,
                "rounds": weapon.ammo.iter().map(|m| pick.capacity_of(m.rounds)).collect::<Vec<_>>(),
                "special-modifications": pick.modifications,
                "concealability": pick.concealability(rules),
                "concealability-compact": pick.concealability_compact(rules),
                "minimum-range": range.map(|r| r.from),
                "ranges": range.map(|r| r.to),
                "loaded": attack.loaded.map(|a| gear_label(rules, a)),
            })
        })
    }).collect()
}

pub(super) fn unarmed(rules: &Rules, c: &Character) -> Vec<Value> {
    c.unarmed(rules)
        .into_iter()
        .map(|attack| {
            let mut value = json!(attack);
            let dice = |pool: DicePool| pool_beside(rules, &pool, Unarmed::COUNTED);
            value["dice"] = json!(attack.pool.map(dice));
            value
        })
        .collect()
}

pub(super) fn power_attacks(rules: &Rules, c: &Character) -> Vec<Value> {
    let improvised = by_name(c.power_attacks(rules), |(p, ..)| power_label(rules, p));
    improvised
        .into_iter()
        .map(|(p, w, attack)| itemless(rules, "power", &p.id, w, attack))
        .collect()
}

pub(super) fn natural_attacks(rules: &Rules, c: &Character) -> Vec<Value> {
    let natural = by_name(c.natural_attacks(rules), |(q, ..)| {
        display_name(rules, Category::Qualities, &q.id)
    });
    natural
        .into_iter()
        .map(|(q, w, attack)| itemless(rules, "quality", &q.id, w, attack))
        .collect()
}

/// An attack with what is no item; `of` is the name for the `id`.
fn itemless(rules: &Rules, of: &str, id: &str, weapon: &Weapon, attack: AttackValues) -> Value {
    json!({
        of: id,
        "skill": weapon.skill,
        "skill-detail": attack.detail,
        "dice": attack_dice(rules, &attack),
        "accuracy-bonus": attack.accuracy,
        "damage": attack.damage.map(|d| d.to_string()),
        "ap": attack.ap,
        "reach": attack.reach,
    })
}

fn attack_dice(rules: &Rules, attack: &AttackValues) -> Option<Value> {
    let pool = attack.pool.as_ref();
    pool.map(|pool| pool_beside(rules, pool, AttackValues::COUNTED))
}

/// Its place, as several may be called the same.
fn item(c: &Character, pick: &GearPick) -> Option<usize> {
    c.gear.iter().position(|p| std::ptr::eq(p, pick))
}

pub(super) fn vehicles(rules: &Rules, c: &Character) -> Vec<Value> {
    let vehicles = by_name(c.vehicles(rules), |(pick, _)| item_label(rules, pick));
    vehicles
        .into_iter()
        .map(|(pick, vehicle)| {
            let pool = c.vehicle_pool(rules, pick);
            let mounts = pick.weapon_mounts(rules);
            json!({
                "item": item(c, pick),
                "vehicle": gear_label(rules, pick),
                "quantity": pick.quantity,
                "drone": vehicle.is_drone(),
                "rigger-interface": pick.is_rigged(rules),
                "skill": vehicle.skill,
                "dice": pool.as_ref().map(|pool| pool_value(rules, pool)),
                // Against attacks on it, with its Handling as the limit.
                "driver-defense": pool_value(rules, &c.driver_defense(rules, pick)),
                // More dice for that, not against ramming: an Interrupt Action, Initiative -10.
                "evasive-driving": c.evasive_driving(rules),
                "handling": vehicle.handling[0],
                "handling-off-road": vehicle.handling[1],
                "handling-limit": vehicle.handling.map(|n| c.gear_limit(rules, n)),
                "speed-limit": vehicle.speed.map(|n| c.gear_limit(rules, n)),
                "speed": vehicle.speed[0],
                "speed-off-road": vehicle.speed[1],
                "acceleration": vehicle.acceleration,
                "body": vehicle.body,
                "armor": vehicle.armor,
                "damage-resistance": vehicle.soak(),
                "monitor": vehicle.monitor(),
                "pilot": vehicle.pilot,
                "sensor": pick.sensor(rules),
                "seats": vehicle.seats,
                "weapon-mounts-used": mounts.map(|(used, _)| used),
                "weapon-mounts-max": mounts.map(|(_, max)| max),
                "slaved": pick.slaved,
                "by-itself": autopilot(rules, c, pick),
            })
        })
        .collect()
}

pub(super) fn toxins(rules: &Rules, c: &Character) -> Vec<Value> {
    let toxins = all_items(rules, c).into_iter();
    let toxins = toxins.filter(|p| p.gear(rules).is_some_and(|g| g.toxin.is_some()));
    let toxins = toxins.filter_map(|p| c.toxin(rules, p));
    toxins.map(|t| toxin(rules, &t)).collect()
}

pub(super) fn drugs(rules: &Rules, c: &Character) -> Vec<Value> {
    let picks = all_items(rules, c).into_iter();
    picks.filter_map(|p| drug(rules, c, p)).collect()
}

pub(super) fn addictions(rules: &Rules, c: &Character) -> Vec<Value> {
    let habits = by_name(c.habits(rules), |habit| habit_name(rules, habit.of));
    habits.iter().map(|h| habit(rules, c, h)).collect()
}

pub(super) fn foci(rules: &Rules, c: &Character) -> Value {
    let held = c.foci(rules);
    let foci = by_name(c.all_foci(rules), |(_, pick)| item_label(rules, pick));
    let foci = foci.into_iter().map(|(place, pick)| {
        json!({
            "place": place,
            "focus": gear_label(rules, pick),
            "force": pick.rating,
            "quantity": pick.quantity,
            "bonded": pick.bonded,
            // Only then does it do anything.
            "active": pick.bonded && c.in_use(pick),
            "does": focus_text(rules, pick),
        })
    });
    json!({
        "bonded": held.count,
        "bonded-max": held.magic,
        "force-bonded": held.force,
        "force-bonded-max": held.force_max,
        "force-active": held.active_force,
        // More than this in use risks an addiction.
        "force-active-safe": held.safe_force,
        "risks-addiction": c.risks_focus_addiction(rules),
        "foci": foci.collect::<Vec<_>>(),
    })
}

/// Parts too.
fn all_items<'a>(rules: &Rules, c: &'a Character) -> Vec<&'a GearPick> {
    by_name(c.gear.iter().flat_map(GearPick::all), |p| {
        item_label(rules, p)
    })
}

/// What the Pilot of the vehicle or firing platform rolls when nobody controls it.
fn autopilot(rules: &Rules, c: &Character, pick: &GearPick) -> Option<Value> {
    let auto = c.autopilot(rules, pick)?;
    let slots = pick.program_slots(rules);
    let tests = auto.tests.iter();
    let tests = tests.map(|t| {
        json!({
            "test": t.kind.test(),
            "dice": t.dice,
            // Without one the books have no rule: the dice are Persona's reading.
            "autosoft": t.trained,
        })
    });
    Some(json!({
        "initiative": auto.initiative.map(|(base, dice)| initiative_text(&Initiative { base, dice })),
        // Autosofts too.
        "programs-running": slots.map(|(used, _)| used),
        "programs-max": slots.map(|(_, max)| max),
        "programs-of-console": auto.shared,
        "matrix": auto.matrix.map(|matrix| {
            let attributes = MatrixAttribute::ALL.into_iter().zip(matrix.attributes);
            json!({
                "attributes": attributes.collect::<BTreeMap<_, _>>(),
                "defense": device_defense(rules, &matrix.defense),
                "trace-icon-defense": matrix.trace_defense,
            })
        }),
        "tests": tests.collect::<Vec<_>>(),
    }))
}

/// An item and its parts, these in the order of their places.
fn item_value(rules: &Rules, place: &[usize], pick: &GearPick) -> Value {
    let detail = gear_detail(rules, pick).filter(|_| pick.names_detail(rules));
    let built_in = pick
        .built_in(rules)
        .map(|part| json!({ "item": display_name(rules, Category::Gear, part.id), "rating": part.rating }));
    let parts = pick.with.iter().enumerate();
    let parts = parts.map(|(i, part)| item_value(rules, &[place, &[i]].concat(), part));
    json!({
        "place": place,
        "item": gear_label(rules, pick),
        "detail": detail,
        "rating": pick.rating,
        // Those in packs counted one by one; of a part, how many are in one of its host.
        "amount": pick.amount(rules),
        "used-up": pick.gear(rules).is_some_and(|g| g.used_up),
        "built-in": built_in.collect::<Vec<_>>(),
        "parts": parts.collect::<Vec<_>>(),
    })
}

/// What the picks lead to.
fn toxin(rules: &Rules, values: &ToxinValues) -> Value {
    let effects = feature_names(rules, &values.gear.features);
    json!({
        "toxin": values.gear.id,
        "power": values.power,
        "penetration": values.toxin.penetration,
        "damage": values.damage().map(|d| d.to_string()),
        "speed": speed(values.toxin.speed),
        "effects": effects.collect::<Vec<_>>(),
    })
}

fn speed(speed: Speed) -> Value {
    match speed {
        Speed::Turns(turns) => json!({ "combat-turns": turns }),
        Speed::Minutes { minutes } => json!({ "minutes": minutes }),
    }
}

fn drug(rules: &Rules, c: &Character, pick: &GearPick) -> Option<Value> {
    let gear = pick.gear(rules)?;
    let drug = gear.drug.as_ref()?;
    let effects = feature_names(rules, &gear.features);
    Some(json!({
        "drug": pick.id,
        "taken": pick.taken,
        "speed": speed(drug.speed),
        "duration": match drug.duration {
            Duration::Hours(most) => {
                let body = c.attribute(rules, Attribute::Body);
                format!("{} h", Duration::hours_left(most, body))
            }
            Duration::TensOfMinutes => "10 × 1D6 min".to_owned(),
            Duration::Days(days) => format!("{days} days"),
        },
        "stun-damage-afterwards": drug.crash,
        "effects": effects.collect::<Vec<_>>(),
        "raises-no-reaction-beside": c.drug_outdone_by(rules, pick).map(|p| &p.id),
        "overdose-by-another-dose": c.second_dose(rules, pick).map(|n| format!("{n}S")),
        "overdose": c.overdose(rules, pick).map(|(others, damage)| {
            let others: Vec<_> = others.iter().map(|p| &p.id).collect();
            json!({ "while-on": others, "damage": format!("{damage}S") })
        }),
    }))
}

/// An addiction or what may become one, with the dice of its tests.
fn habit(rules: &Rules, c: &Character, habit: &Habit) -> Value {
    let dice = |pools: Vec<(Dependency, DicePool)>| {
        let pools = pools.into_iter();
        let pools =
            pools.map(|(kind, pool)| json!({ "kind": kind, "dice": pool_value(rules, &pool) }));
        pools.collect::<Vec<_>>()
    };
    json!({
        "to": habit.of,
        // Absent without the quality: only a risk.
        "addicted": habit.pick.map(|pick| &pick.parts),
        "kind": habit.kind,
        "rating": habit.rating,
        "threshold": habit.threshold,
        "test-after-weeks-in-a-row": habit.weeks(),
        "addiction-tests": dice(c.addiction_pools(rules, habit)),
        "withdrawal-tests": habit.pick.map(|_| dice(c.withdrawal_pools(rules, habit))),
    })
}
