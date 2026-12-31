use super::matrix::best_device;
use super::*;
use crate::rules::{Gear, GearCategory};

/// How many slaves a master has, for each point of its Device Rating.
const SLAVES: u32 = 3;

/// How a device withstands what others do to it in the Matrix.
#[derive(Debug, PartialEq)]
pub struct DeviceDefense<'a> {
    pub device_rating: i32,
    /// With what programs add.
    pub firewall: i32,
    /// What it defends with: as a slave the better of its own and that of its master.
    pub defense_firewall: i32,
    /// The dice in defense tests, by the attribute of the owner that the test names.
    pub defense: [(Attribute, i32); 3],
    /// The dice to resist Matrix damage, which is no defense test: always with its own Firewall.
    pub damage_resistance: DicePool<'a>,
}

impl DeviceDefense<'_> {
    pub fn monitor(&self) -> i32 {
        matrix_monitor(self.device_rating)
    }
}

/// The boxes of a Matrix Condition Monitor (Core p.228, GRW p.225).
pub(super) fn matrix_monitor(rating: i32) -> i32 {
    8 + (rating + 1) / 2
}

impl Gear {
    /// How many slaves it can have as a master.
    pub fn slaves_max(&self) -> Option<u32> {
        let device = self.device_rating.filter(|_| self.runs_persona())?;
        Some(SLAVES * u32::from(device))
    }

    /// Whether it is in the Matrix: what has a Device Rating of its own or does something with
    /// WiFi, and all that is electronic by nature (Core p.234, p.421, GRW p.231, p.423).
    fn is_device(&self) -> bool {
        self.device_rating_at(None).is_some()
            || self.rated_device
            || self.has_wifi_switch()
            || !self.wifi_features.is_empty()
            || self.is_implant() && !self.is_bioware()
            || matches!(
                self.category,
                GearCategory::Optics | GearCategory::Audio | GearCategory::Sensors
            )
    }
}

impl GearPick {
    /// Whether it or anything in it is a device, all together a single one.
    pub fn is_device(&self, rules: &Rules) -> bool {
        let mut parts = self.all().into_iter();
        parts.any(|p| p.gear(rules).is_some_and(Gear::is_device))
    }

    /// Its own, else that of its kind (Core p.234, p.421, GRW p.231, p.423).
    pub(super) fn device_rating(&self, gear: &Gear) -> u8 {
        let usual = match self.grade {
            Grade::Alphaware => 3,
            Grade::Standard | Grade::Used => 2,
        };
        gear.device_rating_at(self.rating).unwrap_or(usual)
    }

    /// The commlink or deck that an implant is built around, else the item.
    pub fn unit(&self, rules: &Rules) -> &GearPick {
        let built_around = self.gear(rules).is_some_and(|g| g.around.is_some());
        let mut parts = self.with.iter().filter(|_| built_around);
        let inner = parts.find(|p| p.gear(rules).is_some_and(Gear::runs_persona));
        inner.unwrap_or(self)
    }
}

/// Core p.233, p.237, p.267, GRW p.230, p.234, p.265.
impl Character {
    /// The commlink or cyberdeck that devices are slaves of: the one with the persona, else the
    /// best. A living persona is no master.
    pub fn link(&self, rules: &Rules) -> Option<&GearPick> {
        let mut devices = self.persona_devices(rules);
        devices.retain(|(_, p)| !p.gear(rules).is_some_and(Gear::is_console));
        best_device(rules, devices).map(|(_, pick)| pick)
    }

    /// What the device can be a slave of: the rigger console only takes vehicles.
    pub fn possible_master(&self, rules: &Rules, pick: &GearPick) -> Option<&GearPick> {
        if !pick.is_device(rules) {
            return None;
        }
        let console = pick.vehicle(rules).and_then(|_| self.console(rules));
        let master = console.or_else(|| self.link(rules))?;
        let itself = pick.all().into_iter().any(|p| std::ptr::eq(p, master));
        (!itself).then_some(master)
    }

    /// What it is a slave of. With its WiFi off only a direct connection reaches it, against
    /// which no master helps.
    pub fn master(&self, rules: &Rules, pick: &GearPick) -> Option<&GearPick> {
        let slave = pick.slaved && !pick.offline;
        self.possible_master(rules, pick).filter(|_| slave)
    }

    /// How many slaves the master has, and how many it can have.
    pub fn slaves(&self, rules: &Rules, master: &GearPick) -> Option<(u32, u32)> {
        let max = master.gear(rules)?.slaves_max()?;
        let slaves = self.gear.iter().filter(|p| {
            let of = self.master(rules, p);
            of.is_some_and(|of| std::ptr::eq(of, master))
        });
        Some((slaves.map(|p| u32::from(p.quantity)).sum(), max))
    }

    /// The attribute the device defends with: that of the owner, as a slave its Device Rating if
    /// that is better.
    pub(super) fn mental(&self, rules: &Rules, pick: &GearPick, attribute: Attribute) -> i32 {
        let owner = self.attribute(rules, attribute);
        let unit = pick.unit(rules);
        let slave = unit
            .gear(rules)
            .filter(|_| self.master(rules, pick).is_some());
        i32::from(slave.map_or(owner, |g| owner.max(unit.device_rating(g))))
    }

    /// That of the device, with what the programs running on `from` and overclocking add.
    fn firewall(&self, rules: &Rules, device: &GearPick, from: &GearPick) -> Option<i32> {
        let kind = MatrixAttribute::Firewall;
        let printed = device.matrix_value(device.gear(rules)?, kind)?;
        let mut bonuses = from.program_bonuses(rules, BonusTo::Stat(&Stat::Matrix(kind)));
        bonuses.extend(self.overclocking(rules, device, kind));
        Some(i32::from(printed) + bonuses.iter().map(|b| b.by).sum::<i32>())
    }

    /// `None` for what is no device.
    pub fn device_defense<'a>(
        &'a self,
        rules: &'a Rules,
        pick: &'a GearPick,
    ) -> Option<DeviceDefense<'a>> {
        if !pick.is_device(rules) {
            return None;
        }
        let unit = pick.unit(rules);
        let device_rating = i32::from(unit.device_rating(unit.gear(rules)?));
        let programs = self.shares(rules, pick).unwrap_or(unit);
        let firewall = self.firewall(rules, unit, programs)?;
        let master = self.master(rules, pick);
        let shield = master.and_then(|m| self.firewall(rules, m, m));
        let defense_firewall = shield.map_or(firewall, |n| n.max(firewall));
        let attributes = [Attribute::Willpower, Attribute::Intuition, Attribute::Logic];
        let resist = BonusTo::Pool(&PoolTarget::Test(Test::MatrixDamage));
        let damage_resistance = DicePool {
            base: vec![
                (BasePart::DeviceRating, device_rating),
                (BasePart::Matrix(MatrixAttribute::Firewall), firewall),
            ],
            bonuses: programs.program_bonuses(rules, resist),
        };
        Some(DeviceDefense {
            device_rating,
            firewall,
            defense_firewall,
            defense: attributes.map(|a| (a, self.mental(rules, pick, a) + defense_firewall)),
            damage_resistance,
        })
    }

    pub(super) fn network_report(&self, rules: &Rules, report: &mut CreationReport) {
        for master in self.console(rules).into_iter().chain(self.link(rules)) {
            if let Some((used, max)) = self.slaves(rules, master).filter(|(n, max)| n > max) {
                let problem = Problem::of_item(
                    &master.id,
                    tr!("has {used} slaves, at most {max}", used, max),
                );
                report.errors.push(problem);
            }
        }
    }
}
