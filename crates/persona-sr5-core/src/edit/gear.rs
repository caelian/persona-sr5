use std::ops::RangeInclusive;

use super::*;
use crate::character::{
    DrugPhase, Grip, LIMB_ATTRIBUTE, Loaded, Side, WeaponModification, focus_force,
};

/// A pick's place in the list, then for a part its place in that pick, and so on.
pub type Place = Vec<usize>;

/// One of the item at its lowest rating.
pub fn new_pick(gear: &Gear) -> GearPick {
    GearPick {
        id: gear.id.clone(),
        rating: gear.ratings.map(|[min, _]| min),
        quantity: 1,
        skill: None,
        class: None,
        detail: None,
        spells: None,
        spirit: None,
        model: None,
        power: None,
        bonded: false,
        price: None,
        strength: None,
        agility: None,
        side: None,
        hand: None,
        loaded: Vec::new(),
        modifications: Vec::new(),
        grade: Grade::Standard,
        burnout: false,
        stowed: false,
        burned: false,
        dead: false,
        taken: None,
        offline: false,
        slaved: false,
        chosen: false,
        persona: false,
        arrangement: None,
        overclocked: None,
        factory: false,
        with: Vec::new(),
    }
}

/// Whether the part has its host's Rating, or is worth it: a weak licence gives a good
/// fake SIN away.
pub fn shares_rating(part: &Gear) -> bool {
    part.host_rated || part.ratings.is_some() && matches!(part.fits, Some(Fits::Item(_)))
}

/// One of the part for `host`, at the host's Rating where the two belong together.
pub fn new_part(rules: &Rules, gear: &Gear, host: &GearPick) -> GearPick {
    let mut part = new_pick(gear);
    if let (true, Some([min, max]), Some(rating)) = (shares_rating(gear), gear.ratings, host.rating)
    {
        part.rating = Some(rating.clamp(min, max));
    }
    if gear.names_own_vehicle() && host.vehicle(rules).is_some() {
        part.model = Some(host.id.clone());
    }
    part
}

/// Whether the player chooses what the autosoft is made for: not where only one makes sense.
pub fn asks_model(gear: &Gear, host: Option<&Gear>) -> bool {
    match gear.choice {
        Some(GearChoice::Vehicle) => host.is_none_or(Gear::is_console),
        Some(GearChoice::MountedWeapon) => host.is_none_or(Gear::names_models),
        _ => false,
    }
}

/// Why the soft at `place` can't be switched on beside what runs already.
pub fn stopped_by(rules: &Rules, c: &Character, place: &[usize]) -> Option<String> {
    let pick = pick_at(&c.gear, place).filter(|p| p.stowed)?;
    let gear = pick.gear(rules)?;
    if gear.runs_in_host() {
        let host = pick_at(&c.gear, &place[..place.len() - 1])?;
        return host.soft_stopped_by(rules, gear);
    }
    c.skillsoft_stopped_by(rules, pick)
}

/// Why no more of the item can be slaves of what it would be a slave of.
pub fn slaving_stopped_by(rules: &Rules, c: &Character, i: usize) -> Option<String> {
    let pick = c.gear.get(i).filter(|p| !p.slaved)?;
    let (used, max) = c.slaves(rules, c.possible_master(rules, pick)?)?;
    let left = max.saturating_sub(used);
    let taken = u32::from(pick.quantity) > left;
    taken.then(|| tr!("{left} of {max} slaves left", left, max))
}

/// Puts the console at `i` to use instead of any other.
pub fn use_console(c: &mut Character, i: usize) {
    for (n, pick) in c.gear.iter_mut().enumerate() {
        pick.chosen = n == i;
    }
}

/// Runs the persona on the device; without one it is the best device or the living persona.
pub fn run_persona(c: &mut Character, place: Option<&Place>) {
    fn clear(gear: &mut [GearPick]) {
        for pick in gear {
            pick.persona = false;
            clear(&mut pick.with);
        }
    }
    clear(&mut c.gear);
    if let Some(place) = place {
        edit_at(c, place, |p| p.persona = true);
    }
}

/// Gives the attribute the `n`th value of a cyberdeck's array; what had that gets its value
/// (Core p.228, GRW p.225).
pub fn arrange(c: &mut Character, place: &Place, attribute: MatrixAttribute, n: usize) {
    edit_at(c, place, |p| {
        let mut order = p.matrix_order();
        if let Some(old) = order.iter().position(|a| *a == attribute)
            && n < order.len()
        {
            order.swap(old, n);
            p.arrangement = (order != MatrixAttribute::ALL).then_some(order);
        }
    });
}

