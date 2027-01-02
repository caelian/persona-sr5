use super::gear::Hosted;
use super::*;
use crate::rules::Ritual;

impl Character {
    /// The magic type's special attribute; `None` if mundane, burned out included, or
    /// the type is unknown.
    pub fn magic_attribute(&self, rules: &Rules) -> Option<Attribute> {
        self.type_attribute(rules)
            .filter(|_| !self.burned_out(rules))
    }

    /// Whether the character can project astrally: only full magicians, neither adepts, mystic
    /// adepts nor aspected magicians (Core p.69).
    pub(super) fn can_project(&self, rules: &Rules) -> bool {
        self.magic.as_ref().is_some_and(|m| m.kind == MAGICIAN) && !self.burned_out(rules)
    }

    /// The attribute the magic type came with, also for the burned out.
    pub fn type_attribute(&self, rules: &Rules) -> Option<Attribute> {
        let magic = self.magic.as_ref()?;
        let kind = rules.magic_types.iter().find(|t| t.id == magic.kind)?;
        Some(kind.attribute)
    }

    /// The magic type's attribute and the rating it starts with: the Priority
    /// option's, or the point-buy one; a drake without a magic type has the
    /// quality's Magic. `None` if mundane, or the type is unknown or not available
    /// at the magic priority.
    pub fn magic_start(&self, rules: &Rules) -> Option<(Attribute, u8)> {
        if self.magic.is_none() {
            return Some((Attribute::Magic, self.drake(rules)?.1.magic));
        }
        let attribute = self.type_attribute(rules)?;
        let start = match &self.creation {
            Creation::PointBuy { .. } => rules.point_buy.magic_type_rating,
            _ => self.magic_option(rules)?.rating,
        };
        Some((attribute, start))
    }

    /// Spells, preparations, rituals and enchantments learned.
    pub(crate) fn formulae(&self) -> usize {
        self.magic.as_ref().map_or(0, |m| {
            m.spells.len() + m.preparations.len() + m.rituals.len() + m.enchantments.len()
        })
    }

    /// Those that `formula_limits` allows so many of: not an adept's rituals, which it says
    /// nothing about.
    // shortcut: no cap of Magic x 2 for an adept's rituals at creation, add it once one matters.
    pub fn limited_formulae(&self) -> usize {
        let adept = self.magic.as_ref().filter(|m| m.kind == ADEPT);
        self.formulae() - adept.map_or(0, |m| m.rituals.len())
    }

    /// Whether the character can perform it: adepts do theirs with other skills (SG-DE p.142).
    pub fn can_perform(&self, rules: &Rules, ritual: &Ritual) -> bool {
        let own = ritual.keywords.iter().any(|k| k == "adept") && self.is_adept();
        own || self.skill_id_available(rules, &SkillId::new("skill/ritual-spellcasting"))
    }

    /// Whether the character may learn it, in one version or another.
    pub fn may_learn_ritual(&self, rules: &Rules, ritual: &Ritual) -> bool {
        self.can_perform(rules, ritual) && self.meets_requires(rules, ritual.requires.as_ref())
    }

    /// Spells given up for mastery Karma, at most the magic option's.
    pub(crate) fn swapped_spells(&self, rules: &Rules) -> u16 {
        let swapped = self.magic.as_ref().map_or(0, |m| m.swapped_spells);
        let spells = self.magic_option(rules).map_or(0, |o| o.spells);
        u16::from(swapped).min(spells)
    }

    /// Karma the swapped spells give, for mastery qualities only (FA p.31 / VK p.33).
    pub(super) fn swap_karma(&self, rules: &Rules) -> u32 {
        u32::from(self.swapped_spells(rules)) * u32::from(rules.creation.spell_swap_karma)
    }

