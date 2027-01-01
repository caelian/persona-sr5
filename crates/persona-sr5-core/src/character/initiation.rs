//! Initiation: its grades and what they give (Core p.324-326, GRW p.324-325; SG p.140,
//! SG-DE p.164). Submersion has the same grades for Resonance, which give echoes (Core p.257-258,
//! GRW p.256-257): the price is that of GRW and Kill Code p.106, as Core prints 10 x (grade x 3).

use super::programs::effect_bonuses;
use super::virtual_reality::CONTROL_RIG;
use super::*;
use crate::rules::{Effect, Gear, Metamagic, Spell, Technique};

pub(super) const DANGER_SENSE: &str = "adept-power/danger-sense";

/// The metamagic of Divination like the power.
pub(super) const DIVINED_DANGER_SENSE: &str = "metamagic/danger-sense";

/// The language file of what a grade gives.
pub(crate) fn gift_category(id: &str) -> Category {
    match id.starts_with("echo/") {
        true => Category::Echoes,
        false => Category::Metamagics,
    }
}

impl Metamagic {
    pub fn category(&self) -> Category {
        gift_category(&self.id)
    }

    fn gear<'a>(&self, rules: &'a Rules) -> Option<&'a Gear> {
        let id = self.gear.as_ref()?;
        rules.gear.iter().find(|g| g.id == *id)
    }

    /// The program it copies.
    fn program<'a>(&self, rules: &'a Rules) -> Option<&'a Gear> {
        self.gear(rules).filter(|g| g.is_program())
    }

    /// The effects of the item it stands for; a value per level is per grade that gave it.
    pub fn copied_effects<'a>(&self, rules: &'a Rules) -> &'a [Effect] {
        self.gear(rules).map_or(&[], |g| &g.effects)
    }

    /// Ids of what the program it copies does besides.
    pub fn features<'a>(&self, rules: &'a Rules) -> &'a [String] {
        self.program(rules).map_or(&[], |g| &g.features)
    }
}

impl Initiation {
    pub fn category(&self) -> Category {
        gift_category(&self.metamagic)
    }

    /// What takes how many percent off the Karma. Schooling is for initiation only.
    pub fn percent_off(&self, rules: &Rules) -> u32 {
        let usual = rules.creation.initiation_discount_percent;
        let discounts = match self.category() {
            Category::Echoes => [
                (self.group, usual),
                (self.ordeal, rules.creation.submersion_task_percent),
                (false, 0),
            ],
            _ => [self.group, self.ordeal, self.schooling].map(|has| (has, usual)),
        };
        let discounts = discounts.into_iter().filter(|(has, _)| *has);
        discounts.map(|(_, percent)| u32::from(percent)).sum()
    }

    /// The discounts are added up and the total is rounded up (ruling, user 2026-12-27).
    pub fn karma(&self, rules: &Rules, grade: u8) -> u32 {
        let costs = &rules.creation;
        let full = u32::from(costs.initiation_base)
            + u32::from(costs.initiation_per_grade) * u32::from(grade);
        (full * 100u32.saturating_sub(self.percent_off(rules))).div_ceil(100)
    }

    pub fn nuyen(&self, rules: &Rules) -> u32 {
        match self.schooling {
            true => rules.creation.initiation_schooling_nuyen,
            false => 0,
        }
    }

    pub fn metamagic<'a>(&self, rules: &'a Rules) -> Option<&'a Metamagic> {
        let mut all = rules.metamagics.iter().chain(&rules.echoes);
        all.find(|m| m.id == self.metamagic)
    }
}

impl Character {
    pub fn initiations(&self) -> &[Initiation] {
        self.magic.as_ref().map_or(&[], |m| &m.initiations)
    }

    /// Of initiation, or of submersion.
    pub fn initiate_grade(&self) -> u8 {
        u8::try_from(self.initiations().len()).unwrap_or(u8::MAX)
    }

