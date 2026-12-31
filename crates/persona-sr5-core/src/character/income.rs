//! What qualities pay every month: a day job, and a trust fund with its lifestyle.

use super::*;
use crate::rules::{Fund, Stat};

impl Character {
    /// What the day job pays a month, with what fame multiplies it by (RF p.146-147 and p.154,
    /// SL-DE p.123-124 and p.132).
    pub fn salary(&self, rules: &Rules) -> u32 {
        let of = |stat| u32::try_from(self.stat_bonus(rules, stat)).unwrap_or(0);
        of(Stat::Salary).saturating_mul(of(Stat::SalaryFactor).max(1))
    }

    /// The trust fund, and the quality it comes from.
    pub fn trust_fund<'a>(&'a self, rules: &'a Rules) -> Option<(&'a Fund, Source<'a>)> {
        let mut found = None;
        self.each_effect(rules, |effect, source| {
            if let Effect::TrustFund(funds) = effect
                && let Source::Quality(pick) = source
            {
                let fund = pick.parts.values().find_map(|option| funds.get(option));
                found = found.or(fund.map(|fund| (fund, source)));
            }
        });
        found
    }

    /// The place of the home that the trust fund pays for: the first of its lifestyle that isn't
    /// shared (RF p.151, SL-DE p.129).
    pub fn trust_home(&self, rules: &Rules) -> Option<usize> {
        let (fund, _) = self.trust_fund(rules)?;
        let paid = |p: &LifestylePick| p.id == fund.lifestyle && p.people == 1 && !p.permanent;
        self.lifestyles.iter().position(paid)
    }
}
