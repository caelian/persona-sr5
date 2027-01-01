use super::*;
use crate::rules::{Gear, Weapon};

/// What the Special Modifications quality improves about one weapon (BtB p.161, SH p.167).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum WeaponModification {
    Damage,
    ArmorPenetration,
    Accuracy,
    RecoilCompensation,
    /// Half of the original capacity more.
    Ammunition,
    Concealability,
    Reach,
}

impl WeaponModification {
    pub const ALL: [WeaponModification; 7] = [
        WeaponModification::Damage,
        WeaponModification::ArmorPenetration,
        WeaponModification::Accuracy,
        WeaponModification::RecoilCompensation,
        WeaponModification::Ammunition,
        WeaponModification::Concealability,
        WeaponModification::Reach,
    ];

    fn name(self) -> &'static str {
        match self {
            WeaponModification::Damage => tr!("Damage"),
            WeaponModification::ArmorPenetration => tr!("Armor penetration"),
            WeaponModification::Accuracy => tr!("Accuracy"),
            WeaponModification::RecoilCompensation => tr!("Recoil compensation"),
            WeaponModification::Ammunition => tr!("Ammunition"),
            WeaponModification::Concealability => tr!("Concealability"),
            WeaponModification::Reach => tr!("Reach"),
        }
    }

    /// Each level of the quality is worth one for the damage or two of the others.
    pub fn points(self) -> u16 {
        match self {
            WeaponModification::Damage => 2,
            _ => 1,
        }
    }

    /// Whether it improves something a weapon used like this has: they add nothing new.
    fn suits(self, weapon: &Weapon) -> bool {
        let thrown_or_fired = weapon.range.is_some() || !weapon.modes.is_empty();
        match self {
            WeaponModification::Damage | WeaponModification::ArmorPenetration => {
                weapon.damage.is_some()
            }
            WeaponModification::Accuracy => weapon.accuracy.is_some(),
            WeaponModification::RecoilCompensation => !weapon.modes.is_empty(),
            WeaponModification::Ammunition => !weapon.ammo.is_empty(),
            WeaponModification::Concealability => true,
            WeaponModification::Reach => !thrown_or_fired,
        }
    }

    /// Whether the item is a weapon with something to improve like this.
    pub fn goes_on(self, gear: &Gear) -> bool {
        let used = |w: &Weapon| w.accuracy.is_some() && self.suits(w);
        gear.vehicle.is_none() && gear.weapons.iter().any(used)
    }
}

impl GearPick {
    /// How often it has the modification.
    fn modified(&self, what: WeaponModification) -> u8 {
        self.modifications.iter().filter(|m| **m == what).count() as u8
    }

    pub fn modification_points(&self) -> u32 {
        self.modifications
            .iter()
            .map(|m| u32::from(m.points()))
            .sum()
    }

    /// Adds what its modifications do in the hands of its owner.
    pub(super) fn modify(&self, weapon: &Weapon, attack: &mut AttackValues) {
        let by = |what: WeaponModification| match what.suits(weapon) {
            true => self.modified(what),
            false => 0,
        };
        if let Some(damage) = &mut attack.damage {
            damage.value = damage.value.saturating_add(by(WeaponModification::Damage));
        }
        attack.ap -= i32::from(by(WeaponModification::ArmorPenetration));
        attack.accuracy += i32::from(by(WeaponModification::Accuracy));
        let recoil = i32::from(by(WeaponModification::RecoilCompensation));
        attack.recoil = attack.recoil.map(|both| both.map(|n| n + recoil));
        attack.reach += by(WeaponModification::Reach) as i8;
    }

    /// What a magazine for `rounds` holds; halves are rounded up like everywhere (Core p.48,
    /// GRW p.50).
    pub fn capacity_of(&self, rounds: u8) -> u32 {
        let more = u32::from(rounds) * u32::from(self.modified(WeaponModification::Ammunition));
        u32::from(rounds) + more.div_ceil(2)
    }

    /// How well it can be hidden; `None` where the books don't say.
    pub fn concealability(&self, rules: &Rules) -> Option<i32> {
        self.concealed(self.gear(rules)?.concealability)
    }

