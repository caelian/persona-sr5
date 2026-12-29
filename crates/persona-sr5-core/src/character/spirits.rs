use super::*;
use crate::rules::{Spirit, SpiritStats, TraditionSpirits};

/// The Initiative Dice of every spirit, in a body and on the astral plane.
const DICE: u8 = 2;
const ASTRAL_DICE: u8 = 3;

/// Core p.300-304, GRW p.299-303.
impl Character {
    /// The highest Force to summon.
    pub fn highest_force(&self, rules: &Rules) -> u8 {
        self.attribute(rules, Attribute::Magic).saturating_mul(2)
    }

    /// Each type to summon once, with the categories of spells it helps with: those of the
    /// tradition as listed, then the further ones, which help with none.
    pub fn spirit_types<'a>(&self, rules: &'a Rules) -> Vec<(&'a Spirit, Vec<SpellCategory>)> {
        let own = self.tradition(rules).and_then(|t| t.spirits.as_ref());
        let mut types: Vec<(&Spirit, Vec<SpellCategory>)> = Vec::new();
        let mut add = |spirit: &'a Spirit, category: Option<SpellCategory>| {
            let place = types.iter().position(|(known, _)| known.id == spirit.id);
            let place = place.unwrap_or_else(|| {
                types.push((spirit, Vec::new()));
                types.len() - 1
            });
            types[place].1.extend(category);
        };
        for (category, ids) in own.into_iter().flat_map(TraditionSpirits::by_category) {
            for id in ids {
                let named = rules.spirits.iter().filter(|spirit| spirit.is_meant_by(id));
                named.for_each(|spirit| add(spirit, Some(category)));
            }
        }
        for id in self.further_spirits(rules) {
            let named = rules.spirits.iter().filter(|spirit| spirit.id == id);
            named.for_each(|spirit| add(spirit, None));
        }
        types
    }
}

/// What all types have alike.
impl Spirit {
    pub fn astral_initiative(force: u8) -> Initiative {
        Initiative {
            base: force.saturating_mul(2),
            dice: ASTRAL_DICE,
        }
    }

    /// The Willpower is the Force.
    pub fn stun_monitor(force: u8) -> u8 {
        8 + force.div_ceil(2)
    }

    /// Hardened, once it has materialized (Core p.397-398, GRW p.398).
    pub fn armor(force: u8) -> u8 {
        force.saturating_mul(2)
    }

    pub fn optional_powers(force: u8) -> u8 {
        force / 3
    }

    /// Drams of reagents to bind it, which takes an hour per point of Force.
    pub fn binding_reagents(force: u8) -> u32 {
        u32::from(force) * 25
    }
}

impl SpiritStats {
    pub fn attribute(&self, attribute: Attribute, force: u8) -> u8 {
        let by = self.attributes.get(&attribute).copied().unwrap_or(0);
        force.saturating_add_signed(by).max(1)
    }

    pub fn initiative(&self, force: u8) -> Initiative {
        Initiative {
            base: force
                .saturating_mul(2)
                .saturating_add_signed(self.initiative),
            dice: DICE,
        }
    }

    pub fn physical_monitor(&self, force: u8) -> u8 {
        8 + self.attribute(Attribute::Body, force).div_ceil(2)
    }

    /// Unarmed Combat with the Force as its rating.
    pub fn unarmed(&self, force: u8) -> u8 {
        self.attribute(Attribute::Agility, force)
            .saturating_add(force)
    }
}