    /// Free formulae from the magic option less the swapped ones, plus granted
    /// spells, and the creation cap of Magic x 2, free ones included (ruling A4);
    /// an adept only gets the granted ones (HT p.190 / HZ p.183).
    pub fn formula_limits(&self, rules: &Rules) -> (usize, usize) {
        let free = self
            .magic_option(rules)
            .map_or(0, |o| usize::from(o.spells - self.swapped_spells(rules)));
        let granted = self.granted_spells(rules);
        let magic = usize::from(self.natural(rules, Attribute::Magic));
        let max = if self.magic.as_ref().is_some_and(|m| m.kind == ADEPT) {
            granted
        } else {
            magic * usize::from(rules.creation.spells_per_magic)
        };
        (free + granted, max)
    }

    fn granted_spells(&self, rules: &Rules) -> usize {
        usize::from(self.stat(rules, 0, Stat::FreeSpells))
    }

    /// Karma for the formulae past the free ones; the free ones cover all others
    /// before spells, as a mastery quality may discount spells.
    pub(super) fn formula_karma(&self, rules: &Rules) -> u32 {
        let (free, _) = self.formula_limits(rules);
        let spells = self.magic.as_ref().map_or(0, |m| m.spells.len());
        // A granted spell covers nothing else.
        let free = free - self.granted_spells(rules).saturating_sub(spells);
        let paid = self.formulae().saturating_sub(free);
        let discount = usize::from(rules.point_buy.spell - self.spell_price(rules));
        let karma = paid * usize::from(rules.point_buy.spell) - paid.min(spells) * discount;
        u32::try_from(karma).unwrap_or(u32::MAX)
    }

    /// Karma for one enhancement: as much as a new skill (SG p.139, SG-DE p.163).
    pub fn enhancement_price(rules: &Rules) -> u16 {
        rules.point_buy.active_skill
    }

    /// Karma for one spell, less what mastery qualities take off; the other formulae cost the
    /// full rate.
    pub fn spell_price(&self, rules: &Rules) -> u16 {
        let picks = self.qualities.iter();
        let masteries = picks.filter_map(|p| quality(rules, p)?.mastery.as_ref());
        let discount: u16 = masteries.map(|m| m.spell_discount).sum();
        rules.point_buy.spell.saturating_sub(discount)
    }

    /// Free complex forms from the magic option, and the creation cap of
    /// Resonance x 2, free ones included (GRW p.98).
    pub fn complex_form_limits(&self, rules: &Rules) -> (usize, usize) {
        let free = self
            .magic_option(rules)
            .map_or(0, |o| usize::from(o.complex_forms));
        let resonance = self.natural(rules, Attribute::Resonance);
        (
            free,
            usize::from(resonance) * usize::from(rules.creation.complex_forms_per_resonance),
        )
    }

    /// Power Points spent on adept powers and available: Magic for adepts, the
    /// bought ones for mystic adepts (Core p.69 / GRW p.69-70, p.106 errata), and those from
    /// initiation.
    pub fn power_points(&self, rules: &Rules) -> (f64, f64) {
        let Some(magic) = &self.magic else {
            return (0.0, 0.0);
        };
        let spent = magic
            .powers
            .iter()
            .filter(|pick| !pick.mentor)
            .filter_map(|pick| power_cost(rules, pick))
            // `sum` of no floats is -0.0.
            .fold(0.0, |a, b| a + b);
        let available = match magic.kind.as_str() {
            ADEPT => self.natural(rules, Attribute::Magic),
            // Those above the Magic lost in play are gone with it.
            MYSTIC_ADEPT if self.career.is_some() => {
                let magic_rating = self.natural(rules, Attribute::Magic);
                let bought = magic.power_points.unwrap_or(0);
                let lost = self.power_points_lost();
                bought.saturating_sub(lost).min(magic_rating)
            }
            MYSTIC_ADEPT => magic.power_points.unwrap_or(0),
            _ => return (spent, 0.0),
        };
        let initiated = self.initiation_points(rules);
        // Lost Magic takes a Power Point along (SG p.131, SG-DE p.152).
        let total = u16::from(available) + u16::from(initiated);
        let lost = self.stricture_loss(Attribute::Magic);
        (spent, f64::from(total.saturating_sub(lost.into())))
    }

    /// The bought Power Points that magical groups took for good.
    pub fn power_points_lost(&self) -> u8 {
        let career = self.career.as_ref();
        career.map_or(0, Career::power_points_lost)
    }

