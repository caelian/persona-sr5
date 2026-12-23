use super::*;
use crate::rules::Gear;

/// Essence or a part of it, exact and never rounded (ruling, user 2026-12-23): a
/// hundredth of a point at a grade's percentage is the smallest there is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Essence(i64);

impl Essence {
    const POINT: i64 = 10_000;

    pub const fn points(points: u8) -> Self {
        Essence(points as i64 * Self::POINT)
    }

    /// Whole points, a started one counted in full.
    pub fn rounded_up(self) -> i64 {
        self.0.div_euclid(Self::POINT) + i64::from(self.0.rem_euclid(Self::POINT) > 0)
    }

    /// In points.
    pub fn as_f64(self) -> f64 {
        self.0 as f64 / Self::POINT as f64
    }
}

impl std::fmt::Display for Essence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_f64())
    }
}

/// What everybody starts with (Core p.52, GRW p.54).
pub const ESSENCE_MAX: Essence = Essence::points(6);

impl Character {
    /// What the implant costs the character; its parts use Capacity instead.
    pub fn essence_cost(&self, rules: &Rules, pick: &GearPick) -> Essence {
        let gear = pick.gear(rules);
        let standard = gear.map_or(0, |g| g.essence_at(pick.rating));
        let burnout = self.way(rules).is_some_and(|w| w.standard_as_alphaware);
        let grade = match pick.grade {
            Grade::Standard if burnout => Grade::Alphaware,
            grade => grade,
        };
        let mut cost = i64::from(standard) * i64::from(grade.essence_percent());
        for quality in self.picked_qualities(rules) {
            for effect in &quality.effects {
                if let Effect::CyberwareEssence(factor) = effect {
                    cost *= i64::from(*factor);
                }
            }
        }
        Essence(cost * i64::from(pick.quantity))
    }

    fn picked_qualities<'a>(&self, rules: &'a Rules) -> impl Iterator<Item = &'a Quality> {
        let picks = self.qualities.iter();
        picks.filter_map(|p| rules.qualities.iter().find(|q| q.id == p.id))
    }

    /// Exact; 0 or less kills (Core p.52, GRW p.54).
    pub fn essence(&self, rules: &Rules) -> Essence {
        let costs = self.gear.iter().map(|p| self.essence_cost(rules, p).0);
        Essence(ESSENCE_MAX.0 - costs.sum::<i64>())
    }

    /// Points of Magic or Resonance gone, one for each started point of Essence
    /// (Core p.250, p.278, GRW p.248, p.276).
    pub fn essence_loss(&self, rules: &Rules) -> u8 {
        let lost = Essence(ESSENCE_MAX.0 - self.essence(rules).0);
        u8::try_from(lost.rounded_up()).unwrap_or(u8::MAX)
    }

    /// The part of the loss that comes off a bought rating. It hits what the attribute
    /// has before Karma: the start and the points on it, down to 0 (ruling, user
    /// 2026-12-23); only the maximum falls by all of it.
    pub fn rating_loss(&self, rules: &Rules, attribute: Attribute) -> u8 {
        if !matches!(attribute, Attribute::Magic | Attribute::Resonance) {
            return 0;
        }
        match self.magic_start(rules) {
            Some((a, start)) if a == attribute => {
                let points = self.attribute_points.get(&attribute).copied();
                let before_karma = start.saturating_add(points.unwrap_or(0));
                self.essence_loss(rules).min(before_karma)
            }
            _ => 0,
        }
    }

    /// The natural rating, Essence loss included; 0 without the attribute.
    pub fn natural(&self, rules: &Rules, attribute: Attribute) -> u8 {
        let bought = self.attributes.get(&attribute).copied().unwrap_or(0);
        bought.saturating_sub(self.rating_loss(rules, attribute))
    }

    /// Buys the attribute up to the natural `rating`, what Essence loss eats included.
    pub fn set_natural(&mut self, rules: &Rules, attribute: Attribute, rating: u8) {
        let bought = rating.saturating_add(self.rating_loss(rules, attribute));
        self.attributes.insert(attribute, bought);
    }

    /// Whether Essence loss leaves no Magic or Resonance to regain: the character is
    /// mundane for good (Core p.278, GRW p.276). At creation Resonance 0 below a higher
    /// maximum can be raised again like Magic, despite Core p.250 (ruling, user 2026-12-23).
    pub fn burned_out(&self, rules: &Rules) -> bool {
        self.essence_loss(rules) > 0
            && self
                .type_attribute(rules)
                .is_some_and(|a| self.attribute_max(rules, a) == Some(0))
    }

    /// Eyes or ears replaced twice, or modified beside their replacement.
    pub(super) fn organ_problems(&self, rules: &Rules) -> Vec<String> {
        let implants = || {
            let picks = self.gear.iter();
            picks.filter_map(|p| Some((p, p.gear(rules).filter(|g| g.is_implant())?)))
        };
        let mut problems = Vec::new();
        for (i, (organ, gear)) in implants().enumerate().filter(|(_, (_, g))| g.is_organ()) {
            if organ.quantity > 1 {
                problems.push(format!("gear `{}`: only one goes in", organ.id));
            }
            for (j, (other, other_gear)) in implants().enumerate() {
                // Two of the same are reported once.
                if other_gear.category != gear.category || i == j || other_gear.is_organ() && j < i
                {
                    continue;
                }
                let problem = if other_gear.is_organ() {
                    "only one goes in".to_owned()
                } else {
                    format!("belongs into `{}`", organ.id)
                };
                problems.push(format!("gear `{}`: {problem}", other.id));
            }
        }
        problems
    }

    /// The granted qualities that implants replace.
    pub(super) fn replaced_qualities<'a>(
        &self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = &'a String> {
        // Implants are inert in dracoform (HS p.164).
        let picks = self.gear.iter().filter(|_| !self.shifted);
        let gear = picks.filter_map(|p| p.gear(rules));
        gear.flat_map(|g: &Gear| &g.replaces)
    }

    pub(super) fn essence_report(&self, rules: &Rules, report: &mut CreationReport) {
        let essence = self.essence(rules);
        if essence <= Essence::default() {
            let problem = format!("Essence: {essence} left, must stay above 0");
            report.errors.push(problem);
        } else if self.burned_out(rules) {
            let problem = format!("Essence: burned out at {essence}, mundane for good");
            report.warnings.push(problem);
        }
    }
}
