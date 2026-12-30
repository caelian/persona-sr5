use super::network::matrix_monitor;
use super::*;

/// The Initiative Dice of every sprite.
const SPRITE_DICE: u8 = 4;

/// Core p.98, p.254-256, GRW p.98, p.253.
impl Character {
    /// The Level of the sprites registered at creation.
    pub fn sprite_level(&self, rules: &Rules) -> u8 {
        self.natural(rules, Attribute::Resonance)
    }

    /// The highest Level of what the character can compile (Core p.254, GRW p.252).
    pub fn highest_level(&self, rules: &Rules) -> u8 {
        self.attribute(rules, Attribute::Resonance)
            .saturating_mul(2)
    }

    /// How many sprites can be registered: Logic, as the errata to GRW printings 1-5 say
    /// (Core p.98 has Charisma, but p.256 Logic).
    pub fn sprites_max(&self, rules: &Rules) -> usize {
        self.natural(rules, Attribute::Logic).into()
    }
}

/// Core p.254, p.259, GRW p.252, p.255-256.
impl Sprite {
    pub fn attribute(&self, attribute: MatrixAttribute, level: u8) -> u8 {
        let by = self.attributes.get(&attribute).copied().unwrap_or(0);
        level.saturating_add_signed(by)
    }

    pub fn initiative(&self, level: u8) -> Initiative {
        Initiative {
            base: level.saturating_mul(2).saturating_add(self.initiative),
            dice: SPRITE_DICE,
        }
    }

    /// For its skills and powers: the Level is their rating and its Resonance.
    pub fn dice(level: u8) -> u8 {
        level.saturating_mul(2)
    }

    /// The boxes of its Matrix Condition Monitor.
    pub fn monitor(level: u8) -> i32 {
        matrix_monitor(level.into())
    }
}
