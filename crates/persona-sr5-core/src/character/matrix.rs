use std::collections::BTreeSet;

use super::*;
use crate::rules::Gear;

const MATRIX_PERCEPTION: &str = "matrix-action/matrix-perception";

/// What the character acts in the Matrix with.
#[derive(Debug)]
pub struct MatrixPersona<'a> {
    /// The device it runs on and its place in the gear; `None` for a living persona.
    pub device: Option<(Vec<usize>, &'a GearPick)>,
    pub device_rating: u8,
    /// Only decks and technomancers have Attack and Sleaze.
    values: [Option<u8>; 4],
}

impl MatrixPersona<'_> {
    pub fn attribute(&self, attribute: MatrixAttribute) -> Option<u8> {
        self.values[attribute as usize]
    }
}

impl GearPick {
    /// What the values of its attribute array are for, highest first.
    pub fn matrix_order(&self) -> [MatrixAttribute; 4] {
        self.arrangement.unwrap_or(MatrixAttribute::ALL)
    }

    /// Core p.226-227, p.234, p.267, GRW p.224-225, p.231, p.265.
    fn matrix_value(&self, gear: &Gear, attribute: MatrixAttribute) -> Option<u8> {
        if let Some(array) = gear.attribute_array {
            let mut order = self.matrix_order().into_iter();
            return order.position(|a| a == attribute).map(|n| array[n]);
        }
        let device = gear.device_rating_at(self.rating);
        match attribute {
            MatrixAttribute::Attack | MatrixAttribute::Sleaze => None,
            MatrixAttribute::DataProcessing => gear.data_processing.or(device),
            MatrixAttribute::Firewall => gear.firewall.or(device),
        }
    }

    pub(super) fn matrix_problems(&self, gear: &Gear) -> Vec<String> {
        let mut problems = Vec::new();
        if self.persona && !gear.runs_persona() {
            problems.push("runs no persona".to_owned());
        }
        if let Some(order) = &self.arrangement {
            if gear.attribute_array.is_none() {
                problems.push("has no Matrix attributes to arrange".to_owned());
            }
            let different: BTreeSet<_> = order.iter().collect();
            if different.len() < order.len() {
                problems.push("needs each Matrix attribute once".to_owned());
            }
        }
        problems
    }
}

impl Character {
    /// The devices the persona can run on, also those in implants, with their places.
    pub fn persona_devices(&self, rules: &Rules) -> Vec<(Vec<usize>, &GearPick)> {
        fn add<'a>(
            rules: &Rules,
            gear: &'a [GearPick],
            within: &[usize],
            found: &mut Vec<(Vec<usize>, &'a GearPick)>,
        ) {
            for (i, pick) in gear.iter().enumerate() {
                let place = [within, &[i]].concat();
                add(rules, &pick.with, &place, found);
                if pick.gear(rules).is_some_and(Gear::runs_persona) {
                    found.push((place, pick));
                }
            }
        }
        let mut found = Vec::new();
        add(rules, &self.gear, &[], &mut found);
        found
    }

    /// Only one runs at a time (Core p.235, GRW p.231): on the chosen device, else a
    /// technomancer's living persona, else on a deck before a console before a commlink.
    pub fn persona(&self, rules: &Rules) -> Option<MatrixPersona<'_>> {
        let living = self.living_persona(rules);
        let devices = self.persona_devices(rules).into_iter();
        let devices = devices.filter(|(_, p)| p.persona || living.is_none());
        let devices = devices.filter_map(|(place, p)| Some((place, p, p.gear(rules)?)));
        // The first one of several alike.
        let best = devices.rev().max_by_key(|(_, p, g)| {
            let deck = g.attribute_array.is_some();
            (p.persona, deck, g.is_console(), p.chosen, g.device_rating)
        });
        let Some((place, pick, gear)) = best else {
            return living;
        };
        Some(MatrixPersona {
            device: Some((place, pick)),
            device_rating: gear.device_rating_at(pick.rating)?,
            values: MatrixAttribute::ALL.map(|a| pick.matrix_value(gear, a)),
        })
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
            device: None,
            device_rating,
            values: values.map(|a| Some(self.attribute(rules, a))),
        })
    }

    /// Core p.251, GRW p.249.
    pub(super) fn living_persona_dice(&self, rules: &Rules, action: &str) -> Option<Bonus<'_>> {
        let living = || self.persona(rules).is_some_and(|p| p.device.is_none());
        (action == MATRIX_PERCEPTION && living()).then_some(())?;
        Some(Bonus {
            kind: BonusKind::Dice,
            scope: Scope::All,
            when: None,
            by: 2,
            source: Source::entry("magic-types", &self.magic.as_ref()?.kind),
        })
    }

    /// The limit of the Matrix action's test; `None` like `matrix_pool`, and for a persona
    /// without the attribute the action goes by.
    pub fn matrix_limit<'a>(&'a self, rules: &'a Rules, action: &str) -> Option<Value<'a>> {
        let test = rules.matrix_actions.iter().find(|a| a.id == action)?;
        let attribute = test.test.as_ref()?.limit;
        let value = self.persona(rules)?.attribute(attribute)?;
        let mut bonuses = self.matrix_pool(rules, action)?.bonuses;
        let limits = |b: &Bonus| (b.kind, b.scope, b.when) == (BonusKind::Limit, Scope::All, None);
        bonuses.retain(limits);
        Some(Value {
            base: Base::Sum(vec![(BasePart::Matrix(attribute), value.into())]),
            bonuses,
        })
    }
}
