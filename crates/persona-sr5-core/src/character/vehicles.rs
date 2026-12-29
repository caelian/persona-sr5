use super::*;
use crate::rules::{Fits, Gear, PartKind, SkillCategory, Vehicle, WeaponSize};

/// What helps or hinders only on foot.
const ON_FOOT: [&str; 3] = [
    "condition/dodging",
    "condition/parrying-slow-projectiles",
    "condition/rooted",
];
const SENSOR_ARRAY: &str = "sensor/array";
const RIGGER_INTERFACE: &str = "vehicle-mod/rigger-interface";
const TARGETING: &str = "software/targeting-autosoft";
const MANUAL_OPERATION: &str = "vehicle-mod/manual-operation";

/// A part an item is sold with, which something goes into or which can be switched off.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FactoryPart<'a> {
    pub id: &'a str,
    pub rating: Option<u8>,
    pub model: Option<&'a str>,
}

impl Gear {
    pub fn factory_parts(&self) -> impl Iterator<Item = FactoryPart<'_>> {
        let mounts = self.vehicle.iter().flat_map(|v| &v.mounts);
        let mounts = mounts.map(|m| FactoryPart {
            id: m.id(),
            rating: None,
            model: None,
        });
        let targeting = self.targeting.map(|rating| FactoryPart {
            id: TARGETING,
            rating: Some(rating),
            // For a vehicle's own weapon; a firing platform's is for whatever it is on.
            model: self.vehicle.is_some().then_some(&*self.id),
        });
        mounts.chain(targeting)
    }
}

impl GearPick {
    /// What is built into it, first what is sold by itself too; once bought that is among its
    /// parts instead.
    pub fn built_in<'a>(&self, rules: &'a Rules) -> impl Iterator<Item = FactoryPart<'a>> {
        let gear = self.gear(rules);
        let sold = gear.filter(|_| self.with.iter().all(|p| !p.factory));
        let sold = sold.into_iter().flat_map(Gear::factory_parts);
        let included = gear.map_or(&[][..], |g| &g.includes);
        sold.chain(included.iter().map(|id| FactoryPart {
            id,
            rating: None,
            model: None,
        }))
    }

    pub fn vehicle<'a>(&self, rules: &'a Rules) -> Option<&'a Vehicle> {
        self.gear(rules)?.vehicle.as_ref()
    }

    /// The Sensor value of a vehicle: that of the best sensor array bought for it, which stands
    /// in for its own (ruling, user 2026-12-25).
    pub fn sensor(&self, rules: &Rules) -> Option<u8> {
        let own = self.vehicle(rules)?.sensor;
        let arrays = self.with.iter().filter(|p| p.id == SENSOR_ARRAY);
        Some(arrays.filter_map(|p| p.rating).max().unwrap_or(own))
    }

    /// The weapon mounts a vehicle has, a heavy one counted twice, and how many fit.
    pub fn weapon_mounts(&self, rules: &Rules) -> Option<(u32, u32)> {
        let vehicle = self.vehicle(rules)?;
        let own = vehicle.mounts.iter().map(|m| u32::from(m.slots()));
        let added = self.with.iter().filter(|p| !p.factory).filter_map(|p| {
            let mount = p.gear(rules)?.weapon_mount?;
            Some(u32::from(mount.slots()) * u32::from(p.quantity))
        });
        Some((own.chain(added).sum(), vehicle.mounts_max().into()))
    }

    /// Whether the parts it is sold with are those `gear`, the item it is, has.
    pub(super) fn has_factory_parts(&self, gear: &Gear) -> bool {
        let mut sold: Vec<_> = gear.factory_parts().map(|part| (part, 1)).collect();
        let has = self.with.iter().filter(|p| p.factory);
        let has = has.map(|p| {
            let (id, model) = (&*p.id, p.model.as_deref());
            let part = FactoryPart {
                id,
                rating: p.rating,
                model,
            };
            (part, p.quantity)
        });
        let mut has: Vec<_> = has.collect();
        sold.sort_unstable();
        has.sort_unstable();
        sold == has
    }

    /// How many weapons a weapon mount holds.
    pub fn armed_with(&self, rules: &Rules) -> u32 {
        let weapons = self.with.iter();
        let weapons = weapons.filter(|p| p.gear(rules).is_some_and(|g| g.size.is_some()));
        weapons.map(|p| u32::from(p.quantity)).sum()
    }

    /// Why `part` can't go into this part of the vehicle `outer`.
    pub fn refuses(&self, outer: &Gear, part: &Gear) -> Option<&'static str> {
        let vehicle = outer.vehicle.as_ref()?;
        if part.fits == Some(Fits::Kind(PartKind::ManualOperation)) {
            // Core p.461, GRW p.467.
            let drone = vehicle.is_drone().then_some(tr!("not for drones"));
            let built_in = self.factory && vehicle.manual_mounts;
            return drone.or(built_in.then_some(tr!("built in already")));
        }
        let too_large = |max: WeaponSize| part.size.is_some_and(|size| size > max);
        let refused = vehicle.mount_size.is_some_and(too_large);
        refused.then_some(tr!("too large for it"))
    }

    /// Whether someone can jump into it; drones always have the interface.
    pub(super) fn is_rigged(&self, rules: &Rules) -> bool {
        let built_in = self.gear(rules);
        built_in.is_some_and(|g| g.includes.iter().any(|id| id == RIGGER_INTERFACE))
            || self.with.iter().any(|p| p.id == RIGGER_INTERFACE)
    }

    /// Whether the weapon in this mount of `carrier` can be fired by hand.
    pub(super) fn is_manual(&self, rules: &Rules, carrier: &GearPick) -> bool {
        let sold = carrier.vehicle(rules).is_some_and(|v| v.manual_mounts);
        self.factory && sold || self.with.iter().any(|p| p.id == MANUAL_OPERATION)
    }
}

