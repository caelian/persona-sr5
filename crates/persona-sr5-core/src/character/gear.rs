use super::check::power_problems;
use super::limbs::CUSTOMIZING_COST;
use super::*;
use crate::language::grouped;
use crate::rules::{Aim, Fits, Gear, GearCategory, GearChoice, Legality, Mount, PartKind, Weapon};

/// The highest availability that Restricted Gear allows at creation (RF p.149, SL-DE p.128).
const RESTRICTED_GEAR_MAX: u32 = 24;

/// An item's availability; the number is 0 for goods sold freely.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Availability {
    pub number: u32,
    pub legality: Option<Legality>,
}

const FAKE_SIN: &str = "identity/fake-sin";

/// An item and what it is part of.
pub(super) type Hosted<'a> = (&'a GearPick, Option<&'a GearPick>);

impl GearPick {
    pub fn gear<'a>(&self, rules: &'a Rules) -> Option<&'a Gear> {
        rules.gear.by_id(&self.id)
    }

    /// Whether it can be found out and burned.
    pub fn is_fake_sin(&self) -> bool {
        self.id == FAKE_SIN
    }

    /// The skill it is for.
    pub(super) fn named_skill<'a>(&self, rules: &'a Rules) -> Option<&'a Skill> {
        let id = self.skill.as_ref()?;
        rules.skills.by_id(id)
    }

    /// Whether it needs a `detail`: a name, or what a specific skill is for.
    pub fn names_detail(&self, rules: &Rules) -> bool {
        let gear = self.gear(rules);
        // A tool kit is for the whole skill.
        gear.is_some_and(|g| match g.choice {
            Some(
                GearChoice::Detail
                | GearChoice::Knowledge
                | GearChoice::Language
                | GearChoice::Spell(_),
            ) => true,
            Some(GearChoice::PhysicalSkill | GearChoice::MundaneSkill) => {
                self.named_skill(rules).is_some_and(|s| s.specific)
            }
            Some(
                GearChoice::Skill
                | GearChoice::SpellCategory
                | GearChoice::Spirit
                | GearChoice::Power
                | GearChoice::Vehicle
                | GearChoice::MountedWeapon,
            )
            | None => false,
        })
    }

    /// How many there are, each in a pack counted; as a part, in one of its host.
    pub fn amount(&self, rules: &Rules) -> u32 {
        let pack = self.gear(rules).map_or(1, |g| g.pack);
        u32::from(self.quantity) * u32::from(pack)
    }

    /// The pick with the grade of the implant it is part of.
    pub fn in_grade(&self, grade: Grade) -> GearPick {
        GearPick {
            grade,
            ..self.clone()
        }
    }

    /// Its grade; what is no implant has none, also as part of one.
    fn own_grade(&self, rules: &Rules) -> Grade {
        let implant = self.gear(rules).is_some_and(Gear::is_implant);
        if implant { self.grade } else { Grade::Standard }
    }

    /// Nuyen for all of them, parts included; unknown items cost nothing.
    pub fn cost(&self, rules: &Rules) -> u32 {
        self.cost_in(rules, None)
    }

    /// The same as a part of `host`.
    pub fn cost_in(&self, rules: &Rules, host: Option<&GearPick>) -> u32 {
        let doses = host.map_or(1, |h| self.doses_in(rules, h));
        let own = self.own_cost(rules, host);
        let parts = self.with.iter().map(|p| p.in_grade(self.grade));
        total(parts.map(|p| p.cost_in(rules, Some(self))))
            .saturating_add(own)
            .saturating_mul(self.quantity.into())
            .saturating_mul(doses)
    }

    /// Nuyen for one of them without its parts.
    fn own_cost(&self, rules: &Rules, host: Option<&GearPick>) -> u32 {
        let listed = |p: &GearPick| p.gear(rules).map_or(0, |g| g.cost_at(p.rating));
        let host = host.filter(|_| self.gear(rules).is_some_and(|g| g.host_priced));
        let listed_here = || listed(self).saturating_add(host.map_or(0, listed));
        let own = match self.factory {
            true => 0,
            false => self.price.unwrap_or_else(listed_here),
        };
        let own = own.saturating_add(self.customizing(rules) * CUSTOMIZING_COST);
        self.own_grade(rules).price(own)
    }

    /// The item's own availability and what its parts add to it.
    pub fn availability(&self, rules: &Rules) -> Availability {
        let own = |pick: &GearPick| {
            let gear = pick.gear(rules).filter(|_| !pick.factory);
            Availability {
                number: pick
                    .own_grade(rules)
                    .avail(gear.map_or(0, |g| g.avail_at(pick.rating)) + pick.customizing(rules)),
                legality: gear.and_then(|g| g.legality),
            }
        };
        let adding = self.with.iter().filter(|p| self.counts_avail_of(rules, p));
        adding.map(own).fold(own(self), |sum, part| Availability {
            number: sum.number + part.number,
            legality: sum.legality.max(part.legality),
        })
    }

    /// Whether the availability of its part adds to its own.
    fn counts_avail_of(&self, rules: &Rules, part: &GearPick) -> bool {
        let with_dose = self.gear(rules).is_some_and(|g| g.dose_avail);
        let part = part.gear(rules);
        part.is_some_and(|g| g.adds_avail || with_dose && g.is_substance())
    }

    /// How many items of an availability above `max` it is, with its parts. A part that adds to
    /// it is no item of its own.
    fn items_above(&self, rules: &Rules, max: u32) -> u32 {
        let above = self.availability(rules).number > max;
        let parts = self.with.iter();
        let parts = parts.filter(|p| !(above && self.counts_avail_of(rules, p)));
        let parts = parts.map(|p| p.in_grade(self.grade).items_above(rules, max));
        parts.sum::<u32>() + if above { self.quantity.into() } else { 0 }
    }

    /// Whether it is or has a restricted or forbidden implant, or such a part in one.
    pub(super) fn has_illegal_implant(&self, rules: &Rules, implanted: bool) -> bool {
        let implanted = implanted || self.gear(rules).is_some_and(Gear::is_implant);
        implanted && self.availability(rules).legality.is_some()
            || self
                .with
                .iter()
                .any(|p| p.has_illegal_implant(rules, implanted))
    }

    /// The Capacity its parts use.
    pub fn capacity_used(&self, rules: &Rules) -> u32 {
        self.with.iter().map(|p| p.slots(rules)).sum()
    }

    /// The Capacity it takes up in its host. Its parts need theirs there as well when it has
    /// none itself, e.g. the accessories of a cybergun (Core p.458, GRW p.464).
    fn slots(&self, rules: &Rules) -> u32 {
        self.gear(rules).map_or(0, |gear| {
            let parts = match gear.capacity {
                Some(_) => 0,
                None => self.capacity_used(rules),
            };
            gear.slots_at(self.rating) + parts
        })
    }

    /// Whether its accessories leave a mount for another one.
    pub fn has_mount_for(&self, rules: &Rules, accessory: &Gear) -> bool {
        if accessory.goes_on().is_empty() {
            return true;
        }
        let free = self.gear(rules).map_or(&[][..], |g| &g.mounts);
        let mut on: Vec<_> = self.mounted(rules).map(|(_, mounts)| mounts).collect();
        on.push(accessory.goes_on());
        assign_mounts(free, &on).is_some()
    }

    /// Its mounts, each with the accessory on it; `None` when it has more than fit.
    pub fn mounts<'a>(&'a self, rules: &'a Rules) -> Option<Vec<(Mount, Option<&'a Self>)>> {
        let free = self.gear(rules).map_or(&[][..], |g| &g.mounts);
        let (parts, needs): (Vec<_>, Vec<_>) = self.mounted(rules).unzip();
        let taken = assign_mounts(free, &needs)?;
        let on = |mount| taken.iter().position(|m| *m == mount).map(|i| parts[i]);
        Some(free.iter().map(|mount| (*mount, on(*mount))).collect())
    }

    /// Each accessory on it with the mounts it can use. Built-in ones need none.
    fn mounted<'a>(&'a self, rules: &'a Rules) -> impl Iterator<Item = (&'a Self, &'a [Mount])> {
        let on = self.with.iter().flat_map(|p| {
            let mounts = p.gear(rules).map_or(&[][..], Gear::goes_on);
            std::iter::repeat_n((p, mounts), p.quantity.into())
        });
        on.filter(|(_, mounts)| !mounts.is_empty())
    }

    /// The best smartgun system or laser sight it has, built in or added.
    pub(super) fn aim(&self, rules: &Rules, smartgun: bool) -> Option<(&GearPick, Aim)> {
        let picks = std::iter::once(self).chain(&self.with);
        let aims = picks.filter_map(|p| Some((p, p.gear(rules)?.aim?)));
        // Of two alike the one with its WiFi on.
        aims.filter(|(_, aim)| aim.smartgun == smartgun)
            .max_by_key(|(p, aim)| (aim.accuracy, !p.offline))
    }

    /// The Recoil Compensation of it and its accessories without and with what has to be
    /// deployed, like the weapon tables print it.
    pub(super) fn recoil(&self, rules: &Rules, weapon: &Weapon) -> [u32; 2] {
        let [mut plain, mut full] = weapon.recoil.map(u32::from);
        // It stands on one support at a time: what is added replaces a built-in tripod.
        let built_in = self.gear(rules).map_or(&[][..], |g| &g.includes);
        let supports = rules.gear.iter().filter(|g| g.mounts == [Mount::Under]);
        let supports = supports.filter(|g| built_in.contains(&g.id));
        let support = supports.map(|g| g.recoil_at(None)).max().unwrap_or(0);
        for part in &self.with {
            let Some(gear) = part.gear(rules) else {
                continue;
            };
            let recoil = gear.recoil_at(part.rating);
            full += match gear.mounts[..] {
                [Mount::Under] => recoil.saturating_sub(support),
                _ => recoil,
            };
            // A gas-vent system is always at work.
            if gear.mounts == [Mount::Barrel] {
                plain += recoil;
            }
        }
        [plain, full]
    }

    /// The highest Armor Rating of it and the parts worn with it.
    fn armor(&self, rules: &Rules) -> Option<u8> {
        let own = self.gear(rules).and_then(|g| g.armor);
        self.with.iter().map(|p| p.armor(rules)).fold(own, Ord::max)
    }

    /// The pick and its parts, at every depth, without what is taken off, foci that are not
    /// bonded and sensors, which see and hear for themselves; each with what it is part of.
    fn worn<'a>(&'a self, rules: &Rules, host: Option<&'a GearPick>) -> Vec<Hosted<'a>> {
        let sensor = self.gear(rules).is_some_and(Gear::is_sensor);
        if self.stowed || sensor || self.is_dormant(rules) {
            return Vec::new();
        }
        let parts = self.with.iter().flat_map(|p| p.worn(rules, Some(self)));
        std::iter::once((self, host)).chain(parts).collect()
    }

    /// The pick and its parts, at every depth.
    pub fn all(&self) -> Vec<&GearPick> {
        self.hosted(None).into_iter().map(|(p, _)| p).collect()
    }

    /// The same, each with what it is part of.
    pub(super) fn hosted<'a>(&'a self, host: Option<&'a GearPick>) -> Vec<Hosted<'a>> {
        let parts = self.with.iter().flat_map(|p| p.hosted(Some(self)));
        std::iter::once((self, host)).chain(parts).collect()
    }

    /// Why the item can't hold its power like this.
    fn power_in_problems(&self, rules: &Rules, gear: &Gear) -> Vec<String> {
        let pick = match (gear.choice, &self.power) {
            (Some(GearChoice::Power), None) => return vec![tr!("needs a power").to_owned()],
            (Some(GearChoice::Power), Some(pick)) => pick,
            (_, None) => return Vec::new(),
            (_, Some(_)) => return vec![tr!("takes no power").to_owned()],
        };
        let name = tr!("power `{id}`", id = pick.id);
        let Some(power) = pick.power(rules) else {
            return vec![tr!("unknown {name}", name)];
        };
        let mut problems = power_problems(rules, power, pick);
        if pick.mentor || pick.way {
            problems.push(tr!("costs no Power Points in a focus").to_owned());
        }
        let mut problems: Vec<_> = problems.iter().map(|p| format!("{name}: {p}")).collect();
        if let Some(force) = focus_force(rules, pick).filter(|n| Some(*n) != self.rating) {
            problems.push(tr!("needs Force {force} for its power", force));
        }
        problems
    }

    /// Malformed picks in it; `host` is what it is part of.
    pub(super) fn problems(&self, rules: &Rules, host: Option<&Gear>) -> Vec<Problem> {
        let Some(gear) = self.gear(rules) else {
            return vec![Problem {
                area: Area::Item(self.id.clone()),
                text: tr!("unknown gear `{id}`", id = self.id),
            }];
        };
        let mut problems = Vec::new();
        match (gear.ratings, self.rating) {
            (None, None) => {}
            (None, Some(_)) => problems.push(tr!("takes no rating").to_owned()),
            (Some([min, max]), rating) => {
                if rating.is_none_or(|r| r < min || r > max) {
                    problems.push(tr!("needs a rating from {min} to {max}", min, max));
                }
            }
        }
        if self.quantity == 0 {
            problems.push(tr!("needs a quantity").to_owned());
        }
        match (&self.skill, self.named_skill(rules)) {
            (Some(_), _) if !gear.names_skill() => problems.push(tr!("takes no skill").to_owned()),
            (Some(id), None) => problems.push(tr!("unknown skill `{id}`", id)),
            (Some(id), Some(skill)) if !gear.allows_skill(skill) => {
                problems.push(tr!("not for the skill `{id}`", id));
            }
            (None, _) if gear.names_skill() => problems.push(tr!("needs a skill").to_owned()),
            _ => {}
        }
        match self.class {
            Some(_) if gear.classes.is_empty() => problems.push(tr!("takes no class").to_owned()),
            None if !gear.classes.is_empty() => problems.push(tr!("needs a class").to_owned()),
            Some(class) if !gear.classes.contains(&class) => {
                problems.push(tr!(
                    "not made for {class}",
                    class = in_sentence(class.title())
                ));
            }
            _ => {}
        }
        let detail = self.names_detail(rules);
        let named = self.detail.as_ref().map(|d| !d.stored().trim().is_empty());
        if let Some(id) = unknown_detail(&self.listed_details(rules), self.detail.as_ref()) {
            problems.push(tr!("unknown detail `{id}`", id));
        }
        match named {
            Some(_) if !detail && gear.exotic_skill(rules).is_none() => {
                problems.push(tr!("takes no detail").to_owned())
            }
            None | Some(false) if detail => problems.push(tr!("needs a detail").to_owned()),
            _ => {}
        }
        match (gear.choice, self.spells) {
            (Some(GearChoice::SpellCategory), None) => {
                problems.push(tr!("needs a spell category").to_owned());
            }
            (Some(GearChoice::SpellCategory), Some(_)) | (_, None) => {}
            (_, Some(_)) => problems.push(tr!("takes no spell category").to_owned()),
        }
        match (gear.choice, &self.spirit) {
            (Some(GearChoice::Spirit), None) => {
                problems.push(tr!("needs a spirit type").to_owned())
            }
            (Some(GearChoice::Spirit), Some(id)) => {
                if !rules.spirits.iter().any(|s| s.id == *id) {
                    problems.push(tr!("unknown spirit type `{id}`", id));
                }
            }
            (_, None) => {}
            (_, Some(_)) => problems.push(tr!("takes no spirit type").to_owned()),
        }
        problems.extend(self.model_problems(rules, gear, host));
        problems.extend(self.power_in_problems(rules, gear));
        if self.bonded && !gear.is_focus() {
            problems.push(tr!("is no focus to bond").to_owned());
        }
        match (gear.max_cost, self.price) {
            (_, None) => {}
            (None, Some(_)) => problems.push(tr!("takes no price").to_owned()),
            (Some(max), Some(price)) => {
                let min = gear.cost_at(self.rating);
                if !(min..=max).contains(&price) {
                    problems.push(tr!(
                        "needs a price from {min} to {max}",
                        min = grouped(min),
                        max = grouped(max)
                    ));
                }
            }
        }
        if self.grade != Grade::Standard && !(gear.is_implant() && host.is_none()) {
            problems.push(tr!("takes no grade").to_owned());
        }
        if let Some(kind) = gear.around {
            let parts = self.with.iter().filter(|p| {
                let part = p.gear(rules);
                part.is_some_and(|g| g.fits == Some(Fits::Kind(kind)))
            });
            if parts.map(|p| u32::from(p.quantity)).sum::<u32>() != 1 {
                problems.push(tr!(
                    "needs one {part}",
                    part = match kind {
                        PartKind::Commlink => tr!("commlink").to_owned(),
                        PartKind::Cyberdeck => tr!("cyberdeck").to_owned(),
                        // Nothing is built around another kind yet.
                        kind => format!("{kind:?}"),
                    }
                ));
            }
        }
        problems.extend(self.limb_problems(gear));
        if self.hand.is_some_and(|h| !gear.grips(host).contains(&h)) {
            problems.push(tr!("is not held like that").to_owned());
        }
        for loaded in &self.loaded {
            if !gear.weapons.iter().any(|w| loaded.fits(rules, w)) {
                problems.push(tr!("does not fire `{id}`", id = loaded.id));
            }
        }
        for (i, part) in self.with.iter().enumerate() {
            let twice = part.quantity > 1 || self.with[..i].iter().any(|p| p.id == part.id);
            if twice && part.gear(rules).is_some_and(Gear::goes_in_once) {
                problems.push(tr!("only one `{id}` goes in", id = part.id));
            }
            // An implant brings the sim module of the commlink in it.
            let others = self.with.iter().enumerate().filter(|(j, _)| *j != i);
            let others = others.filter_map(|(_, p)| p.gear(rules));
            let mut around = others.chain([gear]).chain(host);
            if around.any(|g| g.has_built_in(rules, &part.id)) {
                problems.push(tr!("`{id}` is built in already", id = part.id));
            }
            let outer = host.zip(part.gear(rules));
            if let Some(why) = outer.and_then(|(host, part)| self.refuses(host, part)) {
                problems.push(tr!("`{id}` is {why}", id = part.id, why));
            }
        }
        if self.stowed && !gear.has_switch() {
            problems.push(tr!("is not worn").to_owned());
        }
        if self.burned && !self.is_fake_sin() {
            problems.push(tr!("is no fake SIN that can be burned").to_owned());
        }
        if self.dead && !gear.needs_upkeep() {
            problems.push(tr!("is nothing that can starve").to_owned());
        }
        if let Some(phase) = self.taken {
            match &gear.drug {
                None => problems.push(tr!("is no drug to take").to_owned()),
                Some(drug) if phase == DrugPhase::Afterwards && !drug.has_aftermath() => {
                    problems.push(tr!("does nothing afterwards").to_owned());
                }
                Some(_) => {}
            }
        }
        if self.offline && !gear.has_wifi_switch() {
            problems.push(tr!("has no WiFi to switch off").to_owned());
        }
        if let Some(capacity) = gear.capacity_at(self.rating) {
            let used = self.capacity_used(rules);
            if used > capacity {
                problems.push(tr!(
                    "parts need {used} Capacity, {capacity} available",
                    used,
                    capacity
                ));
            }
        }
        if self.mounts(rules).is_none() {
            problems.push(tr!("more accessories than mounts").to_owned());
        }
        if let Some((used, max)) = self.weapon_mounts(rules).filter(|(used, max)| used > max) {
            problems.push(tr!("has {used} weapon mounts, {max} fit", used, max));
        }
        if gear.weapon_mount.is_some() && self.armed_with(rules) > 1 {
            problems.push(tr!("holds more than one weapon").to_owned());
        }
        // What comes with a quality is compared with that.
        let granted = self.factory && host.is_none();
        if !granted && !self.has_factory_parts(gear) {
            problems.push(tr!("has other built-in parts than it is sold with").to_owned());
        }
        // What is no device any more, without its electronic parts, is just nobody's slave.
        if self.slaved && host.is_some() {
            problems.push(tr!("is a part, which is no slave by itself").to_owned());
        }
        if self.chosen && !(gear.is_console() && host.is_none()) {
            problems.push(tr!("is no rigger console to choose").to_owned());
        }
        problems.extend(self.matrix_problems(gear));
        problems.extend(self.modification_problems(gear));
        problems.extend(self.dose_problems(rules));
        // What a part needs beside it is a problem of the item both are in.
        for part in &self.with {
            let part_gear = part.gear(rules);
            if part_gear.is_some_and(|g| g.host_rated) && part.rating != self.rating {
                problems.push(tr!("`{id}` is not at its rating", id = part.id));
            }
            let needs = part_gear.and_then(|g| g.needs.as_ref());
            if let Some(id) = needs.filter(|id| self.with.iter().all(|p| p.id != **id)) {
                problems.push(tr!("`{id}` needs `{other}`", id = part.id, other = id));
            }
        }
        match host {
            None if !gear.sold_alone() => problems.push(tr!("is only sold as a part").to_owned()),
            Some(host) if !gear.goes_into(host) => {
                problems.push(tr!("does not go into `{id}`", id = host.id));
            }
            Some(host) if !host.takes_rating(gear, self.rating) => {
                problems.push(tr!("rating too high for `{id}`", id = host.id));
            }
            _ => {}
        }
        let own = problems.into_iter().map(|p| Problem::of_item(&self.id, p));
        let parts = self.with.iter().flat_map(|p| p.problems(rules, Some(gear)));
        own.chain(parts).collect()
    }
}

