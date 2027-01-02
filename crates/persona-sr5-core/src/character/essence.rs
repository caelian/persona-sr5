use super::*;
use crate::language::decimal;
use crate::rules::Gear;

/// Essence or a part of it, exact and never rounded (ruling, user 2026-12-23): a
/// hundredth of a point at a grade's percentage is the smallest there is.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
#[serde(from = "f64", into = "f64")]
pub struct Essence(pub(super) i64);

/// Points, as files have them.
impl From<f64> for Essence {
    fn from(points: f64) -> Self {
        // A nonsensical number of a file still leaves room to add many of them up.
        const MOST: i64 = Essence::points(u8::MAX).0 * 1000;
        let exact = (points * Self::POINT as f64).round() as i64;
        Essence(exact.clamp(-MOST, MOST))
    }
}

impl From<Essence> for f64 {
    fn from(essence: Essence) -> Self {
        essence.as_f64()
    }
}

impl Essence {
    const POINT: i64 = 10_000;

    pub(crate) const fn points(points: u8) -> Self {
        Essence(points as i64 * Self::POINT)
    }

    /// Whole points, a started one counted in full.
    pub(crate) fn rounded_up(self) -> i64 {
        self.0.div_euclid(Self::POINT) + i64::from(self.0.rem_euclid(Self::POINT) > 0)
    }

    /// The points of Magic or Resonance that go with so much Essence.
    pub(super) fn points_lost(self) -> u8 {
        u8::try_from(self.rounded_up()).unwrap_or(u8::MAX)
    }

    /// In points.
    pub fn as_f64(self) -> f64 {
        self.0 as f64 / Self::POINT as f64
    }
}

impl std::fmt::Display for Essence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&decimal(self.as_f64()))
    }
}

/// What everybody starts with (Core p.52, GRW p.54).
pub const ESSENCE_MAX: Essence = Essence::points(6);

impl Character {
    /// What the implant costs the character; its parts use its Capacity instead if it has any.
    pub fn essence_cost(&self, rules: &Rules, pick: &GearPick) -> Essence {
        let standard = standard_essence(rules, pick);
        // Most of what is carried, and every value of the character asks for all of it.
        if standard == 0 {
            return Essence::default();
        }
        // Cyberware and bioware alike (SG p.177, SG-DE p.208). All that a character is created
        // with counts (ruling, user 2026-12-31), in play what came on the Way.
        let burnout = || match self.career {
            Some(_) => pick.burnout,
            None => self.standard_as_alphaware(rules),
        };
        let grade = match pick.grade {
            Grade::Standard if burnout() => Grade::Alphaware,
            grade => grade,
        };
        let mut cost = i64::from(standard) * i64::from(grade.essence_percent());
        if !pick.gear(rules).is_some_and(Gear::is_bioware) {
            for quality in self.picked_qualities(rules) {
                for effect in &quality.effects {
                    if let Effect::CyberwareEssence(factor) = effect {
                        cost *= i64::from(*factor);
                    }
                }
            }
        }
        Essence(cost * i64::from(pick.quantity))
    }

    /// The same for one still to be bought.
    pub fn essence_cost_new(&self, rules: &Rules, pick: &GearPick) -> Essence {
        let new = GearPick {
            burnout: self.standard_as_alphaware(rules),
            ..pick.clone()
        };
        self.essence_cost(rules, &new)
    }

    /// Whether the character is on a Way that makes standard implants cost the Essence of
    /// alphaware.
    pub(crate) fn standard_as_alphaware(&self, rules: &Rules) -> bool {
        self.way(rules).is_some_and(|w| w.standard_as_alphaware)
    }