    /// How many Power Points a mystic adept can have bought with Karma, those lost since
    /// included.
    pub fn bought_points_range(&self, rules: &Rules) -> std::ops::RangeInclusive<u8> {
        let points = |c: &Character| c.magic.as_ref().and_then(|m| m.power_points).unwrap_or(0);
        let magic = self.natural(rules, Attribute::Magic);
        let Some(career) = &self.career else {
            return 0..=magic;
        };
        let least = points(&career.created);
        let most = match rules.creation.power_point_in_play {
            0 => points(self),
            _ => magic.saturating_add(self.power_points_lost()),
        };
        least..=most.max(least)
    }

    /// Whether the magic type has adept powers.
    pub fn is_adept(&self) -> bool {
        let kind = self.magic.as_ref().map(|m| m.kind.as_str());
        matches!(kind, Some(ADEPT | MYSTIC_ADEPT))
    }

    pub(super) fn own_powers(&self) -> Vec<ActivePower<'_>> {
        let own = self.magic.iter().flat_map(|m| &m.powers);
        let own = own.map(|pick| ActivePower {
            pick,
            level: pick.level,
            focus: None,
        });
        own.collect()
    }

    /// The adept powers that work: the character's own and those of the active qi foci, which
    /// raise a level up to the power's maximum and do nothing for a power without levels that
    /// is there already (GRW p.318). A focus only works while the prerequisites of its power
    /// do, own or from another focus (ruling, user 2026-12-24).
    pub fn active_powers<'a>(&'a self, rules: &Rules) -> Vec<ActivePower<'a>> {
        self.powers_among(rules, &self.worn_gear(rules))
    }

    /// The same with the foci of this worn gear.
    pub(super) fn powers_among<'a>(
        &'a self,
        rules: &Rules,
        worn: &[Hosted<'a>],
    ) -> Vec<ActivePower<'a>> {
        let mut powers = self.own_powers();
        let mut waiting: Vec<_> = worn
            .iter()
            .filter_map(|&(focus, _)| Some((focus, focus.power.as_ref()?)))
            .collect();
        if !self.is_adept() || waiting.is_empty() {
            return powers;
        }
        let magic = self.natural(rules, Attribute::Magic);
        if magic <= self.stricture_loss(Attribute::Magic) {
            return powers;
        }
        let works = |pick: &PowerPick, powers: &[ActivePower]| {
            let power = pick.power(rules);
            power.is_none_or(|p| self.meets_beside(rules, p, powers))
        };
        // Each one that works may be what another waits for.
        while let Some(i) = waiting.iter().position(|(_, pick)| works(pick, &powers)) {
            let (focus, pick) = waiting.remove(i);
            let mut same = powers.iter().filter(|p| p.pick.same_choice(pick));
            let level = match pick.level {
                None if same.next().is_some() => continue,
                None => None,
                Some(level) => {
                    let levels = same.map(|p| p.level.unwrap_or(0));
                    let left =
                        levels.fold(self.power_level_cap(rules, pick, magic), u8::saturating_sub);
                    Some(level.saturating_mul(focus.quantity).min(left))
                }
            };
            if level != Some(0) {
                let focus = Some(focus);
                powers.push(ActivePower { pick, level, focus });
            }
        }
        powers
    }

    /// The highest level a power pick may take: its cap less the levels of the other picks it
    /// stacks with (ruling Q8); at least 1.
    pub fn power_level_max(&self, rules: &Rules, pick: &PowerPick) -> u8 {
        let others = self
            .stacked_level(pick)
            .saturating_sub(pick.level.unwrap_or(0));
        let magic = self.natural(rules, Attribute::Magic);
        let cap = self.power_level_cap(rules, pick, magic);
        cap.saturating_sub(others).max(1)
    }

    /// The highest level of a power from all sources: Magic, the power's level table or
    /// `max-level` if it has one, and for Improved Ability the skill's cap.
    fn power_level_cap(&self, rules: &Rules, pick: &PowerPick, magic: u8) -> u8 {
        let table = pick
            .power(rules)
            .and_then(AdeptPower::level_cap)
            .unwrap_or(u8::MAX);
        let ability = self
            .improved_ability_max(rules, pick)
            .map_or(u8::MAX, |(_, _, max)| max);
        magic.min(table).min(ability)
    }

    /// A power's levels over all of the character's own picks of its choice, free and bought
    /// (ruling Q8).
    pub(crate) fn stacked_level(&self, pick: &PowerPick) -> u8 {
        self.magic
            .iter()
            .flat_map(|m| &m.powers)
            .filter(|p| p.same_choice(pick))
            .fold(0, |sum, p| sum.saturating_add(p.level.unwrap_or(0)))
    }

    /// The free powers of the mentor's adept advantage, none where it doesn't apply.
    pub(crate) fn mentor_gifts<'a>(
        &self,
        rules: &'a Rules,
        pick: &QualityPick,
    ) -> Vec<FreePower<'a>> {
        if !self.mentor_sides(rules, pick).contains(&MentorSide::Adept) {
            return Vec::new();
        }
        // On a Way with a mentor, adepts get every alternative (SG-DE p.208 errata).
        let every = is_way(rules, pick) && self.magic.as_ref().is_some_and(|m| m.kind == ADEPT);
        let gifts = self.mentor(rules, pick).map_or(&[][..], |m| &m.adept);
        let gifts = gifts.iter().flat_map(|gift| {
            let size = if every { 1 } else { gift.power.len().max(1) };
            let powers = gift.power.chunks(size);
            powers.map(move |powers| FreePower::new(powers, gift))
        });
        gifts.collect()
    }

    /// `mentor` power picks neither the mentor's adept advantage nor the tradition
    /// grants, and the free powers no pick takes.
    // shortcut: matches greedily, exact while a mentor's entries overlap only as
    // equals (Dog); use a full matching if one adds overlapping entries.
    pub fn mentor_powers<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> (Vec<&'a PowerPick>, Vec<FreePower<'a>>) {
        let pure = self.magic.as_ref().is_some_and(|m| m.kind == ADEPT);
        let picks = self.qualities.iter();
        let mut free: Vec<_> = picks.flat_map(|p| self.mentor_gifts(rules, p)).collect();
        for entry in self.tradition(rules).iter().flat_map(|t| &t.adept) {
            // The mentor may give the same power; it is only taken once.
            if pure && !free.iter().any(|f| f.powers == entry.power) {
                // First, so its pick spends none of the mentor's points.
                free.insert(0, FreePower::new(&entry.power, entry));
            }
        }
        let mut extra = Vec::new();
        for pick in self
            .magic
            .iter()
            .flat_map(|m| &m.powers)
            .filter(|p| p.mentor)
        {
            let Some(i) = free.iter().position(|f| f.grants(rules, pick)) else {
                extra.push(pick);
                continue;
            };
            let left = free[i].points.zip(power_cost(rules, pick));
            match left.map(|(points, cost)| points - cost) {
                Some(rest) if rest > 0.0 => free[i].points = Some(rest),
                _ => drop(free.remove(i)),
            }
        }
        (extra, free)
    }

    /// The skill, its rating and the most Improved Ability levels it allows, for an
    /// Improved Ability pick. Core p.309 / GRW p.311; the rating is the natural
    /// one (ruling Q3, user).
    pub(super) fn improved_ability_max<'a>(
        &self,
        rules: &Rules,
        pick: &'a PowerPick,
    ) -> Option<(&'a str, u8, u8)> {
        let (IMPROVED_ABILITY, Some(id)) = (pick.id.as_str(), &pick.skill) else {
            return None;
        };
        let rating = self.skill_rating(rules, id, pick.detail.as_ref());
        Some((id, rating, rating.div_ceil(2)))
    }

    /// GRW p.277: magicians, mystic adepts, aspected magicians; ruling Q2: not adepts.
    pub fn follows_tradition(&self, rules: &Rules) -> bool {
        self.may_follow_tradition(rules) && self.magic.as_ref().is_some_and(|m| m.kind != ADEPT)
    }

    /// Ruling: adepts may pick a tradition too, though most give them no rules effect.
    pub fn may_follow_tradition(&self, rules: &Rules) -> bool {
        self.magic_attribute(rules) == Some(Attribute::Magic)
    }

    /// The Way the character follows (SG p.176).
    pub fn way<'a>(&self, rules: &'a Rules) -> Option<&'a Way> {
        let ways = self.qualities.iter();
        let mut ways = ways.filter_map(|p| Some((p, way_of(rules, p)?)));
        let (_, way) = ways.find(|(p, way)| !self.outgrew(p, way))?;
        Some(way)
    }

    /// Whether Magic was raised too often since the Way was taken to still be on it.
    fn outgrew(&self, pick: &QualityPick, way: &Way) -> bool {
        let (Some(career), Some(most)) = (&self.career, way.magic_regained) else {
            return false;
        };
        let since = career.gained_at(&pick.id).map_or(0, |i| i + 1);
        let magic = |e: &&Entry| {
            let raised = Attribute::Magic;
            matches!(e.advance, Some(Advance::Attribute { attribute, .. }) if attribute == raised)
        };
        career.log[since..].iter().filter(magic).count() >= most.into()
    }

    /// Ways that lack the Magic lost to implants, or are over since Magic rose again.
    pub(super) fn way_report(&self, rules: &Rules, report: &mut CreationReport) {
        for pick in &self.qualities {
            let Some(way) = way_of(rules, pick) else {
                continue;
            };
            let id = &pick.id;
            let mut add = |problem| report.errors.add(Area::Quality(id.clone()), problem);
            let lost = match &self.career {
                Some(career) => career.implants_toll(rules, career.gained_at(id)),
                None => self.implants_essence(rules).points_lost(),
            };
            if let Some(least) = way.magic_lost.filter(|least| lost < *least) {
                add(tr!(
                    "quality `{id}`: implants must have cost {least} Magic before, not {lost}",
                    id,
                    least,
                    lost
                ));
            }
            if self.outgrew(pick, way) {
                add(tr!(
                    "quality `{id}`: lost, as Magic has risen by {points} since",
                    id,
                    points = way.magic_regained.unwrap_or(0)
                ));
            }
        }
    }

    /// The Drake quality's pick and rules.
    pub fn drake<'a>(&self, rules: &'a Rules) -> Option<(&QualityPick, &'a Drake)> {
        self.qualities
            .iter()
            .find_map(|p| Some((p, quality(rules, p)?.drake.as_ref()?)))
    }

    /// The dracoform the Drake quality's pick names.
    pub fn drake_type<'a>(&self, rules: &'a Rules) -> Option<&'a DrakeType> {
        let id = self.drake(rules)?.0.drake_type.as_ref()?;
        rules.drake_types.iter().find(|d| d.id == *id)
    }

    /// The dracoform's powers, its type's and the bought ones, and how often it has
    /// each.
    pub fn drake_powers<'a>(&self, rules: &'a Rules) -> Vec<(&'a DrakePower, u8)> {
        let innate = self.drake_type(rules).into_iter().flat_map(|d| &d.powers);
        let bought = self.drake(rules).into_iter();
        innate
            .map(|id| (id, 1))
            .chain(bought.flat_map(|(p, _)| p.drake_powers.iter().map(|(id, &n)| (id, n))))
            .filter_map(|(id, n)| Some((rules.drake_powers.iter().find(|p| p.id == *id)?, n)))
            .collect()
    }

    /// The character in dracoform, for pools, attributes and derived values; not to be
    /// checked or saved. `None` without one: no drake, Karma still owed, or no Magic
    /// left (HS p.163-164, CK p.159).
    pub fn dracoform(&self, rules: &Rules) -> Option<Character> {
        let (pick, _) = self.drake(rules)?;
        let kind = self.drake_type(rules)?;
        if pick.owed > 0 || self.magic_left(rules) == 0 {
            return None;
        }
        let mut form = self.clone();
        form.shifted = true;
        // Into the natural ratings: the bonus has nothing to do with the +4 cap.
        for (attribute, by) in &kind.attributes {
            if let Some(rating) = form.attributes.get_mut(attribute) {
                *rating = rating.saturating_add(*by);
            }
        }
        Some(form)
    }

    /// How often a drake may buy the power.
    pub fn drake_power_max(&self, rules: &Rules, power: &DrakePower) -> u8 {
        if power.per_magic {
            self.natural(rules, Attribute::Magic)
        } else {
            1
        }
    }

    /// The Combat Turns a dracoform lasts before each further one costs 2S unresisted
    /// Drain (HS p.194, CK p.192); `None` = no limit.
    pub fn shift_turns(&self, rules: &Rules) -> Option<u8> {
        let powers = self.drake_powers(rules);
        let limited = powers.iter().all(|(p, _)| !p.unlimited_shift);
        limited.then(|| self.attribute(rules, Attribute::Magic).saturating_mul(2))
    }

    /// The attacks of a dracoform's powers.
    pub fn drake_attacks<'a>(&self, rules: &'a Rules) -> Vec<Attack<'a>> {
        let strength = self.attribute(rules, Attribute::Strength);
        let magic = self.attribute(rules, Attribute::Magic);
        self.drake_powers(rules)
            .into_iter()
            .filter_map(|(power, _)| {
                let (damage, ap, reach) = match *power.attack.as_ref()? {
                    DrakeAttack::Natural { damage, ap, reach } => {
                        (strength.saturating_add(damage), i16::from(ap), reach)
                    }
                    DrakeAttack::Elemental => (magic.saturating_mul(2), -i16::from(magic), 0),
                };
                Some(Attack {
                    power: &power.id,
                    damage,
                    ap,
                    reach,
                })
            })
            .collect()
    }

    /// The most power picks the Way may discount: one per 2 full Magic (SG p.176).
    pub fn way_discount_max(&self, rules: &Rules) -> usize {
        usize::from(self.natural(rules, Attribute::Magic) / 2)
    }

    /// Why the Way can't discount this power pick, the others left as they are.
    pub fn way_discount_problem(&self, rules: &Rules, pick: &PowerPick) -> Option<&'static str> {
        let Some(way) = self.way(rules) else {
            return Some(tr!("no Way to discount it"));
        };
        let saving = pick.power(rules);
        if pick.mentor || saving.is_some_and(|p| p.way_saving() == 0.0) {
            return Some(tr!("cost cannot be halved"));
        }
        let listed = |p: &PowerPick| {
            way_lists(rules, way, p) || !way.except.is_empty() && !way.except.contains(&p.id)
        };
        if listed(pick) {
            return None;
        }
        let elsewhere = way.other_way
            && rules
                .qualities
                .iter()
                .filter_map(|q| q.way.as_ref())
                .any(|other| way_lists(rules, other, pick));
        if !elsewhere {
            return Some(tr!("not on the Way's list"));
        }
        let taken = self
            .magic
            .iter()
            .flat_map(|m| &m.powers)
            .any(|p| p.way && !p.same_choice(pick) && !listed(p));
        taken.then_some(tr!("only one power from another Way's list"))
    }

    /// The mentor of the Mentor Spirit pick, or of the Way that brings one.
    pub fn mentor<'a>(&self, rules: &'a Rules, pick: &QualityPick) -> Option<&'a MentorSpirit> {
        let id = pick.mentor.as_ref()?;
        rules.mentor_spirits.iter().find(|m| m.id == *id)
    }

    /// Which mentor advantages apply: magicians and aspected magicians get the
    /// magician one (ruling Q3), adepts the adept one, mystic adepts the one picked,
    /// through a Way both (SG-DE p.208 errata).
    pub fn mentor_sides<'a>(&self, rules: &Rules, pick: &'a QualityPick) -> &'a [MentorSide] {
        match self.magic.as_ref().map(|m| m.kind.as_str()) {
            Some(MAGICIAN | ASPECTED_MAGICIAN) => &[MentorSide::Magician],
            Some(ADEPT) => &[MentorSide::Adept],
            Some(MYSTIC_ADEPT) if is_way(rules, pick) => &[MentorSide::Magician, MentorSide::Adept],
            Some(MYSTIC_ADEPT) => pick.side.as_slice(),
            _ => &[],
        }
    }

    /// The test of the mentor's disadvantage.
    pub(crate) fn mentor_test<'a>(&self, rules: &'a Rules) -> Option<&'a MentorTest> {
        self.qualities
            .iter()
            .find_map(|pick| self.mentor(rules, pick)?.test.as_ref())
    }

    pub fn tradition<'a>(&self, rules: &'a Rules) -> Option<&'a Tradition> {
        let id = self.magic.as_ref()?.tradition.as_ref()?;
        rules.traditions.iter().find(|t| t.id == *id)
    }

    /// The magic priority's option for the magic type; `None` for point-buy,
    /// mundane, or a type not available at that priority.
    pub fn magic_option<'a>(&self, rules: &'a Rules) -> Option<&'a MagicOption> {
        let (Creation::Priority { priorities: p, .. } | Creation::SumToTen { priorities: p, .. }) =
            &self.creation
        else {
            return None;
        };
        rules.priority[&p.magic]
            .magic
            .get(&self.magic.as_ref()?.kind)
    }
}

