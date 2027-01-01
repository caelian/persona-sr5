use std::collections::BTreeSet;

use super::network::matrix_monitor;
use super::*;
use crate::rules::Gear;

const MATRIX_PERCEPTION: &str = "matrix-action/matrix-perception";

/// What the character acts in the Matrix with.
#[derive(Debug)]
pub struct MatrixPersona<'a> {
    pub(super) character: &'a Character,
    /// The device it runs on and its place in the gear; `None` for a living persona.
    pub device: Option<(Vec<usize>, &'a GearPick)>,
    pub device_rating: u8,
    /// Only decks and technomancers have Attack and Sleaze.
    values: [Option<u8>; 4],
}

impl<'a> MatrixPersona<'a> {
    /// The boxes of its device; `None` for a living persona, whose Matrix damage is Stun damage
    /// (Core p.228-229, GRW p.225-226).
    pub fn monitor(&self) -> Option<i32> {
        let rating = self.device_rating.into();
        self.device.as_ref().map(|_| matrix_monitor(rating))
    }

    /// With what the programs or echoes add.
    pub fn attribute(&self, rules: &'a Rules, attribute: MatrixAttribute) -> Option<Value<'a>> {
        let value = self.values[attribute as usize]?;
        let mut bonuses = self.program_bonuses(rules, BonusTo::Stat(&Stat::Matrix(attribute)));
        if let Some((_, deck)) = &self.device {
            bonuses.extend(self.character.overclocking(rules, deck, attribute));
        }
        Some(Value {
            base: Base::Sum(vec![(BasePart::Matrix(attribute), value.into())]),
            bonuses,
        })
    }
}

impl GearPick {
    /// What the values of its attribute array are for, highest first.
    pub(crate) fn matrix_order(&self) -> [MatrixAttribute; 4] {
        self.arrangement.unwrap_or(MatrixAttribute::ALL)
    }

    /// Core p.226-227, p.234, p.267, GRW p.224-225, p.231, p.265.
    pub(super) fn matrix_value(&self, gear: &Gear, attribute: MatrixAttribute) -> Option<u8> {
        if let Some(array) = gear.attribute_array {
            let mut order = self.matrix_order().into_iter();
            return order.position(|a| a == attribute).map(|n| array[n]);
        }
        let device = self.device_rating(gear);
        match attribute {
            MatrixAttribute::Attack | MatrixAttribute::Sleaze => None,
            MatrixAttribute::DataProcessing => Some(gear.data_processing.unwrap_or(device)),
            MatrixAttribute::Firewall => Some(gear.firewall.unwrap_or(device)),
        }
    }

    pub(super) fn matrix_problems(&self, gear: &Gear) -> Vec<String> {
        let mut problems = Vec::new();
        if self.persona && !gear.runs_persona() {
            problems.push(tr!("runs no persona").to_owned());
        }
        if let Some(order) = &self.arrangement {
            if gear.attribute_array.is_none() {
                problems.push(tr!("has no Matrix attributes to arrange").to_owned());
            }
            let different: BTreeSet<_> = order.iter().collect();
            if different.len() < order.len() {
                problems.push(tr!("needs each Matrix attribute once").to_owned());
            }
        }
        if self.overclocked.is_some() && gear.attribute_array.is_none() {
            problems.push(tr!("has no Matrix attributes to overclock").to_owned());
        }
        problems
    }
}

/// The chosen one, else a deck before a console before a commlink.
pub(super) fn best_device<'a>(
    rules: &Rules,
    devices: Vec<(Vec<usize>, &'a GearPick)>,
) -> Option<(Vec<usize>, &'a GearPick)> {
    // The first one of several alike.
    devices.into_iter().rev().max_by_key(|(_, p)| {
        let gear = p.gear(rules);
        let deck = gear.is_some_and(|g| g.attribute_array.is_some());
        let console = gear.is_some_and(Gear::is_console);
        let device = gear.and_then(|g| g.device_rating);
        (p.persona, deck, console, p.chosen, device)
    })
}

impl Character {
    /// The devices the persona can run on, also those in implants, with their places.
    pub fn persona_devices(&self, rules: &Rules) -> Vec<(Vec<usize>, &GearPick)> {
        let mut devices = self.placed_gear();
        devices.retain(|(_, p)| p.gear(rules).is_some_and(Gear::runs_persona));
        devices
    }

    /// Only one runs at a time (Core p.235, GRW p.231): on the chosen device, else a
    /// technomancer's living persona, else on a deck before a console before a commlink.
    pub fn persona(&self, rules: &Rules) -> Option<MatrixPersona<'_>> {
        let living = self.living_persona(rules);
        let mut devices = self.persona_devices(rules);
        devices.retain(|(_, p)| p.persona || living.is_none());
        let Some((place, pick)) = best_device(rules, devices) else {
            return living;
        };
        let gear = pick.gear(rules)?;
        Some(MatrixPersona {
            character: self,
            device: Some((place, pick)),
            device_rating: gear.device_rating_at(pick.rating)?,
            values: MatrixAttribute::ALL.map(|a| pick.matrix_value(gear, a)),
        })
    }