impl Character {
    pub fn vehicles<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = (&'a GearPick, &'a Vehicle)> {
        let picks = self.gear.iter();
        picks.filter_map(|p| Some((p, p.vehicle(rules)?)))
    }

    /// The vehicle that carries the weapon `pick` in the weapon mount `host`, or itself if it
    /// has weapons of its own.
    pub fn carrier<'a>(
        &'a self,
        rules: &Rules,
        pick: &'a GearPick,
        host: Option<&GearPick>,
    ) -> Option<&'a GearPick> {
        if pick.vehicle(rules).is_some() {
            return Some(pick);
        }
        let mount = host?;
        let mut vehicles = self.gear.iter().filter(|p| p.vehicle(rules).is_some());
        vehicles.find(|v| v.with.iter().any(|p| std::ptr::eq(p, mount)))
    }

    /// The weapons that the vehicle `carrier` has, with the mounts they are in.
    pub fn mounted_weapons<'a>(
        &'a self,
        rules: &'a Rules,
        carrier: &'a GearPick,
    ) -> impl Iterator<Item = (&'a GearPick, &'a Gear, Option<&'a GearPick>)> {
        self.weapons(rules).filter(move |(pick, _, host)| {
            let on = self.carrier(rules, pick, *host);
            on.is_some_and(|v| std::ptr::eq(v, carrier))
        })
    }

    /// The driver's dice when the vehicle is attacked (Core p.205, GRW p.204). Its Handling limits
    /// them, not only against ramming (ruling, user 2026-12-29), so what changes that is there too.
    pub fn driver_defense<'a>(&'a self, rules: &'a Rules, vehicle: &GearPick) -> DicePool<'a> {
        let mut pool = self.test_pool(rules, Test::Defense);
        let driving = |target: &PoolTarget, _| {
            let all = matches!(target, PoolTarget::Category(SkillCategory::Vehicle));
            all.then_some(Scope::All)
        };
        let limits = self.pool(rules, Vec::new(), driving).bonuses.into_iter();
        pool.bonuses
            .extend(limits.filter(|b| b.kind == BonusKind::Limit));
        pool.bonuses
            .retain(|b| b.when.is_none_or(|w| !ON_FOOT.contains(&w)));
        if !vehicle.is_rigged(rules) {
            pool.leave_out_jumping_in();
        }
        self.with_other_limit(rules, pool)
    }

    /// The dice evasive driving adds to that (Core p.205, GRW p.204).
    pub fn evasive_driving(&self, rules: &Rules) -> u8 {
        self.attribute(rules, Attribute::Intuition)
    }

    /// The dice to drive, steer or fly it (Core p.199, GRW p.198); `None` like `dice_pool`.
    pub fn vehicle_pool<'a>(&'a self, rules: &'a Rules, pick: &GearPick) -> Option<DicePool<'a>> {
        let vehicle = pick.vehicle(rules)?;
        let (skill, special) = (&vehicle.skill, &vehicle.specializations);
        // Any of them may cover it then.
        let pool = match special.is_empty() {
            true => self.dice_pool(rules, skill, None),
            false => self.attack_pool(rules, skill, None, special),
        };
        let mut pool = pool?;
        if !pick.is_rigged(rules) {
            pool.leave_out_jumping_in();
        }
        Some(self.with_other_limit(rules, pool))
    }
}