/// Whether the character can raise an attribute of the item by overclocking it.
pub fn can_overclock(rules: &Rules, c: &Character, pick: &GearPick) -> bool {
    let gear = pick.gear(rules);
    gear.is_some_and(|g| g.attribute_array.is_some()) && c.is_overclocker(rules)
}

/// Raises that attribute of the cyberdeck in place of another, or none.
pub fn overclock(c: &mut Character, place: &Place, attribute: Option<MatrixAttribute>) {
    edit_at(c, place, |p| p.overclocked = attribute);
}

/// Sets the Rating, also of the parts that share it and had the same one.
pub fn set_rating(rules: &Rules, pick: &mut GearPick, rating: u8) {
    let before = pick.rating.replace(rating);
    for part in &mut pick.with {
        if part.rating == before && part.gear(rules).is_some_and(shares_rating) {
            part.rating = Some(rating);
        }
    }
}

/// Puts the power into the qi focus, which then has the Force for it.
pub fn set_power(rules: &Rules, pick: &mut GearPick, power: PowerPick) {
    pick.rating = focus_force(rules, &power).or(pick.rating);
    pick.power = Some(power);
}

/// Whether an entry can hold several of the item: of parts only spare clips and the like do, and
/// what comes for free or has modifications stays a single one.
pub fn takes_quantity(rules: &Rules, pick: &GearPick, host: Option<&GearPick>) -> bool {
    let single = pick.factory || !pick.modifications.is_empty();
    !single && (host.is_none() || pick.gear(rules).is_none_or(Gear::is_reload))
}

/// Sets the price for one, within what the item can cost.
pub fn set_price(rules: &Rules, c: &mut Character, place: &Place, price: u32) {
    edit_at(c, place, |p| {
        if let Some(gear) = p.gear(rules)
            && let Some(max) = gear.max_cost
        {
            let min = gear.cost_at(p.rating);
            let price = price.clamp(min, max);
            p.price = Some(price).filter(|n| *n != min);
        }
    });
}

/// What a cyberlimb's Strength or Agility can be customized to.
pub fn limb_range(rules: &Rules, c: &Character, attribute: Attribute) -> RangeInclusive<u8> {
    let max = c.attribute_max(rules, attribute).unwrap_or(LIMB_ATTRIBUTE);
    LIMB_ATTRIBUTE..=max.max(LIMB_ATTRIBUTE)
}

/// Sets a cyberlimb's Strength or Agility before enhancements.
pub fn customize_limb(pick: &mut GearPick, attribute: Attribute, value: u8) {
    let value = Some(value).filter(|n| *n > LIMB_ATTRIBUTE);
    match attribute {
        Attribute::Strength => pick.strength = value,
        Attribute::Agility => pick.agility = value,
        _ => {}
    }
}

/// Moves a cyberlimb to the other side; one that is there trades places with it.
pub fn set_side(rules: &Rules, c: &mut Character, i: usize, side: Side) {
    let place = |p: &GearPick| p.gear(rules).and_then(|g| g.limb).map(|l| l.place);
    let Some((kind, old)) = c.gear.get(i).map(|p| (place(p), p.side)) else {
        return;
    };
    for other in &mut c.gear {
        if place(other) == kind && other.side == Some(side) {
            other.side = Some(old.unwrap_or(side.other()));
        }
    }
    c.gear[i].side = Some(side);
}

/// Sets what the weapon is held in. The usual one is left out, so that it follows the main hand.
pub fn set_hand(rules: &Rules, c: &mut Character, place: &Place, hand: Grip) {
    let gear = pick_at(&c.gear, place).and_then(|p| p.gear(rules));
    let usual = gear.map(|g| c.usual_grip(rules, g));
    edit_at(c, place, |p| {
        p.hand = Some(hand).filter(|h| Some(*h) != usual)
    });
}

/// Loads the weapon, for its way to attack `way`, or unloads it.
pub fn set_loaded(
    rules: &Rules,
    c: &mut Character,
    place: &Place,
    way: usize,
    ammo: Option<Loaded>,
) {
    edit_at(c, place, |p| {
        if let Some(weapon) = p.gear(rules).and_then(|g| g.weapons.get(way)) {
            p.loaded.retain(|l| !l.fits(rules, weapon));
            p.loaded.extend(ammo);
        }
    });
}

