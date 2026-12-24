use super::gear::total;
use super::*;
use crate::rules::{Lifestyle, LifestyleOption};

/// Paying for this many months at once buys a lifestyle for good (Core p.370, GRW p.375).
pub const PERMANENT_MONTHS: u8 = 100;

/// More of the cost for each person besides the first, in percent (Core p.371, GRW p.375).
const PERCENT_PER_PERSON: i64 = 10;

/// What a month's cost is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CostPart<'a> {
    /// The lifestyle by itself; the character may have to pay for a higher one.
    Lifestyle(&'a str),
    Option(&'a str),
    /// For everyone who lives there besides the first.
    People,
    /// What the others pay.
    Others,
    /// What the character pays more than others.
    Own(Source<'a>),
}

/// What a lifestyle costs the character.
#[derive(Debug, PartialEq)]
pub struct LifestyleCost<'a> {
    /// Nuyen a month; together they are `month`.
    pub parts: Vec<(CostPart<'a>, i64)>,
    pub month: u32,
    /// For all months paid.
    pub total: u32,
}

impl LifestylePick {
    pub fn lifestyle<'a>(&self, rules: &'a Rules) -> Option<&'a Lifestyle> {
        rules.lifestyles.iter().find(|l| l.id == self.id)
    }

    /// The months paid for.
    pub fn months_paid(&self) -> u8 {
        if self.permanent {
            PERMANENT_MONTHS
        } else {
            self.months
        }
    }

    pub(super) fn problems(&self, rules: &Rules) -> Vec<String> {
        let name = format!("lifestyle `{}`", self.id);
        let Some(lifestyle) = self.lifestyle(rules) else {
            return vec![format!("unknown {name}")];
        };
        let mut problems = Vec::new();
        if self.months == 0 {
            problems.push("needs a month at least".to_owned());
        }
        if self.people == 0 {
            problems.push("needs someone to live there".to_owned());
        }
        if lifestyle.no_options && !self.options.is_empty() {
            problems.push("takes no options".to_owned());
        }
        for (i, id) in self.options.iter().enumerate() {
            if option(rules, id).is_none() {
                problems.push(format!("unknown lifestyle option `{id}`"));
            } else if self.options[..i].contains(id) {
                problems.push(format!("lifestyle option `{id}` listed twice"));
            }
        }
        problems.iter().map(|p| format!("{name}: {p}")).collect()
    }
}

fn option<'a>(rules: &'a Rules, id: &str) -> Option<&'a LifestyleOption> {
    rules.lifestyle_options.iter().find(|o| o.id == *id)
}

/// Rounded up.
fn share(amount: i64, of: i64) -> i64 {
    (amount + of - 1).div_euclid(of)
}

impl Character {
    /// What each lifestyle costs, in their order. All percentages are of the lifestyle's own
    /// cost and add up (ruling, user 2026-12-24). A team's surcharge is on the options too,
    /// then the cost is split; what the character pays more is on the own share only
    /// (Hard Targets p.139-140).
    pub fn lifestyle_costs<'a>(&'a self, rules: &'a Rules) -> Vec<LifestyleCost<'a>> {
        let higher = self.modifier(rules, |stat, _| i32::from(*stat == Stat::LifestyleLevel));
        let surcharges = self.lifestyle_effects(rules, &Stat::LifestyleCost);
        let cost = |pick: &'a LifestylePick| {
            let Some(chosen) = pick.lifestyle(rules) else {
                return LifestyleCost {
                    parts: Vec::new(),
                    month: 0,
                    total: 0,
                };
            };
            let next = |l: &Lifestyle| {
                let next = l.next.as_ref()?;
                rules.lifestyles.iter().find(|l| l.id == *next)
            };
            // The highest one has none above it.
            let paid = (0..higher).fold(chosen, |l, _| next(l).unwrap_or(l));
            let base = i64::from(paid.cost);
            let options = pick.options.iter().filter_map(|id| option(rules, id));
            let options = options.map(|o| {
                let adds = base * i64::from(o.percent) / 100 + i64::from(o.cost);
                (CostPart::Option(&o.id), adds)
            });
            let mut parts = vec![(CostPart::Lifestyle(&paid.id), base)];
            parts.extend(options);
            let people = i64::from(pick.people.max(1));
            let sum = |parts: &[(CostPart, i64)]| parts.iter().map(|(_, n)| n).sum::<i64>();
            if people > 1 {
                let more = sum(&parts) * PERCENT_PER_PERSON * (people - 1);
                parts.push((CostPart::People, share(more, 100)));
                let all = sum(&parts);
                parts.push((CostPart::Others, share(all, people) - all));
            }
            let own = surcharges.iter();
            parts.extend(own.map(|(source, percent)| {
                let adds = share(base * i64::from(*percent), 100 * people);
                (CostPart::Own(*source), adds)
            }));
            parts.retain(|(part, n)| *n != 0 || matches!(part, CostPart::Lifestyle(_)));
            let month = u32::try_from(sum(&parts).max(0)).unwrap_or(u32::MAX);
            LifestyleCost {
                parts,
                month,
                total: month.saturating_mul(pick.months_paid().into()),
            }
        };
        self.lifestyles.iter().map(cost).collect()
    }

    /// The nuyen of all lifestyles, for all months paid.
    pub fn lifestyle_nuyen(&self, rules: &Rules) -> u32 {
        total(self.lifestyle_costs(rules).iter().map(|c| c.total))
    }

    /// What costs nuyen every month besides the lifestyles, such as the food of symbiotes. It
    /// belongs to no lifestyle, and any that is High or better covers it (Core p.460, GRW p.466;
    /// user 2026-12-24). A new character pays the first month.
    pub fn upkeep<'a>(&'a self, rules: &'a Rules) -> Vec<(Source<'a>, u32)> {
        let mut picks = self.lifestyles.iter().filter_map(|p| p.lifestyle(rules));
        if picks.any(|l| l.covers_upkeep) {
            return Vec::new();
        }
        let costs = self.lifestyle_effects(rules, &Stat::Upkeep).into_iter();
        costs.map(|(s, n)| (s, n.unsigned_abs())).collect()
    }

    /// What changes the stat, and by how much.
    fn lifestyle_effects<'a>(&'a self, rules: &'a Rules, wanted: &Stat) -> Vec<(Source<'a>, i32)> {
        let mut found = Vec::new();
        self.each_effect(rules, |effect, source| {
            if let Effect::Modify { stat, .. } = effect
                && stat == wanted
                && let Some(bonus) = SourceBonus::of(effect, source)
            {
                found.push((source, bonus.by));
            }
        });
        found
    }

    /// Everyone needs one (Core p.369, GRW p.372), even if it is only the street.
    pub(super) fn lifestyle_report(&self, report: &mut CreationReport) {
        if self.lifestyles.is_empty() {
            report.warnings.push("lifestyle: none chosen".to_owned());
        }
    }
}