/// An adept power at work.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActivePower<'a> {
    pub pick: &'a PowerPick,
    /// What counts of the pick's level.
    pub level: Option<u8>,
    /// The qi focus that gives it.
    pub focus: Option<&'a GearPick>,
}

pub const ADEPT: &str = "magic-type/adept";

const MAGICIAN: &str = "magic-type/magician";

pub(super) const ASPECTED_MAGICIAN: &str = "magic-type/aspected-magician";

pub const MYSTIC_ADEPT: &str = "magic-type/mystic-adept";

pub(crate) const IMPROVED_ABILITY: &str = "adept-power/improved-ability";

/// A drake power's attack; the damage is Physical.
#[derive(Debug, PartialEq, Eq)]
pub struct Attack<'a> {
    pub power: &'a str,
    pub damage: u8,
    pub ap: i16,
    /// Of the weapon alone, on top of `Derived::reach`.
    pub reach: u8,
}

pub static MENTOR_SPIRIT: QualityId = QualityId::new("quality/mentor-spirit");

pub(crate) static LATENT_DRACOMORPHOSIS: QualityId =
    QualityId::new("quality/latent-dracomorphosis");

/// The spirit type a ritual pick names, for rituals learned per spirit type.
pub(crate) fn ritual_spirit<'a>(rules: &Rules, pick: &'a RitualPick) -> Option<&'a String> {
    let ritual = rules.rituals.iter().find(|r| r.id == pick.id)?;
    (ritual.version == Some(SpellVersion::Spirit)).then_some(pick.detail.as_ref()?)
}