/// Why the weapon can't have exactly these Special Modifications.
pub fn modifications_stopped_by(
    rules: &Rules,
    c: &Character,
    place: &[usize],
    wanted: &[WeaponModification],
) -> Option<String> {
    let pick = pick_at(&c.gear, place)?;
    let gear = pick.gear(rules)?;
    if !wanted.iter().all(|m| m.goes_on(gear)) {
        return Some(tr!("Adds nothing it doesn't have").into());
    }
    if pick.quantity > 1 {
        return Some(tr!("Only one item can have them").into());
    }
    if c.modified_weapons().any(|p| !std::ptr::eq(p, pick)) {
        return Some(tr!("Another weapon has them").into());
    }
    let needed: u32 = wanted.iter().map(|m| u32::from(m.points())).sum();
    let max = c.modification_points(rules);
    (needed > max).then(|| tr!("Needs {needed} of {max} points", needed, max))
}

pub fn set_modifications(c: &mut Character, place: &Place, mut all: Vec<WeaponModification>) {
    all.sort_unstable();
    edit_at(c, place, |p| p.modifications = all);
}

/// The Capacity left for parts of the item at `place`: its own, or that of what it is in.
/// `None` when they need none; those of an implant cost Essence then.
pub fn room(rules: &Rules, gear: &[GearPick], place: &[usize]) -> Option<u32> {
    let host = pick_at(gear, place)?;
    match host.gear(rules)?.capacity_at(host.rating) {
        Some(capacity) => Some(capacity.saturating_sub(host.capacity_used(rules))),
        None => room(rules, gear, &place[..place.len() - 1]),
    }
}

/// Why the part doesn't go into the item at `place` as it is.
pub fn misfit(
    rules: &Rules,
    c: &Character,
    place: &[usize],
    gear: &Gear,
    rating: Option<u8>,
) -> Option<String> {
    let host = pick_at(&c.gear, place)?;
    let slots = gear.slots_at(rating);
    if let Some(room) = room(rules, &c.gear, place).filter(|room| slots > *room) {
        return Some(tr!("Needs {slots} Capacity, {room} left", slots, room));
    }
    if gear.goes_in_once() && host.with.iter().any(|p| p.id == gear.id) {
        return Some(tr!("Only one goes in").into());
    }
    if !host.has_mount_for(rules, gear) {
        return Some(tr!("No mount free").into());
    }
    if let (Some(mount), Some((used, max))) = (gear.weapon_mount, host.weapon_mounts(rules)) {
        let (slots, left) = (mount.slots(), max.saturating_sub(used));
        if u32::from(slots) > left {
            let needed = counted(slots.into(), tr!("weapon mount"), tr!("weapon mounts"));
            return Some(tr!("Needs {needed}, {left} left", needed, left));
        }
    }
    if gear.is_substance() && host.dose(rules).is_some() {
        return Some(tr!("Holds a dose already").into());
    }
    if gear.size.is_some() && host.armed_with(rules) > 0 {
        return Some(tr!("Holds a weapon already").into());
    }
    let outer = pick_at(&c.gear, &place[..place.len() - 1]).and_then(|p| p.gear(rules));
    if let Some(why) = outer.and_then(|outer| host.refuses(outer, gear)) {
        return Some(capitalized(why));
    }
    let missing = |id: &&String| host.with.iter().all(|p| p.id != **id);
    if let Some(needs) = gear.needs.as_ref().filter(missing) {
        return Some(tr!(
            "Needs {item}",
            item = display_name(rules, Category::Gear, needs)
        ));
    }
    let taken = host.gear(rules)?.takes_rating(gear, rating);
    (!taken).then(|| tr!("Rating too high for it").into())
}

/// Why the implant can't go into the body.
pub fn barred(rules: &Rules, character: &Character, pick: &GearPick) -> Option<String> {
    if let Some(other) = character.kept_out_by(rules, pick) {
        return Some(match other.id == pick.id {
            true => tr!("Only one goes in").into(),
            false => tr!("No place beside {item}", item = gear_label(rules, other)),
        });
    }
    if let Some(place) = character.place_missing(rules, pick) {
        return Some(tr!("There is no {place}", place));
    }
    if let Some(place) = character.place_taken(rules, pick) {
        return Some(tr!("The {place} is replaced already", place));
    }
    let bioware = pick.gear(rules).is_some_and(Gear::is_bioware);
    let quality = character.rejects_bioware(rules).filter(|_| bioware)?;
    let quality = display_name(rules, Category::Qualities, &quality.id);
    Some(tr!("{quality} rejects bioware", quality))
}