/// One of the `free` mounts for each accessory, `None` when they don't all find one.
fn assign_mounts(free: &[Mount], accessories: &[&[Mount]]) -> Option<Vec<Mount>> {
    let Some((mounts, rest)) = accessories.split_first() else {
        return Some(Vec::new());
    };
    let mut fitting = free.iter().filter(|m| mounts.contains(m));
    fitting.find_map(|mount| {
        let left: Vec<_> = free.iter().copied().filter(|m| m != mount).collect();
        let others = assign_mounts(&left, rest)?;
        Some(std::iter::once(*mount).chain(others).collect())
    })
}

pub(super) fn total(costs: impl Iterator<Item = u32>) -> u32 {
    costs.fold(0, u32::saturating_add)
}

/// The armor the character has on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WornArmor {
    /// The highest Armor Rating worn.
    pub rating: u8,
    /// Of all accessories together.
    pub accessories: u8,
    /// The part of `accessories` that counts: at most Strength.
    pub bonus: u8,
    /// Off Agility and Reaction, for accessories above Strength.
    pub penalty: u8,
}

impl Character {
    /// Core p.169, GRW p.171-172.
    pub fn worn_armor(&self, rules: &Rules) -> WornArmor {
        let worn = self.worn_gear(rules);
        let gear = || worn.iter().filter_map(|(p, _)| p.gear(rules));
        let accessories = gear().filter_map(|g| g.armor_bonus);
        let accessories = accessories.fold(0, u8::saturating_add);
        let strength = self.attribute(rules, Attribute::Strength);
        WornArmor {
            rating: gear().filter_map(|g| g.armor).max().unwrap_or(0),
            accessories,
            bonus: accessories.min(strength),
            penalty: accessories.saturating_sub(strength) / 2,
        }
    }

