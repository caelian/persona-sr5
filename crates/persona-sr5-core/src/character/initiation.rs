//! Initiation: its grades and what they give (Core p.324-326, GRW p.324-325; SG p.140,
//! SG-DE p.164).

use super::*;
use crate::rules::{Effect, Metamagic, Spell, Technique};

pub(super) const DANGER_SENSE: &str = "adept-power/danger-sense";

/// The metamagic of Divination like the power.
pub(super) const DIVINED_DANGER_SENSE: &str = "metamagic/danger-sense";

impl Initiation {
    /// The discounts are added up and the total is rounded up (ruling, user 2026-12-27).
    pub fn karma(&self, rules: &Rules, grade: u8) -> u32 {
        let costs = &rules.creation;
        let full = u32::from(costs.initiation_base)
            + u32::from(costs.initiation_per_grade) * u32::from(grade);
        let discounts = [self.group, self.ordeal, self.schooling].map(u32::from);
        let off = discounts.iter().sum::<u32>() * u32::from(costs.initiation_discount_percent);
        (full * 100u32.saturating_sub(off)).div_ceil(100)
    }

    pub fn nuyen(&self, rules: &Rules) -> u32 {
        match self.schooling {
            true => rules.creation.initiation_schooling_nuyen,
            false => 0,
        }
    }

    pub fn metamagic<'a>(&self, rules: &'a Rules) -> Option<&'a Metamagic> {
        rules.metamagics.iter().find(|m| m.id == self.metamagic)
    }
}

impl Character {
    pub fn initiations(&self) -> &[Initiation] {
        self.magic.as_ref().map_or(&[], |m| &m.initiations)
    }

    pub fn initiate_grade(&self) -> u8 {
        u8::try_from(self.initiations().len()).unwrap_or(u8::MAX)
    }