fn quality<'a>(rules: &'a Rules, pick: &QualityPick) -> Option<&'a Quality> {
    rules.qualities.by_id(&pick.id)
}

/// Whether the quality is a Way; a mentor it brings gives both advantages.
pub fn is_way(rules: &Rules, pick: &QualityPick) -> bool {
    way_of(rules, pick).is_some()
}

pub(super) fn way_of<'a>(rules: &'a Rules, pick: &QualityPick) -> Option<&'a Way> {
    quality(rules, pick)?.way.as_ref()
}

pub fn is_mastery(rules: &Rules, pick: &QualityPick) -> bool {
    quality(rules, pick).is_some_and(|q| q.mastery.is_some())
}

/// Whether the Way's own list names the pick's power with its skill or limit.
fn way_lists(rules: &Rules, way: &Way, pick: &PowerPick) -> bool {
    way.powers.iter().any(|p| {
        p.id == pick.id
            && names_skill(rules, &p.skills, pick)
            && (p.limits.is_empty() || pick.limit.is_some_and(|l| p.limits.contains(&l)))
    })
}

/// Whether the pick's skill is in one of the sets; no sets allow any pick.
pub(super) fn names_skill(rules: &Rules, sets: &[SkillSet], pick: &PowerPick) -> bool {
    let named = |s: &&Skill| Some(&s.id) == pick.skill.as_ref();
    sets.is_empty()
        || rules
            .skills
            .iter()
            .find(named)
            .is_some_and(|skill| sets.iter().any(|set| covers(set, Source::NONE, skill)))
}

