//! Essence and what goes with it: once lost in play, it doesn't come back with the implant gone
//! (ruling, user 2026-12-23; Bodyshop p.88).

use super::*;

/// What an entry of the log took for good.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Toll {
    pub essence: Essence,
    /// Of Magic or Resonance, for those who have any.
    pub points: u8,
}

impl Career {
    /// What each entry took, the oldest first: implants fill the hole that others left before
    /// they cost more.
    pub fn tolls(&self, rules: &Rules) -> impl Iterator<Item = Toll> {
        let mut needed = self.created.implants_essence(rules);
        let mut lost = needed;
        self.log.iter().map(move |entry| {
            needed.0 += entry.essence.0;
            let before = lost;
            lost = lost.max(needed);
            Toll {
                essence: Essence(lost.0 - before.0),
                points: lost.points_lost() - before.points_lost(),
            }
        })
    }

    pub(in crate::character) fn essence_lost(&self, rules: &Rules) -> Essence {
        let tolls = self.tolls(rules).map(|toll| toll.essence.0);
        Essence(self.created.implants_essence(rules).0 + tolls.sum::<i64>())
    }

    /// Writes what the last change did to the Essence the implants `need` to its entry.
    pub(super) fn log_essence(&mut self, need: Essence, rules: &Rules) {
        let logged = self.log.iter().map(|entry| entry.essence.0);
        let had = self.created.implants_essence(rules).0 + logged.sum::<i64>();
        if let Some(entry) = self.log.last_mut() {
            entry.essence.0 += need.0 - had;
        }
    }
}

impl Character {
    /// Works out Magic or Resonance from what creation gave, what was bought and what Essence
    /// loss took, one after the other. Without a loss that was taken back, the steps bought
    /// after it lead to higher ratings and cost what those cost.
    pub(super) fn relive_magic(&mut self, rules: &Rules) {
        let Some((attribute, _)) = self.magic_start(rules) else {
            return;
        };
        let Some(career) = &mut self.career else {
            return;
        };
        // Who only got it in play has nothing to go back to.
        if !career.created.attributes.contains_key(&attribute) {
            return;
        }
        let mut natural = career.created.natural(rules, attribute);
        let tolls: Vec<_> = career.tolls(rules).collect();
        for (entry, toll) in career.log.iter_mut().zip(tolls) {
            natural = natural.saturating_sub(toll.points);
            if let Some(Advance::Attribute {
                attribute: raised,
                rating,
            }) = &mut entry.advance
                && *raised == attribute
            {
                natural = natural.saturating_add(1);
                if *rating != natural {
                    *rating = natural;
                    let price = u32::from(natural) * u32::from(rules.point_buy.attribute);
                    entry.karma = below_zero(price);
                    entry.training = 0;
                }
            }
        }
        self.set_natural(rules, attribute, natural);
    }
}
