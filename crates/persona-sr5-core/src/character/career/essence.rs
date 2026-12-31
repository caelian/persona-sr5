//! Essence and what goes with it: once lost in play, it doesn't come back with the implant gone
//! (ruling, user 2026-12-23; Bodyshop p.88).

use super::initiation::Course;
use super::*;
use crate::rules::Gear;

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

    /// The points of Magic that implants had cost before the entry; `None` for at creation.
    pub(in crate::character) fn implants_toll(&self, rules: &Rules, entry: Option<usize>) -> u8 {
        let mut needed = self.created.implants_essence(rules);
        let mut most = needed;
        for entry in &self.log[..entry.unwrap_or(0)] {
            needed.0 += entry.essence.0;
            most = most.max(needed);
        }
        most.points_lost()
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

impl Entry {
    /// Makes the step of an attribute one up to this rating, at the price of that.
    fn step_to(&mut self, rules: &Rules, to: u8) {
        if let Some(Advance::Attribute { rating, .. }) = &mut self.advance
            && *rating != to
        {
            *rating = to;
            let price = u32::from(to) * u32::from(rules.point_buy.attribute);
            self.karma = signed(price, true);
            self.training = 0;
        }
    }
}

impl Character {
    /// Marks all implants that creation gave, for a character created on such a Way.
    pub(crate) fn mark_as_burnout(&mut self, rules: &Rules) {
        let bare = Character {
            gear: Vec::new(),
            ..self.clone()
        };
        self.mark_burnout_implants(&bare, rules);
    }

    /// Marks the implants that are new since `before` on a Way that makes them cost less. When
    /// taking such a Way is taken back, there was none that they came on.
    pub(super) fn mark_burnout_implants(&mut self, before: &Character, rules: &Rules) {
        if self.standard_as_alphaware(rules) {
            let mut had: Vec<_> = before.gear.iter().map(|p| &p.id).collect();
            for pick in &mut self.gear {
                match had.iter().position(|id| **id == pick.id) {
                    Some(i) => {
                        had.swap_remove(i);
                    }
                    None => pick.burnout = pick.gear(rules).is_some_and(Gear::is_implant),
                }
            }
        } else if !self.career.as_ref().is_some_and(|c| c.was_burnout(rules)) {
            for pick in &mut self.gear {
                pick.burnout = false;
            }
        }
    }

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
                Some(Advance::Attribute { attribute, .. }) if *attribute == course.attribute => {
                    entry.step_to(rules, course.natural);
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

    /// The same for the steps of Physical attributes that a magical group took points of: one
    /// taken back from before the loss leaves the later ones lower.
    pub(super) fn relive_physical(&mut self, rules: &Rules) {
        let Some(career) = &mut self.career else {
            return;
        };
        for attribute in Penalty::ALL.into_iter().filter_map(Penalty::lowers) {
            if attribute == Attribute::Magic || career.lost_to_groups(attribute) == 0 {
                continue;
            }
            let mut natural = career.created.natural(rules, attribute);
            for entry in &mut career.log {
                natural = natural.saturating_sub(entry.lost_to_group(attribute));
                if matches!(&entry.advance, Some(Advance::Attribute { attribute: a, .. }) if *a == attribute)
                {
                    natural = natural.saturating_add(1);
                    entry.step_to(rules, natural);
                }
            }
        }
    }
}
