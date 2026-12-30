//! Essence and what goes with it: once lost in play, it doesn't come back with the implant gone
//! (ruling, user 2026-12-23; Bodyshop p.88).

use super::initiation::Course;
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
    /// they cost more. What was drained leaves none.
    pub fn tolls(&self, rules: &Rules) -> impl Iterator<Item = Toll> {
        let mut needed = self.created.implants_essence(rules);
        let mut implants = needed;
        let mut lost = needed;
        self.log.iter().map(move |entry| {
            needed.0 += entry.essence.0;
            let before = lost;
            let more = needed.max(implants).0 - implants.0;
            implants.0 += more;
            lost.0 += more + entry.drained.0;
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

    /// What was lost by other means than implants.
    pub(in crate::character) fn essence_drained(&self) -> Essence {
        Essence(self.log.iter().map(|entry| entry.drained.0).sum())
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
    /// Works out Magic or Resonance and the initiate grade from what creation gave, what was
    /// bought and what Essence loss took, one after the other. Without a loss that was taken
    /// back, the steps bought after it lead to higher ratings and cost what those cost.
    pub(super) fn relive_magic(&mut self, rules: &Rules) {
        let Some(career) = &mut self.career else {
            return;
        };
        let Some(mut course) = Course::of(&career.created, rules) else {
            return;
        };
        let tolls: Vec<_> = career.tolls(rules).collect();
        for (entry, toll) in career.log.iter_mut().zip(tolls) {
            course.pass(entry, toll);
            match &mut entry.advance {
                Some(Advance::Attribute { attribute, rating })
                    if *attribute == course.attribute && *rating != course.natural =>
                {
                    *rating = course.natural;
                    let price = u32::from(*rating) * u32::from(rules.point_buy.attribute);
                    entry.karma = signed(price, true);
                    entry.training = 0;
                }
                Some(Advance::Initiation { grade, .. }) if *grade != course.grade() => {
                    *grade = course.grade();
                    entry.price_initiation(rules);
                }
                _ => {}
            }
        }
        if let Some(magic) = &mut self.magic {
            magic.initiations = course.initiations;
        }
        self.set_natural(rules, course.attribute, course.natural);
    }
}
