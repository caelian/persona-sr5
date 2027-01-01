use super::SkillId;
use crate::tr;
use serde::Deserialize;

/// The values of a vehicle or drone, Core p.199, p.462-466, GRW p.198, p.467-473.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Vehicle {
    /// What it is driven, steered or flown with.
    pub skill: SkillId,
    /// Those of the skill that always cover it; empty where the books leave it open.
    #[serde(default)]
    pub specializations: Vec<String>,
    /// On and off the road; the same twice for what has only one value.
    pub handling: [u8; 2],
    pub speed: [u8; 2],
    pub acceleration: u8,
    pub body: u8,
    pub armor: u8,
    /// The Device Rating too (Core p.267, GRW p.267).
    pub pilot: u8,
    /// Of the sensor array it is sold with.
    pub sensor: u8,
    /// Absent on a drone.
    pub seats: Option<u8>,
    /// The weapon mounts it is sold with, which count like others (ruling, user 2026-12-25).
    #[serde(default)]
    pub mounts: Vec<WeaponMount>,
    /// Added to Body to find out how many weapon mounts fit.
    #[serde(default)]
    pub mount_body: u8,
    /// The largest weapon its mounts take, where that is less than usual.
    pub mount_size: Option<WeaponSize>,
    /// The mounts it is sold with can be operated by hand too.
    #[serde(default)]
    pub manual_mounts: bool,
}

impl Vehicle {
    pub fn is_drone(&self) -> bool {
        self.seats.is_none()
    }

    /// The boxes of its only condition monitor, as it ignores Stun damage.
    pub fn monitor(&self) -> u8 {
        let base = if self.is_drone() { 6 } else { 12 };
        base + self.body.div_ceil(2)
    }

    /// The dice against damage.
    pub fn soak(&self) -> u8 {
        self.body + self.armor
    }

    /// How many weapon mounts fit, those it is sold with included (Core p.461, GRW p.467).
    pub(crate) fn mounts_max(&self) -> u8 {
        (self.body + self.mount_body) / 3
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WeaponMount {
    Standard,
    Heavy,
}

impl WeaponMount {
    /// How many mounts it counts as.
    pub fn slots(self) -> u8 {
        match self {
            WeaponMount::Standard => 1,
            WeaponMount::Heavy => 2,
        }
    }

    /// Core p.461, GRW p.467.
    pub(crate) fn holds(self, size: WeaponSize) -> bool {
        match self {
            WeaponMount::Standard => size <= WeaponSize::Rifle,
            WeaponMount::Heavy => true,
        }
    }

    /// The item it is when bought.
    pub(crate) fn id(self) -> &'static str {
        match self {
            WeaponMount::Standard => "vehicle-mod/standard-weapon-mount",
            WeaponMount::Heavy => "vehicle-mod/heavy-weapon-mount",
        }
    }
}

/// What a vehicle does by itself, each with an autosoft of its own (Core p.269, GRW p.267).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Autosoft {
    Clearsight,
    ElectronicWarfare,
    Evasion,
    Maneuvering,
    Stealth,
    Targeting,
}

impl Autosoft {
    pub fn name(self) -> &'static str {
        match self {
            Autosoft::Clearsight => tr!("Clearsight"),
            Autosoft::ElectronicWarfare => tr!("Electronic Warfare"),
            Autosoft::Evasion => tr!("Evasion"),
            Autosoft::Maneuvering => tr!("Maneuvering"),
            Autosoft::Stealth => tr!("Stealth"),
            Autosoft::Targeting => tr!("Targeting"),
        }
    }

    /// What it is rolled for.
    pub fn test(self) -> &'static str {
        match self {
            Autosoft::Clearsight => tr!("Perception"),
            other => other.name(),
        }
    }
}

/// How large a firearm is, by the Concealability table (Core p.420, GRW p.422).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WeaponSize {
    Pistol,
    /// An assault rifle or smaller; shotguns and sport rifles too.
    Rifle,
    Heavy,
}