/// The Power Points the pick costs, less its Way discount.
pub fn power_cost(rules: &Rules, pick: &PowerPick) -> Option<f64> {
    let power = pick.power(rules)?;
    Some(power.cost_at(pick.level)? - if pick.way { power.way_saving() } else { 0.0 })
}

/// The effects of the mentor's magician advantage: the fixed ones and the
/// alternative picked.
pub(super) fn magician_advantage<'a>(
    mentor: &'a MentorSpirit,
    pick: &QualityPick,
) -> [&'a [Effect]; 2] {
    let choice = pick.advantage.as_ref();
    let picked = choice.and_then(|id| mentor.magician_choice.get(id));
    [&mentor.magician, picked.map_or(&[], Vec::as_slice)]
}

/// A free power of the mentor's adept advantage or the tradition no pick has taken yet.
#[derive(Debug, Clone, Copy)]
pub struct FreePower<'a> {
    /// The powers to pick one of; with `points`, any mix of them.
    pub powers: &'a [String],
    pub entry: &'a MentorPower,
    /// What is left of its `points`.
    points: Option<f64>,
}

impl<'a> FreePower<'a> {
    pub(crate) fn new(powers: &'a [String], entry: &'a MentorPower) -> Self {
        FreePower {
            powers,
            entry,
            points: entry.points,
        }
    }