    /// The same folded up or in its short version, for what has one.
    pub fn concealability_compact(&self, rules: &Rules) -> Option<i32> {
        self.concealed(self.gear(rules)?.concealability_compact)
    }

    fn concealed(&self, printed: Option<i8>) -> Option<i32> {
        let less = i32::from(self.modified(WeaponModification::Concealability));
        printed.map(|n| i32::from(n) - less)
    }

    pub(super) fn modification_problems(&self, gear: &Gear) -> Vec<String> {
        let mut problems = Vec::new();
        for what in WeaponModification::ALL {
            if self.modifications.contains(&what) && !what.goes_on(gear) {
                problems.push(tr!(
                    "has nothing for the modification {what}",
                    what = what.name()
                ));
            }
        }
        if !self.modifications.is_empty() && self.quantity > 1 {
            problems.push(tr!("only one of them can be modified").to_owned());
        }
        problems
    }
}

impl Character {
    /// The points for modifications of one weapon.
    pub fn modification_points(&self, rules: &Rules) -> u32 {
        self.stat_bonus(rules, Stat::WeaponModifications).max(0) as u32
    }

    /// The weapons with modifications; there should be one at most.
    pub(crate) fn modified_weapons(&self) -> impl Iterator<Item = &GearPick> {
        let picks = self.gear.iter().flat_map(GearPick::all);
        picks.filter(|p| !p.modifications.is_empty())
    }

    pub(super) fn modifications_report(&self, rules: &Rules, report: &mut CreationReport) {
        let max = self.modification_points(rules);
        for (i, pick) in self.modified_weapons().enumerate() {
            let used = pick.modification_points();
            let problem = match i {
                0 if used <= max => continue,
                0 => tr!(
                    "special modifications for {used} points, {max} available",
                    used,
                    max
                ),
                _ => tr!("only one weapon can have special modifications").to_owned(),
            };
            report.errors.push(Problem::of_item(&pick.id, problem));
        }
    }

    /// What the character adds to the Concealability of hidden items, and for how many (HT
    /// p.191, HZ p.184).
    pub fn hiding(&self, rules: &Rules) -> Option<(i32, u8)> {
        let by = self.stat_bonus(rules, Stat::HiddenItems);
        (by != 0).then(|| (by, self.attribute(rules, Attribute::Agility).div_ceil(2)))
    }

    /// The gear that comes with qualities has to be there as it was given, and nothing else is
    /// for free.
    pub(super) fn granted_gear_problems(&self, rules: &Rules) -> Vec<Problem> {
        let mut problems = Vec::new();
        let mut free: Vec<_> = self.gear.iter().filter(|p| p.factory).collect();
        for pick in &self.qualities {
            let quality = rules.qualities.iter().find(|q| q.id == pick.id);
            for given in quality.iter().flat_map(|q| &q.gear) {
                match free.iter().position(|p| p.is_given(given)) {
                    Some(i) => drop(free.remove(i)),
                    None => problems.add(
                        Area::Quality(pick.id.clone()),
                        tr!(
                            "quality `{id}`: `{item}` that comes with it is missing",
                            id = pick.id,
                            item = given.id
                        ),
                    ),
                }
            }
        }
        let paid = free.iter();
        problems.extend(paid.map(|p| Problem::of_item(&p.id, tr!("does not come with anything"))));
        problems
    }
}

impl GearPick {
    /// Whether it is the item `given` with a quality, whatever its details and the parts
    /// bought for it.
    pub(crate) fn is_given(&self, given: &GearPick) -> bool {
        fn parts(pick: &GearPick) -> Vec<(&str, Option<u8>, u8)> {
            let given = pick.with.iter().filter(|p| p.factory);
            let mut parts: Vec<_> = given.map(|p| (&*p.id, p.rating, p.quantity)).collect();
            parts.sort_unstable();
            parts
        }
        let own = |p: &GearPick| (p.id.clone(), p.rating, p.quantity, p.factory);
        own(self) == own(given) && parts(self) == parts(given)
    }
}