    fn metamagics<'a>(&self, rules: &'a Rules) -> impl Iterator<Item = &'a Metamagic> {
        self.initiations().iter().filter_map(|i| i.metamagic(rules))
    }

    /// Whether the character's grades are of submersion.
    pub fn submerges(&self, rules: &Rules) -> bool {
        self.magic_attribute(rules) == Some(Attribute::Resonance)
    }

    /// Where problems with the grades belong.
    fn grade_area(&self, rules: &Rules) -> Area {
        match self.submerges(rules) {
            true => Area::Resonance,
            false => Area::Magic,
        }
    }

    /// What a grade can give the character at all.
    pub fn gifts_of_grades<'a>(&self, rules: &'a Rules) -> &'a [Metamagic] {
        match self.submerges(rules) {
            true => &rules.echoes,
            false => &rules.metamagics,
        }
    }

    /// The Rating at which echoes stand for the item; 0 for none.
    pub(super) fn echoed_rating(&self, rules: &Rules, gear: &str) -> u8 {
        let echoed = self.metamagics(rules);
        let echoed = echoed.filter(|m| m.gear.as_deref() == Some(gear));
        u8::try_from(echoed.count()).unwrap_or(u8::MAX)
    }

    /// What the echoes add to `to` for the living persona, the programs they copy included.
    pub(super) fn echo_bonuses<'a>(&self, rules: &'a Rules, to: BonusTo) -> Vec<Bonus<'a>> {
        let echoes = self.metamagics(rules).flat_map(|m| {
            let program = m.program(rules).map_or(&[][..], |g| &g.effects);
            let source = Source::entry(m.category(), &m.id);
            let effects = m.effects.iter().chain(program);
            effects.map(move |effect| (effect, source))
        });
        effect_bonuses(echoes, to)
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

    /// The effects of the metamagics and echoes, but those that only the living persona has, and of
    /// the enchantments and enhancements learned.
    pub(super) fn initiate_effects<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> Vec<(&'a [Effect], Source<'a>)> {
        let Some(magic) = &self.magic else {
            return Vec::new();
        };
        let grade = self.initiate_grade();
        let metamagics = self.metamagics(rules);
        let metamagics = metamagics.map(|m| (&*m.effects, m.category(), &*m.id));
        let known = |category, all: &'a [Technique], ids: &'a [String]| {
            let known = all.iter().filter(move |t| ids.contains(&t.id));
            known.map(move |t| (&*t.effects, category, &*t.id))
        };
        metamagics
            .chain(known(
                Category::Enchantments,
                &rules.enchantments,
                &magic.enchantments,
            ))
            .chain(known(
                Category::Enhancements,
                &rules.enhancements,
                &magic.enhancements,
            ))
            .map(|(effects, category, id)| (effects, Source::learned(category, id, grade)))
            .chain(self.echoed_control_rig(rules))
            .collect()
    }

    /// The echo that works like a control rig, for the ratings above that of a real one.
    fn echoed_control_rig<'a>(&self, rules: &'a Rules) -> Option<(&'a [Effect], Source<'a>)> {
        let real = self.control_rigs(rules).filter_map(|p| p.rating).max();
        let more = self.echoed_rating(rules, CONTROL_RIG);
        let more = more.saturating_sub(real.unwrap_or(0));
        let mut echoes = self.metamagics(rules);
        let echo = echoes.find(|m| m.gear.as_deref() == Some(CONTROL_RIG));
        let echo = echo.filter(|_| more > 0)?;
        let source = Source::learned(echo.category(), &echo.id, more);
        Some((&echo.gear(rules)?.effects, source))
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
        let attribute = self.magic_attribute(rules);
        let Some(attribute) = attribute.filter(|_| self.magic.is_some()) else {
            return Some(tr!("only the Awakened initiate"));
        };
        let submerges = attribute == Attribute::Resonance;
        if !self.may_have_initiations(rules) {
            return Some(match submerges {
                true => tr!("submersion is for play, not for creation"),
                false => tr!("initiation is for play, not for creation"),
            });
        }
        let highest = self.initiate_grade() >= self.natural(rules, attribute);
        highest.then_some(match submerges {
            true => tr!("the submersion grade can't be higher than Resonance"),
            false => tr!("the initiate grade can't be higher than Magic"),
        })
    }

    /// How many grades gave it.
    pub fn times_learned(&self, metamagic: &Metamagic) -> u8 {
        let given = self.initiations().iter();
        let given = given.filter(|i| i.metamagic == metamagic.id);
        u8::try_from(given.count()).unwrap_or(u8::MAX)
    }

    /// Whether the next grade may give it.
    pub fn may_learn_metamagic(&self, rules: &Rules, metamagic: &Metamagic) -> bool {
        let mut gifts = self.gifts_of_grades(rules).iter();
        self.times_learned(metamagic) < metamagic.times
            && gifts.any(|m| m.id == metamagic.id)
            && self.meets_requires(rules, metamagic.requires.as_ref())
    }

    /// Unknown metamagics and echoes, and those learned too often.
    pub(super) fn check_initiations(&self, rules: &Rules, errors: &mut Vec<Problem>) {
        let initiations = self.initiations();
        for (i, initiation) in initiations.iter().enumerate() {
            let echo = initiation.category() == Category::Echoes;
            let (area, name) = match echo {
                true => (Area::Resonance, tr!("echo")),
                false => (Area::Magic, tr!("metamagic")),
            };
            let name = format!("{name} `{}`", initiation.metamagic);
            let Some(metamagic) = initiation.metamagic(rules) else {
                errors.add(area, tr!("unknown {name}", name));
                continue;
            };
            let before = initiations[..i].iter();
            let before = before.filter(|b| b.metamagic == metamagic.id).count();
            match metamagic.times {
                times if before < usize::from(times) => {}
                1 => errors.add(area.clone(), tr!("{name}: listed twice", name)),
                max => errors.add(area.clone(), tr!("{name}: at most {max} times", name, max)),
            }
            if echo && initiation.schooling {
                errors.add(area, tr!("{name}: no schooling for submersion", name));
            }
        }
    }

    /// Whether there may be initiations at all, and as many, with what they gave.
    pub(super) fn initiation_report(&self, rules: &Rules, who: &str, errors: &mut Vec<Problem>) {
        let grade = self.initiate_grade();
        if grade == 0 {
            return;
        }
        let area = self.grade_area(rules);
        let Some(attribute) = self.magic_attribute(rules) else {
            errors.add(area, tr!("initiation: not available to {who}", who));
            return;
        };
        let submerges = self.submerges(rules);
        if !self.may_have_initiations(rules) {
            let text = match submerges {
                true => tr!("submersion: not at creation"),
                false => tr!("initiation: not at creation"),
            };
            errors.add(area.clone(), text);
        }
        let max = self.natural(rules, attribute);
        if grade > max {
            let text = match submerges {
                true => tr!(
                    "submersion grade: {grade}, at most Resonance {max}",
                    grade,
                    max
                ),
                false => tr!("initiate grade: {grade}, at most Magic {max}", grade, max),
            };
            errors.add(area.clone(), text);
        }
        let career = self.career.as_ref();
        let kept = career.map_or(Vec::new(), |c| c.kept_ways(rules));
        for (i, initiation) in self.initiations().iter().enumerate() {
            let Some(metamagic) = initiation.metamagic(rules) else {
                continue;
            };
            let mut gifts = self.gifts_of_grades(rules).iter();
            let fits = gifts.any(|m| m.id == metamagic.id);
            let requires = metamagic.requires.as_ref();
            let terms = Terms {
                initiations: Some(&self.initiations()[..i]),
                ways: kept.get(i).map_or(&[], Vec::as_slice),
                ..Terms::default()
            };
            if !fits || requires.is_some_and(|r| !self.meets(rules, r, terms)) {
                let kind = match initiation.category() {
                    Category::Echoes => tr!("echo"),
                    _ => tr!("metamagic"),
                };
                let id = &initiation.metamagic;
                let text = tr!("{kind} `{id}`: requirements not met", kind, id);
                errors.add(area.clone(), text);
            }
        }
    }
}