    /// Whether a pick takes this power: one of its powers, its free levels exactly
    /// or within the points left, its attribute and one of its skills if it names
    /// them. A power without an attribute choice has none to compare; one that lacks
    /// its choice is an error of its own.
    pub fn grants(&self, rules: &Rules, pick: &PowerPick) -> bool {
        let free = self.entry;
        let fits = match self.points {
            Some(points) => power_cost(rules, pick).is_some_and(|cost| cost <= points),
            None => pick.level.unwrap_or(1) == free.level.unwrap_or(1),
        };
        fits && self.powers.contains(&pick.id)
            && free
                .attribute
                .is_none_or(|a| pick.attribute.is_none_or(|picked| picked == a))
            && names_skill(rules, &free.skills, pick)
    }

    /// The levels a pick of `power` may take here; `None` for a power without.
    pub fn levels(&self, power: &AdeptPower) -> Vec<Option<u8>> {
        match (power.cost, self.points.zip(power.per_level)) {
            (Some(_), _) => vec![None],
            (None, Some((points, per_level))) => {
                (1..=(points / per_level) as u8).map(Some).collect()
            }
            (None, None) => vec![Some(self.entry.level.unwrap_or(1))],
        }
    }
}

/// Whether a mentor's `chosen` skill may be this one.
pub fn mentor_offers_skill(mentor: &MentorSpirit, skill: &Skill) -> bool {
    mentor
        .skill_choice
        .iter()
        .any(|set| covers(set, Source::NONE, skill))
}

/// Why a power can't name this skill, if it can't.
pub(super) fn power_skill_problem(
    rules: &Rules,
    power: &AdeptPower,
    id: &SkillId,
    detail: Option<&Picked>,
) -> Option<String> {
    let Some(skill) = rules.skills.by_id(id) else {
        return Some(tr!("unknown skill `{id}`", id));
    };
    if skill.specific != detail.is_some() {
        let problem = if skill.specific {
            tr!("needs a detail")
        } else {
            tr!("takes no detail")
        };
        return Some(tr!("skill `{id}` {problem}", id, problem));
    }
    (!power_allows_skill(power, skill)).then(|| tr!("skill `{id}` not allowed", id))
}

/// Whether a power may name this skill.
pub fn power_allows_skill(power: &AdeptPower, skill: &Skill) -> bool {
    power
        .skills
        .iter()
        .any(|set| covers(set, Source::NONE, skill))
        && !power.except.contains(&skill.id)
}
