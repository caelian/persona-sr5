//! How the character is known: Street Cred, Notoriety and Public Awareness (Core p.368,
//! GRW p.371).

use super::*;
use crate::rules::Stat;

/// Its Notoriety only goes away with the quality (Core p.79, GRW p.89).
static BAD_REP: QualityId = QualityId::new("quality/bad-rep");

/// The Street Cred that has to be given up to remove 1 Notoriety.
pub const CLEARING_COST: i32 = 2;

/// The most Public Awareness of someone erased (RF p.146, SL-DE p.125).
const ERASED_AWARENESS_MAX: i32 = 1;

impl Character {
    /// What the log's entries gave, and what they took.
    fn awarded(&self, of: fn(&Entry) -> i32) -> [(BasePart, i32); 2] {
        let sum = |sign: i32| {
            let log = self.career.iter().flat_map(|career| &career.log);
            let changes = log.map(of).filter(|n| n.signum() == sign);
            changes.fold(0, i32::saturating_add)
        };
        [(BasePart::Awarded, sum(1)), (BasePart::Removed, sum(-1))]
    }

    /// A point for every full 10 Karma earned, with those awarded and given up.
    pub fn street_cred(&self) -> Value<'_> {
        let earned = self.career.as_ref().map_or(0, |c| c.karma_earned() / 10);
        let earned = i32::try_from(earned).unwrap_or(i32::MAX);
        let earned = (BasePart::KarmaEarned, earned);
        reputation(Some(earned), self.awarded(|e| e.street_cred))
    }

    /// Qualities set where it starts, at least at 0; what is awarded comes on top (ruling,
    /// user 2026-12-30).
    pub fn notoriety<'a>(&'a self, rules: &'a Rules) -> Value<'a> {
        let qualities = self.stat_value(rules, Stat::Notoriety).bonuses;
        let start: i32 = qualities.iter().map(|b| b.by).sum();
        Value {
            bonuses: qualities,
            ..reputation(
                Some((BasePart::StartsAtZero, (-start).max(0))),
                self.awarded(|e| e.notoriety),
            )
        }
    }

    pub fn public_awareness<'a>(&'a self, rules: &'a Rules) -> Value<'a> {
        let mut value = Value {
            bonuses: self.stat_value(rules, Stat::PublicAwareness).bonuses,
            ..reputation(None, self.awarded(|e| e.public_awareness))
        };
        let above = i32::from(value.total()) - ERASED_AWARENESS_MAX;
        let erased = self.stat_value(rules, Stat::Erased).bonuses.pop();
        value.bonuses.extend(
            erased
                .filter(|_| above > 0)
                .map(|b| Bonus { by: -above, ..b }),
        );
        value
    }

    /// Whether there is Street Cred to give up, and Notoriety that can go for it.
    pub fn can_clear_name(&self, rules: &Rules) -> bool {
        let notoriety = self.notoriety(rules);
        let stays = notoriety.bonuses.iter();
        let stays = stays.filter(|b| matches!(b.source, Source::Quality(q) if q.id == BAD_REP));
        let stays: i32 = stays.map(|b| b.by).sum();
        // Good qualities may have made up for some of it.
        let start: i32 = notoriety.bonuses.iter().map(|b| b.by).sum();
        self.career.is_some()
            && i32::from(self.street_cred().total()) >= CLEARING_COST
            && i32::from(notoriety.total()) > stays.min(start.max(0))
    }

    /// What Street Cred adds to the limit of Social tests where the character is known.
    pub(super) fn known_by_name(&self) -> Option<Bonus<'_>> {
        let by = self.street_cred().total().into();
        (by > 0).then_some(Bonus {
            kind: BonusKind::Limit,
            scope: Scope::All,
            when: Some("condition/known-by-name"),
            by,
            source: Source::entry(Category::RuleCards, "rule-card/street-cred"),
        })
    }
}

/// A value of these parts, without those that are 0.
fn reputation<'a>(start: Option<(BasePart, i32)>, awarded: [(BasePart, i32); 2]) -> Value<'a> {
    let parts = start.into_iter().chain(awarded);
    Value {
        base: Base::Sum(parts.filter(|(_, n)| *n != 0).collect()),
        bonuses: Vec::new(),
    }
}