/// Puts the item into the one at `place`, or into the list when that is empty.
pub fn buy(rules: &Rules, c: &mut Character, place: &Place, mut pick: GearPick) {
    add_factory_parts(rules, &mut pick);
    if place.is_empty() {
        return c.add_gear(rules, pick);
    }
    if let Some(soft) = pick.gear(rules).filter(|g| g.runs_in_host())
        && let Some(host) = pick_at(&c.gear, place)
    {
        pick.stowed = host.soft_stopped_by(rules, soft).is_some();
    }
    let includes = pick.gear(rules).map_or(&[][..], |g| &g.includes);
    // Only the implant itself has the grade.
    let part = pick.in_grade(Grade::Standard);
    edit_at(c, place, |host| fit_part(host, part, includes));
}

/// Adds the parts the item is sold with, unless they are there.
fn add_factory_parts(rules: &Rules, pick: &mut GearPick) {
    if pick.with.iter().any(|p| p.factory) {
        return;
    }
    let parts = pick.gear(rules).into_iter().flat_map(Gear::factory_parts);
    let parts = parts.filter_map(|part| {
        let gear = rules.gear.iter().find(|g| g.id == part.id)?;
        Some(GearPick {
            rating: part.rating,
            model: part.model.map(str::to_owned),
            factory: true,
            ..new_pick(gear)
        })
    });
    pick.with.splice(0..0, parts);
}

/// Adds the part in place of those it includes, which would be paid twice.
fn fit_part(host: &mut GearPick, part: GearPick, includes: &[String]) {
    host.with.retain(|p| !includes.contains(&p.id));
    host.with.push(part);
}

pub fn pick_at<'a>(gear: &'a [GearPick], place: &[usize]) -> Option<&'a GearPick> {
    let (&i, inner) = place.split_first()?;
    let pick = gear.get(i)?;
    if inner.is_empty() {
        Some(pick)
    } else {
        pick_at(&pick.with, inner)
    }
}

/// The list the place is in, and where in it.
fn list_at<'a>(
    gear: &'a mut Vec<GearPick>,
    place: &[usize],
) -> Option<(&'a mut Vec<GearPick>, usize)> {
    let (&i, inner) = place.split_first()?;
    if inner.is_empty() {
        (i < gear.len()).then_some((gear, i))
    } else {
        list_at(&mut gear.get_mut(i)?.with, inner)
    }
}

pub fn edit_at(c: &mut Character, place: &Place, change: impl FnOnce(&mut GearPick)) {
    if let Some((list, i)) = list_at(&mut c.gear, place) {
        change(&mut list[i]);
    }
}

/// Puts the item on or takes it off, or switches an implant.
pub fn switch(rules: &Rules, c: &mut Character, place: &Place, on: bool) {
    match place[..] {
        [i] => c.switch_gear(rules, i, on),
        _ => edit_at(c, place, |p| p.stowed = !on),
    }
}

/// Sets what the drug does to the character, whichever of its doses that is.
pub fn set_taken(c: &mut Character, place: &Place, taken: Option<DrugPhase>) {
    fn clear(gear: &mut [GearPick], id: &str) {
        for pick in gear {
            if pick.id == id {
                pick.taken = None;
            }
            clear(&mut pick.with, id);
        }
    }
    if let Some(id) = pick_at(&c.gear, place).map(|p| p.id.clone()) {
        clear(&mut c.gear, &id);
        edit_at(c, place, |p| p.taken = taken);
    }
}

/// Switches the item's WiFi.
pub fn switch_wifi(rules: &Rules, c: &mut Character, place: &Place, on: bool) {
    match place[..] {
        [i] => c.switch_wifi(rules, i, on),
        _ => edit_at(c, place, |p| p.offline = !on),
    }
}

pub fn remove(c: &mut Character, place: &Place) {
    if let Some((list, i)) = list_at(&mut c.gear, place) {
        list.remove(i);
    }
}

#[cfg(test)]
mod tests;
