use super::*;
use crate::rules::{Addiction, Addictive};

/// The most weeks in a row of using something addictive without an Addiction Test, plus its
/// Rating (Core p.414, GRW p.416).
const WEEKS: u32 = 11;

/// Something the character is addicted to or uses at the risk of it, Core p.77, p.414-415,
/// GRW p.88, p.416-417.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Habit<'a> {
    /// The id of an item or an `addictions` entry, or what the player calls it.
    pub of: &'a str,
    /// The quality of those who are addicted.
    pub pick: Option<&'a QualityPick>,
    /// Absent where the books name none and nothing is chosen.
    pub kind: Option<Dependency>,
    pub rating: Option<u32>,
    pub threshold: Option<u8>,
}

impl Habit<'_> {
    /// How many weeks in a row of use lead to an Addiction Test.
    pub fn weeks(&self) -> Option<u32> {
        Some(WEEKS.saturating_sub(self.rating?).max(1))
    }
}

impl QualityPick {
    /// The kind of the addiction.
    pub fn depends(&self, rules: &Rules) -> Option<Dependency> {
        let known = self.detail.as_ref().and_then(Picked::id);
        let known = known.and_then(|of| addiction(rules, of));
        known.and_then(|a| a.kind).or(self.dependency)
    }
}

impl Character {
    /// How addictive the item or `addictions` entry is; anything else has no values.
    pub fn habit<'a>(&self, rules: &Rules, of: &'a str) -> Habit<'a> {
        let known = addiction(rules, of);
        let foci = addictive(rules, of).is_some_and(|a| a.foci);
        Habit {
            of,
            pick: None,
            kind: known.and_then(|a| a.kind),
            rating: if foci {
                Some(self.foci(rules).active_force).filter(|force| *force > 0)
            } else {
                known.and_then(|a| a.rating).map(u32::from)
            },
            threshold: known.map(|a| a.threshold),
        }
    }

    /// The addiction, if the quality is one.
    pub fn addiction<'a>(&self, rules: &Rules, pick: &'a QualityPick) -> Option<Habit<'a>> {
        let quality = rules.qualities.iter().find(|q| q.id == pick.id)?;
        let listed = pick.detail.as_ref().and_then(Picked::id);
        chooses_dependency(&quality.effects).then(|| Habit {
            pick: Some(pick),
            kind: pick.depends(rules),
            of: pick.detail.as_ref().map_or("", Picked::stored),
            ..self.habit(rules, listed.unwrap_or_default())
        })
    }

    /// The addictions, then what else the character has that is addictive, each once.
    pub fn habits<'a>(&'a self, rules: &'a Rules) -> Vec<Habit<'a>> {
        let qualities = self.qualities.iter();
        let mut habits: Vec<_> = qualities
            .filter_map(|pick| self.addiction(rules, pick))
            .collect();
        let addictive = |p: &&GearPick| p.gear(rules).is_some_and(|g| g.addiction.is_some());
        let gear = self.gear.iter().flat_map(GearPick::all);
        let gear = gear.filter(|p| !p.stowed).filter(addictive);
        let foci = rules.addictions.iter().filter(|a| a.foci);
        let foci = foci.filter(|_| self.risks_focus_addiction(rules));
        for of in gear.map(|p| &p.id).chain(foci.map(|a| &a.id)) {
            if habits.iter().all(|h| h.of != of) {
                habits.push(self.habit(rules, of));
            }
        }
        habits
    }

    /// The dice of its Addiction Test, or of one for each kind; of both where the kind is open.
    pub fn addiction_pools<'a>(
        &'a self,
        rules: &'a Rules,
        habit: &Habit,
    ) -> Vec<(Dependency, DicePool<'a>)> {
        let resonance = addictive(rules, habit.of).is_some_and(|a| a.resonance)
            && self.magic_attribute(rules) == Some(Attribute::Resonance);
        let tests = habit.kind.unwrap_or(Dependency::Both).tests().iter();
        let pools = tests.map(|(kind, test)| {
            let mut pool = self.test_pool(rules, *test);
            if resonance {
                pool.base.push(self.part(rules, Attribute::Resonance));
            }
            (*kind, pool)
        });
        pools.collect()
    }

    /// The same for its Withdrawal Test, an Addiction Test with what withdrawal takes off
    /// (ruling, user 2026-12-25).
    pub fn withdrawal_pools<'a>(
        &'a self,
        rules: &'a Rules,
        habit: &Habit,
    ) -> Vec<(Dependency, DicePool<'a>)> {
        let mut pools = self.addiction_pools(rules, habit);
        for bonus in pools.iter_mut().flat_map(|(_, pool)| &mut pool.bonuses) {
            if let (Source::Quality(source), Some(pick)) = (bonus.source, habit.pick)
                && std::ptr::eq(source, pick)
            {
                bonus.when = None;
            }
        }
        pools
    }
}

fn addictive<'a>(rules: &'a Rules, id: &str) -> Option<&'a Addictive> {
    rules.addictions.iter().find(|a| a.id == id)
}

fn addiction(rules: &Rules, id: &str) -> Option<Addiction> {
    let gear = rules.gear.iter().find(|g| g.id == id);
    let gear = gear.and_then(|g| g.addiction);
    gear.or_else(|| addictive(rules, id).map(|a| a.addiction))
}
