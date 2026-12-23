use super::*;
use crate::rules::{Gear, GearChoice, Legality};

/// An item's availability; the number is 0 for goods sold freely.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Availability {
    pub number: u32,
    pub legality: Option<Legality>,
}

impl GearPick {
    pub fn gear<'a>(&self, rules: &'a Rules) -> Option<&'a Gear> {
        rules.gear.iter().find(|g| g.id == self.id)
    }

    /// Nuyen for all of them, parts included; unknown items cost nothing.
    pub fn cost(&self, rules: &Rules) -> u32 {
        let own = self.gear(rules).map_or(0, |g| g.cost_at(self.rating));
        total(self.with.iter().map(|p| p.cost(rules)))
            .saturating_add(own)
            .saturating_mul(self.quantity.into())
    }

    /// The item's own availability and what its parts add to it.
    pub fn availability(&self, rules: &Rules) -> Availability {
        let own = |pick: &GearPick| {
            let gear = pick.gear(rules);
            Availability {
                number: gear.map_or(0, |g| g.avail_at(pick.rating)),
                legality: gear.and_then(|g| g.legality),
            }
        };
        let adding = self.with.iter();
        let adding = adding.filter(|p| p.gear(rules).is_some_and(|g| g.adds_avail));
        adding.map(own).fold(own(self), |sum, part| Availability {
            number: sum.number + part.number,
            legality: sum.legality.max(part.legality),
        })
    }

    /// The pick and its parts, at every depth.
    pub(super) fn all(&self) -> Vec<&GearPick> {
        let parts = self.with.iter().flat_map(GearPick::all);
        std::iter::once(self).chain(parts).collect()
    }

    /// Malformed picks in it; `host` is what it is part of.
    pub(super) fn problems(&self, rules: &Rules, host: Option<&Gear>) -> Vec<String> {
        let Some(gear) = self.gear(rules) else {
            return vec![format!("unknown gear `{}`", self.id)];
        };
        let mut problems = Vec::new();
        match (gear.ratings, self.rating) {
            (None, None) => {}
            (None, Some(_)) => problems.push("takes no rating".to_owned()),
            (Some([min, max]), rating) => {
                if rating.is_none_or(|r| r < min || r > max) {
                    problems.push(format!("needs a rating from {min} to {max}"));
                }
            }
        }
        if self.quantity == 0 {
            problems.push("needs a quantity".to_owned());
        }
        let skill = gear.choice == Some(GearChoice::Skill);
        match &self.skill {
            Some(_) if !skill => problems.push("takes no skill".to_owned()),
            Some(id) if !rules.skills.iter().any(|s| s.id == *id) => {
                problems.push(format!("unknown skill `{id}`"));
            }
            None if skill => problems.push("needs a skill".to_owned()),
            _ => {}
        }
        let detail = gear.choice == Some(GearChoice::Detail);
        let named = self.detail.as_ref().map(|d| !d.trim().is_empty());
        match named {
            Some(_) if !detail => problems.push("takes no detail".to_owned()),
            None | Some(false) if detail => problems.push("needs a detail".to_owned()),
            _ => {}
        }
        match host {
            None if gear.fits.is_some() => problems.push("is only sold as a part".to_owned()),
            Some(host) if !gear.goes_into(host) => {
                problems.push(format!("does not go into `{}`", host.id));
            }
            _ => {}
        }
        let own = problems
            .into_iter()
            .map(|p| format!("gear `{}`: {p}", self.id));
        let parts = self.with.iter().flat_map(|p| p.problems(rules, Some(gear)));
        own.chain(parts).collect()
    }
}

fn total(costs: impl Iterator<Item = u32>) -> u32 {
    costs.fold(0, u32::saturating_add)
}

impl Character {
    pub fn nuyen_spent(&self, rules: &Rules) -> u32 {
        total(self.gear.iter().map(|p| p.cost(rules)))
    }

    /// Highest availability and Device Rating at creation.
    pub fn gear_limits(&self, rules: &Rules) -> (u32, u8) {
        let point_buy = &rules.point_buy;
        self.level_rules(rules).map_or(
            (point_buy.availability_max, point_buy.device_rating_max),
            |l| (l.availability_max, l.device_rating_max),
        )
    }

    /// How the item, without its parts' own problems, is beyond the creation limits.
    pub fn gear_excess(&self, rules: &Rules, pick: &GearPick) -> Option<String> {
        let (avail_max, device_max) = self.gear_limits(rules);
        let avail = pick.availability(rules).number;
        let device = pick
            .gear(rules)
            .and_then(|g| g.device_rating_at(pick.rating))
            .unwrap_or(0);
        if avail > avail_max {
            Some(format!("availability {avail}, at most {avail_max}"))
        } else if device > device_max {
            Some(format!("Device Rating {device}, at most {device_max}"))
        } else {
            None
        }
    }

    /// Turns enough Karma into nuyen to pay for the gear, within the limit; for a
    /// character that loses its Resources.
    pub fn pay_gear_with_karma(&mut self, rules: &Rules) {
        let needed = self
            .nuyen_spent(rules)
            .div_ceil(rules.creation.nuyen_per_karma)
            .min(self.gear_karma_max(rules).into());
        self.gear_karma = self.gear_karma.max(needed as u8);
    }

    pub(super) fn gear_report(&self, rules: &Rules, report: &mut CreationReport) {
        for pick in self.gear.iter().flat_map(GearPick::all) {
            if let Some(excess) = self.gear_excess(rules, pick) {
                report.errors.push(format!("gear `{}`: {excess}", pick.id));
            }
        }
        let (spent, budget) = (self.nuyen_spent(rules), self.nuyen(rules));
        let carry = rules.creation.nuyen_carry_over_max;
        if spent > budget {
            let problem = format!("gear: {spent} nuyen spent, {budget} available");
            report.errors.push(problem);
        } else if budget - spent > carry {
            let left = budget - spent;
            let problem = format!("gear: {left} nuyen unspent, only {carry} carry over");
            report.warnings.push(problem);
        }
    }
}