    /// The picked quality that makes the body reject bioware.
    pub(crate) fn rejects_bioware<'a>(&self, rules: &'a Rules) -> Option<&'a Quality> {
        let rejects = |q: &&Quality| q.effects.iter().any(|e| matches!(e, Effect::NoBioware));
        self.picked_qualities(rules).find(rejects)
    }

    fn picked_qualities<'a>(&self, rules: &'a Rules) -> impl Iterator<Item = &'a Quality> {
        let picks = self.qualities.iter();
        picks.filter_map(|p| rules.qualities.by_id(&p.id))
    }

    /// What the implants cost as they are now.
    pub(crate) fn implants_essence(&self, rules: &Rules) -> Essence {
        let costs = self.gear.iter().map(|p| self.essence_cost(rules, p).0);
        Essence(costs.sum())
    }

    /// In play what an implant took stays lost when it goes.
    fn essence_lost(&self, rules: &Rules) -> Essence {
        let now = self.implants_essence(rules);
        self.career.as_ref().map_or(now, |career| {
            let least = Essence(now.0 + career.essence_drained().0);
            career.essence_lost(rules).max(least)
        })
    }

    /// Exact; 0 or less kills (Core p.52, GRW p.54).
    pub fn essence(&self, rules: &Rules) -> Essence {
        Essence(ESSENCE_MAX.0 - self.essence_lost(rules).0)
    }

    /// The Essence that implants gone in play have left for new ones to use up before any more
    /// is lost (ruling, user 2026-12-23; Bodyshop p.88).
    pub fn essence_hole(&self, rules: &Rules) -> Essence {
        let career = self.career.as_ref();
        let drained = career.map_or(Essence::default(), Career::essence_drained);
        Essence(self.essence_lost(rules).0 - drained.0 - self.implants_essence(rules).0)
    }

    /// Points of Magic or Resonance gone, one for each started point of Essence
    /// (Core p.250, p.278, GRW p.248, p.276).
    pub fn essence_loss(&self, rules: &Rules) -> u8 {
        self.essence_lost(rules).points_lost()
    }

    /// The part of the loss that comes off a bought rating. It hits what the attribute
    /// has before Karma: the start and the points on it, down to 0 (ruling, user
    /// 2026-12-23); only the maximum falls by all of it. What goes in play comes off the
    /// rating as it is then, see `relive_magic`. So does what magical groups took for good, of
    /// Physical attributes too, but it leaves the maximum.
    pub fn rating_loss(&self, rules: &Rules, attribute: Attribute) -> u8 {
        let loss = self.essence_rating_loss(rules, attribute);
        loss.saturating_add(self.lost_to_groups(attribute))
    }

    /// The points of the attribute that magical groups took for good.
    pub fn lost_to_groups(&self, attribute: Attribute) -> u8 {
        let career = self.career.as_ref();
        career.map_or(0, |career| career.lost_to_groups(attribute))
    }

    fn essence_rating_loss(&self, rules: &Rules, attribute: Attribute) -> u8 {
        if !matches!(attribute, Attribute::Magic | Attribute::Resonance) {
            return 0;
        }
        if let Some(career) = &self.career {
            let created = &career.created;
            let since = self.essence_loss(rules) - created.essence_loss(rules);
            return created.rating_loss(rules, attribute).saturating_add(since);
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

    /// The natural rating, less what was lost; 0 without the attribute.
    pub fn natural(&self, rules: &Rules, attribute: Attribute) -> u8 {
        let bought = self.attributes.get(&attribute).copied().unwrap_or(0);
        bought.saturating_sub(self.rating_loss(rules, attribute))
    }

    /// Buys the attribute up to the natural `rating`, what was lost included.
    pub(crate) fn set_natural(&mut self, rules: &Rules, attribute: Attribute, rating: u8) {
        let bought = rating.saturating_add(self.rating_loss(rules, attribute));
        self.attributes.insert(attribute, bought);
    }

    /// Whether Essence loss leaves no Magic or Resonance to regain: the character is
    /// mundane for good (Core p.278, GRW p.276). Resonance 0 below a higher maximum can be
    /// raised again like Magic, despite Core p.250 / GRW p.248 (ruling, user 2026-12-23; in
    /// play too, 2026-12-27).
    pub(crate) fn burned_out(&self, rules: &Rules) -> bool {
        self.essence_loss(rules) > 0
            && self
                .type_attribute(rules)
                .is_some_and(|a| self.attribute_max(rules, a) == Some(0))
    }

    /// The granted qualities that implants replace.
    pub(super) fn replaced_qualities<'a>(
        &self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = &'a QualityId> {
        // Implants are inert in dracoform (HS p.164).
        let picks = self.gear.iter().filter(|_| !self.shifted);
        let gear = picks.filter_map(|p| p.gear(rules));
        gear.flat_map(|g: &Gear| &g.replaces)
    }

    pub(super) fn essence_report(&self, rules: &Rules, report: &mut CreationReport) {
        let essence = self.essence(rules);
        if essence <= Essence::default() {
            let problem = tr!("Essence: {essence} left, must stay above 0", essence);
            report.errors.add(Area::Essence, problem);
        } else if self.burned_out(rules) {
            let problem = tr!(
                "Essence: burned out at {essence}, mundane for good",
                essence
            );
            report.warnings.add(Area::Essence, problem);
        }
    }
}

/// As Standard and in hundredths of a point.
fn standard_essence(rules: &Rules, pick: &GearPick) -> u32 {
    let Some(gear) = pick.gear(rules) else {
        return 0;
    };
    let parts = match gear.capacity {
        Some(_) => 0,
        None => pick.with.iter().map(|p| standard_essence(rules, p)).sum(),
    };
    gear.essence_at(pick.rating) + parts
}