    /// Whether the character gets more out of cyberdecks (RF p.148, SL-DE p.129).
    pub(crate) fn is_overclocker(&self, rules: &Rules) -> bool {
        self.stat_bonus(rules, Stat::Overclocking) > 0
    }

    /// What that adds to the attribute of the deck.
    pub(super) fn overclocking<'a>(
        &'a self,
        rules: &'a Rules,
        deck: &GearPick,
        attribute: MatrixAttribute,
    ) -> Vec<Bonus<'a>> {
        match deck.overclocked == Some(attribute) {
            true => self.stat_value(rules, Stat::Overclocking).bonuses,
            false => Vec::new(),
        }
    }

    /// Core p.250-251, GRW p.249.
    pub fn living_persona(&self, rules: &Rules) -> Option<MatrixPersona<'_>> {
        let resonance = self.magic_attribute(rules)? == Attribute::Resonance;
        let device_rating = self.attribute(rules, Attribute::Resonance);
        let values = [
            Attribute::Charisma,
            Attribute::Intuition,
            Attribute::Logic,
            Attribute::Willpower,
        ];
        (resonance && device_rating > 0).then(|| MatrixPersona {
            character: self,
            device: None,
            device_rating,
            values: values.map(|a| Some(self.attribute(rules, a))),
        })
    }

    /// What the persona adds to tests of the Matrix action: programs, or for a living one echoes
    /// and 2 dice (Core p.251, GRW p.249).
    pub(super) fn persona_bonuses<'a>(&'a self, rules: &'a Rules, action: &str) -> Vec<Bonus<'a>> {
        let Some(persona) = self.persona(rules) else {
            return Vec::new();
        };
        let target = PoolTarget::MatrixAction(SkillRef::Id(action.to_owned()));
        let mut bonuses = persona.program_bonuses(rules, BonusTo::Pool(&target));
        let kind = self.magic.as_ref().map(|m| &m.kind);
        if let Some(kind) = kind
            && persona.device.is_none()
            && action == MATRIX_PERCEPTION
        {
            bonuses.push(Bonus {
                kind: BonusKind::Dice,
                scope: Scope::All,
                when: None,
                by: 2,
                source: Source::entry(Category::MagicTypes, kind),
            });
        }
        bonuses
    }

    /// What the persona brings to the test, as part of the formula and on top of that.
    pub(super) fn persona_part<'a>(
        &'a self,
        rules: &'a Rules,
        test: Test,
    ) -> (Vec<(BasePart, i32)>, Vec<Bonus<'a>>) {
        let attribute = match test {
            Test::MatrixDamage | Test::BiofeedbackDamage => MatrixAttribute::Firewall,
            Test::TraceDefense => MatrixAttribute::Sleaze,
            _ => return Default::default(),
        };
        let Some(persona) = self.persona(rules) else {
            return Default::default();
        };
        let device = (test == Test::MatrixDamage)
            .then(|| (BasePart::DeviceRating, persona.device_rating.into()));
        let value = persona.attribute(rules, attribute);
        let value = value.map(|v| (BasePart::Matrix(attribute), v.total().into()));
        let mut bonuses = persona.program_bonuses(rules, BonusTo::Pool(&PoolTarget::Test(test)));
        if test == Test::BiofeedbackDamage {
            // It adds to the program (Core p.76, GRW p.85).
            let natural = [Stat::BiofeedbackFiltering];
            bonuses.extend(
                self.value(rules, Vec::new(), BonusKind::Dice, &natural)
                    .bonuses,
            );
        }
        (device.into_iter().chain(value).collect(), bonuses)
    }

    /// `None` without a persona.
    pub(super) fn data_processing(&self, rules: &Rules) -> Option<u8> {
        let processing = MatrixAttribute::DataProcessing;
        Some(self.persona(rules)?.attribute(rules, processing)?.total())
    }

    /// The limit of the Matrix action's test; `None` like `matrix_pool`, and for a persona
    /// without the attribute the action goes by.
    pub fn matrix_limit<'a>(&'a self, rules: &'a Rules, action: &str) -> Option<Value<'a>> {
        let test = rules.matrix_actions.iter().find(|a| a.id == action)?;
        let attribute = test.test.as_ref()?.limit;
        let value = self.persona(rules)?.attribute(rules, attribute)?.total();
        let mut bonuses = self.matrix_pool(rules, action)?.bonuses;
        bonuses.retain(|b| b.kind == BonusKind::Limit && b.is_general());
        Some(Value {
            base: Base::Sum(vec![(BasePart::Matrix(attribute), value.into())]),
            bonuses,
        })
    }
}
