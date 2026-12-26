use super::*;
use crate::rules::{Damage, Gear, Toxin, ToxinDamage};

/// A toxin as the character uses it.
#[derive(Debug, Clone, Copy)]
pub struct ToxinValues<'a> {
    pub gear: &'a Gear,
    pub toxin: &'a Toxin,
    /// With what the character adds.
    pub power: u8,
}

impl ToxinValues<'_> {
    /// Its Power is the Damage Value (Core p.408, GRW p.410).
    pub fn damage(&self) -> Option<Damage> {
        Some(Damage {
            value: self.power,
            plus: None,
            stun: self.toxin.damage? == ToxinDamage::Stun,
            either: false,
            special: None,
        })
    }
}

impl GearPick {
    /// The dose of a substance in it.
    pub fn dose(&self, rules: &Rules) -> Option<&GearPick> {
        let mut parts = self.with.iter();
        parts.find(|p| p.gear(rules).is_some_and(Gear::is_substance))
    }

    /// How many doses fill the `host`: one for each in a pack. 1 for anything else.
    pub fn doses_in(&self, rules: &Rules, host: &GearPick) -> u32 {
        let substance = self.gear(rules).is_some_and(Gear::is_substance);
        let host = host.gear(rules).filter(|_| substance);
        host.map_or(1, |g| g.pack.into())
    }

    pub(super) fn dose_problems(&self, rules: &Rules) -> Vec<String> {
        let parts = self.with.iter();
        let doses = parts.filter(|p| p.gear(rules).is_some_and(Gear::is_substance));
        let doses: u32 = doses.map(|p| u32::from(p.quantity)).sum();
        let problem = (doses > 1).then(|| tr!("holds only one dose each").to_owned());
        problem.into_iter().collect()
    }
}

impl Character {
    /// Of the toxin the item is or holds.
    pub fn toxin<'a>(&self, rules: &'a Rules, pick: &GearPick) -> Option<ToxinValues<'a>> {
        let picks = std::iter::once(pick).chain(pick.dose(rules));
        let gear = picks.filter_map(|p| p.gear(rules));
        let (gear, toxin) = gear.filter_map(|g| Some((g, g.toxin.as_ref()?))).next()?;
        let power = i32::from(toxin.power) + self.stat_bonus(rules, Stat::ToxinPower);
        Some(ToxinValues {
            gear,
            toxin,
            power: power.clamp(0, 255) as u8,
        })
    }
}
