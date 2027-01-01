//! How long it took to learn what Karma bought (Core p.105-107, GRW p.105-106).

use super::*;
use crate::rules::{SkillCategory, Trained};

const WEEK: u32 = 7;
/// The books leave the length of a month open.
const MONTH: u32 = 30;

impl Entry {
    /// "6 weeks", "2 days" or "12 days / hits"; none for what takes no training. An initiation
    /// takes as long as its Extended Test (Core p.325; GRW p.324 names no time), and no book names
    /// a time for submersion.
    pub fn training_text(&self) -> Option<String> {
        if let Some(Advance::Initiation { grade, initiation }) = &self.advance
            && initiation.category() == Category::Metamagics
        {
            return Some(tr!("Arcana + Intuition [Astral] ({grade}, 1 month)", grade));
        }
        let days = self.training;
        let tested = self.advance.as_ref().is_some_and(Advance::is_tested);
        match days {
            0 => None,
            _ if tested => Some(tr!("{days} days / hits", days)),
            1 => Some(tr!("1 day").to_owned()),
            WEEK => Some(tr!("1 week").to_owned()),
            _ if days.is_multiple_of(WEEK) => Some(tr!("{weeks} weeks", weeks = days / WEEK)),
            _ => Some(tr!("{days} days", days)),
        }
    }
}

impl Advance {
    /// Whether the hits of a test divide the time (Core p.252, p.299 / GRW p.250, p.298).
    fn is_tested(&self) -> bool {
        matches!(
            self,
            Advance::Spell { .. }
                | Advance::Preparation { .. }
                | Advance::Ritual { .. }
                | Advance::Enchantment { .. }
                | Advance::ComplexForm { .. }
        )
    }

    /// Days it takes everyone.
    fn training(&self) -> u32 {
        match self {
            // Edge takes no time.
            Advance::Attribute {
                attribute: Attribute::Edge,
                ..
            } => 0,
            Advance::Attribute { rating, .. } => u32::from(*rating) * WEEK,
            Advance::Skill { rating, .. } | Advance::Knowledge { rating, .. } => {
                let unit = match rating {
                    0..=4 => 1,
                    5..=8 => WEEK,
                    9.. => 2 * WEEK,
                };
                u32::from(*rating) * unit
            }
            Advance::SkillGroup { rating, .. } => u32::from(*rating) * 2 * WEEK,
            Advance::Specialization { .. } | Advance::KnowledgeSpecialization { .. } => MONTH,
            // As long as a new skill (SG p.139, SG-DE p.163).
            Advance::Enhancement { .. } => 1,
            _ if self.is_tested() => 12,
            _ => 0,
        }
    }

    /// Whether an effect on the training for `what` is about it.
    fn is_among(&self, rules: &Rules, learner: &Character, what: &Trained) -> bool {
        // The members of a group are alike in all that is asked here.
        let skill = match self {
            Advance::Skill { id, .. } | Advance::Specialization { skill: id, .. } => {
                rules.skills.iter().find(|s| s.id == *id)
            }
            Advance::SkillGroup { id, .. } => rules.members(id).next(),
            _ => None,
        };
        match what {
            Trained::Ratings => !self.is_tested(),
            Trained::Attributes(kind) => matches!(self, Advance::Attribute { attribute, .. }
                if kind.attributes().contains(attribute)),
            Trained::Group(group) => skill.is_some_and(|s| s.group.as_ref() == Some(group)),
            Trained::Languages => matches!(self, Advance::Knowledge { name, .. }
                if learner.knowledge.iter()
                    .any(|k| k.name == *name && k.kind == KnowledgeKind::Language)),
            Trained::Magic => match self {
                Advance::Attribute { attribute, .. } => *attribute == Attribute::Magic,
                Advance::Spell { .. }
                | Advance::Preparation { .. }
                | Advance::Ritual { .. }
                | Advance::Enchantment { .. } => true,
                _ => skill.is_some_and(|s| s.category == SkillCategory::Magical),
            },
        }
    }
}

impl Character {
    /// Writes the time to the entries that have none yet: it stays as it was then, like the
    /// price.
    pub(super) fn log_training(&mut self, rules: &Rules) {
        let Some(mut career) = self.career.take() else {
            return;
        };
        for entry in &mut career.log {
            if let Some(advance) = &entry.advance
                && entry.training == 0
            {
                entry.training = self.training(rules, advance);
            }
        }
        self.career = Some(career);
    }

    /// Days, with what changes them added up and rounded up (GRW p.95).
    fn training(&self, rules: &Rules, advance: &Advance) -> u32 {
        let days = advance.training();
        if days == 0 {
            return 0;
        }
        let mut percent = 100;
        self.each_effect(rules, |effect, _| {
            if let Effect::Training { of, percent: by } = effect
                && advance.is_among(rules, self, of)
            {
                percent += by;
            }
        });
        (days * u32::try_from(percent).unwrap_or(0)).div_ceil(100)
    }
}