    fn metamagics<'a>(&self, rules: &'a Rules) -> impl Iterator<Item = &'a Metamagic> {
        self.initiations().iter().filter_map(|i| i.metamagic(rules))
    }

    /// Power Points taken instead of a metamagic.
    pub(super) fn initiation_points(&self, rules: &Rules) -> u8 {
        let points = self.metamagics(rules).filter(|m| m.power_point);
        u8::try_from(points.count()).unwrap_or(u8::MAX)
    }

    /// Whether the metamagic Danger Sense counts rather than the power: only the higher of the
    /// two does (SG p.147, SG-DE p.172).
    pub(super) fn divines_danger(&self, powers: &[ActivePower]) -> bool {
        let mut learned = self.initiations().iter();
        let sensed = powers.iter().filter(|p| p.pick.id == DANGER_SENSE);
        let sensed: u8 = sensed.filter_map(|p| p.level).sum();
        learned.any(|i| i.metamagic == DIVINED_DANGER_SENSE) && self.initiate_grade() > sensed
    }

    /// The effects of the metamagics and of the enchantments and enhancements learned.
    pub(super) fn initiate_effects<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> Vec<(&'a [Effect], Source<'a>)> {
        let Some(magic) = &self.magic else {
            return Vec::new();
        };
        let grade = self.initiate_grade();
        let metamagics = self.metamagics(rules);
        let metamagics = metamagics.map(|m| (&*m.effects, "metamagics", &*m.id));
        let known = |category, all: &'a [Technique], ids: &'a [String]| {
            let known = all.iter().filter(move |t| ids.contains(&t.id));
            known.map(move |t| (&*t.effects, category, &*t.id))
        };
        metamagics
            .chain(known(
                "enchantments",
                &rules.enchantments,
                &magic.enchantments,
            ))
            .chain(known(
                "enhancements",
                &rules.enhancements,
                &magic.enhancements,
            ))
            .map(|(effects, category, id)| (effects, Source::learned(category, id, grade)))
            .collect()
    }

    /// The types of spirits one can summon besides the tradition's.
    pub fn further_spirits<'a>(&self, rules: &'a Rules) -> Vec<&'a str> {
        self.further_spirits_beside(rules, None)
    }

    /// The same without those chosen for the quality at `except`.
    pub(super) fn further_spirits_beside<'a>(
        &self,
        rules: &'a Rules,
        except: Option<usize>,
    ) -> Vec<&'a str> {
        let learned = self.metamagics(rules);
        let learned = learned.filter_map(|m| m.spirit.as_deref());
        learned.chain(self.chosen_spirits(rules, except)).collect()
    }

    /// Added to the Force for the Drain of the spell, cast with Spellcasting.
    pub fn spellcasting_drain(&self, rules: &Rules, spell: &Spell) -> i8 {
        let learned = self.metamagics(rules);
        let drain = learned.fold(spell.drain, |drain, m| drain.saturating_add(m.drain));
        drain.saturating_add(self.stricture_drain())
    }

    /// The same for the spell as a preparation, which no metamagic makes easier.
    pub fn preparation_drain(&self, spell: &Spell) -> i8 {
        spell.drain.saturating_add(self.stricture_drain())
    }

    /// The rituals that grades gave, which cost nothing more.
    pub fn given_rituals(&self, rules: &Rules) -> Vec<RitualPick> {
        let given = self.metamagics(rules).filter_map(|m| m.ritual.clone());
        given.map(|id| RitualPick { id, detail: None }).collect()
    }

    /// All rituals the character knows, those that grades gave first.
    pub fn rituals(&self, rules: &Rules) -> Vec<RitualPick> {
        let learned = self.magic.iter().flat_map(|m| &m.rituals).cloned();
        self.given_rituals(rules)
            .into_iter()
            .chain(learned)
            .collect()
    }

    /// Whether there may be initiations now: always in play, at creation by the play level.
    pub fn may_have_initiations(&self, rules: &Rules) -> bool {
        self.career.is_some()
            || self
                .level_rules(rules)
                .map_or(rules.point_buy.initiation, |l| l.initiation)
    }

    /// Why the character can't reach another grade now, if so.
    pub fn initiation_problem(&self, rules: &Rules) -> Option<&'static str> {
        if self.magic.is_none() || self.magic_attribute(rules) != Some(Attribute::Magic) {
            return Some(tr!("only the Awakened initiate"));
        }
        if !self.may_have_initiations(rules) {
            return Some(tr!("initiation is for play, not for creation"));
        }
        (self.initiate_grade() >= self.natural(rules, Attribute::Magic))
            .then_some(tr!("the initiate grade can't be higher than Magic"))
    }

    /// Whether the next grade may give it.
    pub fn may_learn_metamagic(&self, rules: &Rules, metamagic: &Metamagic) -> bool {
        let known = |i: &Initiation| i.metamagic == metamagic.id;
        (metamagic.repeatable || !self.initiations().iter().any(known))
            && self.meets_requires(rules, metamagic.requires.as_ref())
    }

    /// Unknown metamagics, and those learned twice.
    pub(super) fn check_initiations(&self, rules: &Rules, errors: &mut Vec<Problem>) {
        let initiations = self.initiations();
        for (i, initiation) in initiations.iter().enumerate() {
            let name = tr!("metamagic `{id}`", id = initiation.metamagic);
            let Some(metamagic) = initiation.metamagic(rules) else {
                errors.add(Area::Magic, tr!("unknown {name}", name));
                continue;
            };
            let mut before = initiations[..i].iter();
            if !metamagic.repeatable && before.any(|b| b.metamagic == metamagic.id) {
                errors.add(Area::Magic, tr!("{name}: listed twice", name));
            }
        }
    }

    /// Whether there may be initiations at all, and as many, with what they gave.
    pub(super) fn initiation_report(&self, rules: &Rules, who: &str, errors: &mut Vec<Problem>) {
        let grade = self.initiate_grade();
        if grade == 0 {
            return;
        }
        if self.magic_attribute(rules) != Some(Attribute::Magic) {
            errors.add(Area::Magic, tr!("initiation: not available to {who}", who));
            return;
        }
        if !self.may_have_initiations(rules) {
            errors.add(Area::Magic, tr!("initiation: not at creation"));
        }
        let max = self.natural(rules, Attribute::Magic);
        if grade > max {
            errors.add(
                Area::Magic,
                tr!("initiate grade: {grade}, at most Magic {max}", grade, max),
            );
        }
        let career = self.career.as_ref();
        let kept = career.map_or(Vec::new(), |c| c.kept_ways(rules));
        for (i, initiation) in self.initiations().iter().enumerate() {
            let requires = initiation
                .metamagic(rules)
                .and_then(|m| m.requires.as_ref());
            let terms = Terms {
                initiations: Some(&self.initiations()[..i]),
                ways: kept.get(i).map_or(&[], Vec::as_slice),
                ..Terms::default()
            };
            if requires.is_some_and(|r| !self.meets(rules, r, terms)) {
                let (kind, id) = (tr!("metamagic"), &initiation.metamagic);
                let text = tr!("{kind} `{id}`: requirements not met", kind, id);
                errors.add(Area::Magic, text);
            }
        }
    }
}
