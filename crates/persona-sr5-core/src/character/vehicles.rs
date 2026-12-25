use super::*;
use crate::rules::Vehicle;

const SENSOR_ARRAY: &str = "sensor-array";

impl GearPick {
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
        let added = self.with.iter().filter_map(|p| {
            let mount = p.gear(rules)?.weapon_mount?;
            Some(u32::from(mount.slots()) * u32::from(p.quantity))
        });
        Some((own.chain(added).sum(), vehicle.mounts_max().into()))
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

    /// The dice to drive, steer or fly it (Core p.199, GRW p.198); `None` like `dice_pool`.
    pub fn vehicle_pool<'a>(&'a self, rules: &'a Rules, vehicle: &Vehicle) -> Option<DicePool<'a>> {
        // Any of them may cover it then.
        if vehicle.specializations.is_empty() {
            return self.dice_pool(rules, &vehicle.skill, None);
        }
        self.attack_pool(rules, &vehicle.skill, None, &vehicle.specializations)
    }
}