    /// The gear that counts as worn, parts included: of several layers of armor only
    /// the best one does.
    // shortcut: a dracoform wears nothing, add armor tailored for it (+10% cost, HS p.166) once asked for.
    pub(super) fn worn_gear(&self, rules: &Rules) -> Vec<Hosted<'_>> {
        if self.shifted {
            return Vec::new();
        }
        // A camera with enhancements in a pocket does nothing for the character.
        let wearable = |p: &&GearPick| {
            p.gear(rules)
                .is_some_and(|g| g.has_switch() || g.is_implant())
                || p.with.iter().any(|part| part.bonded)
        };
        let on = self.gear.iter().filter(|p| !p.stowed && !p.dead);
        let on = on.filter(wearable).map(|p| (p, p.armor(rules)));
        let on: Vec<_> = on.collect();
        let armor = on.iter().filter(|(_, armor)| armor.is_some());
        let best = armor.max_by_key(|(_, armor)| armor).map(|(p, _)| *p);
        on.into_iter()
            .filter(|(p, armor)| armor.is_none() || best.is_some_and(|b| std::ptr::eq(b, *p)))
            .flat_map(|(p, _)| p.worn(rules, None))
            .filter(|(p, _)| {
                // A program works for the persona, see `MatrixPersona`.
                p.gear(rules).is_some_and(|g| {
                    !g.is_program() && (!g.both_legs || self.jacks_count(rules, p))
                })
            })
            .collect()
    }

    /// Nuyen the character pays for it, as a part of `host` if given: what is made to fit an
    /// unusual body costs more, and so does a vehicle for someone who can't use the pedals.
    pub fn cost_of(&self, rules: &Rules, pick: &GearPick, host: Option<&GearPick>) -> u32 {
        let cost = pick.cost_in(rules, host);
        let Some(gear) = pick.gear(rules).filter(|_| host.is_none()) else {
            return cost;
        };
        let driven = gear.vehicle.as_ref().is_some_and(|v| !v.is_drone());
        let fitted = match gear.category {
            GearCategory::Clothing | GearCategory::Armor => Stat::ClothingCost,
            _ if driven && !pick.is_rigged(rules) => Stat::VehicleCost,
            _ => return cost,
        };
        let percent = self.stat_bonus(rules, fitted).max(0) as u32;
        let more = pick
            .own_cost(rules, None)
            .saturating_mul(percent)
            .div_ceil(100);
        cost.saturating_add(more.saturating_mul(pick.quantity.into()))
    }

    /// What gear, lifestyles, schooling and the dues of magical groups cost; in play what was
    /// paid or lost since creation.
    pub fn nuyen_spent(&self, rules: &Rules) -> u32 {
        if let Some(career) = &self.career {
            return career.nuyen_spent(rules);
        }
        let gear = total(self.gear.iter().map(|p| self.cost_of(rules, p, None)));
        let upkeep = total(self.upkeep(rules).iter().map(|(_, cost)| *cost));
        let schooling = total(self.initiations().iter().map(|i| i.nuyen(rules)));
        gear.saturating_add(self.lifestyle_nuyen(rules))
            .saturating_add(upkeep)
            .saturating_add(schooling)
            .saturating_add(self.group_dues(rules))
    }

    /// All gear, parts included, with its places; parts come before what they are in.
    pub(super) fn placed_gear(&self) -> Vec<(Vec<usize>, &GearPick)> {
        fn add<'a>(
            gear: &'a [GearPick],
            within: &[usize],
            found: &mut Vec<(Vec<usize>, &'a GearPick)>,
        ) {
            for (i, pick) in gear.iter().enumerate() {
                let place = [within, &[i]].concat();
                add(&pick.with, &place, found);
                found.push((place, pick));
            }
        }
        let mut found = Vec::new();
        add(&self.gear, &[], &mut found);
        found
    }

    /// Whether the implant is in the body and switched on.
    pub fn in_use(&self, pick: &GearPick) -> bool {
        // Implants are inert in dracoform (HS p.164).
        !self.shifted && !pick.stowed
    }

    /// Highest availability and Device Rating at creation.
    pub fn gear_limits(&self, rules: &Rules) -> (u32, u8) {
        let point_buy = &rules.point_buy;
        self.level_rules(rules).map_or(
            (point_buy.availability_max, point_buy.device_rating_max),
            |l| (l.availability_max, l.device_rating_max),
        )
    }

    /// Whether Restricted Gear covers all items above the usual availability `max`.
    fn has_restricted_gear(&self, rules: &Rules, max: u32) -> bool {
        let above = self.gear.iter().map(|p| p.items_above(rules, max));
        above.sum::<u32>() <= self.stat_bonus(rules, Stat::RestrictedGear).max(0) as u32
    }

    /// How the item, without its parts' own problems, is beyond the creation limits; in play
    /// there are none. The character has the item already.
    pub fn gear_excess(&self, rules: &Rules, pick: &GearPick) -> Option<String> {
        if self.career.is_some() {
            return None;
        }
        let (avail_max, device_max) = self.gear_limits(rules);
        let avail = pick.availability(rules).number;
        let device = pick
            .gear(rules)
            .and_then(|g| g.device_rating_at(pick.rating))
            .unwrap_or(0);
        let rating_max = rules.creation.gear_rating_max;
        if let Some(rating) = pick.rating.filter(|n| *n > rating_max) {
            Some(tr!(
                "Rating {rating}, at most {max}",
                rating,
                max = rating_max
            ))
        } else if avail > avail_max
            && !(avail <= RESTRICTED_GEAR_MAX && self.has_restricted_gear(rules, avail_max))
        {
            Some(tr!(
                "availability {avail}, at most {max}",
                avail,
                max = avail_max
            ))
        } else if device > device_max {
            Some(tr!(
                "Device Rating {device}, at most {max}",
                device,
                max = device_max
            ))
        } else {
            None
        }
    }

    /// Turns enough Karma into nuyen to pay for the gear, within the limit; for a
    /// character that loses its Resources.
    pub(crate) fn pay_gear_with_karma(&mut self, rules: &Rules) {
        let needed = self
            .nuyen_spent(rules)
            .div_ceil(rules.creation.nuyen_per_karma)
            .min(self.gear_karma_max(rules).into());
        self.gear_karma = self.gear_karma.max(needed as u8);
    }

    pub(super) fn gear_report(&self, rules: &Rules, report: &mut CreationReport) {
        let graded = |item: &GearPick| -> Vec<GearPick> {
            let picks = item.all().into_iter();
            picks.map(|p| p.in_grade(item.grade)).collect()
        };
        let creating = self.career.is_none();
        for pick in self.gear.iter().flat_map(graded) {
            if let Some(excess) = self.gear_excess(rules, &pick) {
                report.errors.push(Problem::of_item(&pick.id, excess));
            }
        }
        self.modifications_report(rules, report);
        self.foci_report(rules, report);
        self.implant_report(rules, report);
        self.limb_report(rules, report);
        self.skillsoft_report(rules, report);
        self.autosoft_report(rules, report);
        self.program_report(rules, report);
        self.network_report(rules, report);
        self.money_report(rules, &mut report.errors);
        let (spent, budget) = (self.nuyen_spent(rules), self.nuyen(rules));
        let carry = rules.creation.nuyen_carry_over_max;
        if spent > budget {
            let problem = tr!(
                "gear: {spent} nuyen spent, {budget} available",
                spent = grouped(spent),
                budget = grouped(budget)
            );
            report.errors.add(Area::Gear, problem);
        } else if creating && budget - spent > carry {
            let left = budget - spent;
            let problem = tr!(
                "gear: {left} nuyen unspent, only {carry} carry over",
                left = grouped(left),
                carry = grouped(carry)
            );
            report.warnings.add(Area::Gear, problem);
        }
    }
}
