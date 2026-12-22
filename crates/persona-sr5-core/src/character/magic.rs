use super::*;

impl Character {
    /// The magic type's special attribute; `None` if mundane or the type is
    /// unknown.
    pub fn magic_attribute(&self, rules: &Rules) -> Option<Attribute> {
        let magic = self.magic.as_ref()?;
        let kind = rules.magic_types.iter().find(|t| t.id == magic.kind)?;
        Some(kind.attribute)
    }

    /// The magic type's attribute and the rating it starts with: the Priority
    /// option's, or the point-buy one. `None` if mundane, or the type is unknown
    /// or not available at the magic priority.
    pub fn magic_start(&self, rules: &Rules) -> Option<(Attribute, u8)> {
        let attribute = self.magic_attribute(rules)?;
        let start = match &self.creation {
            Creation::PointBuy { .. } => rules.point_buy.magic_type_rating,
            _ => self.magic_option(rules)?.rating,
        };
        Some((attribute, start))
    }

    /// Spells, preparations and rituals learned.
    pub fn formulae(&self) -> usize {
        self.magic.as_ref().map_or(0, |m| {
            m.spells.len() + m.preparations.len() + m.rituals.len()
        })
    }

    /// Whether the ritual's `requires` holds, e.g. Adept rituals (SG-DE p.142).
    pub fn may_learn_ritual(&self, rules: &Rules, ritual: &Ritual) -> bool {
        ritual
            .requires
            .as_ref()
            .is_none_or(|r| self.meets(rules, r))
    }

    /// Free formulae from the magic option, and the creation cap of Magic x 2,
    /// free ones included (ruling A4).
    pub fn formula_limits(&self, rules: &Rules) -> (usize, usize) {
        let free = self
            .magic_option(rules)
            .map_or(0, |o| usize::from(o.spells));
        let magic = self.natural(Attribute::Magic);
        (
            free,
            usize::from(magic) * usize::from(rules.creation.spells_per_magic),
        )
    }

    /// Free complex forms from the magic option, and the creation cap of
    /// Resonance x 2, free ones included (GRW p.98).
    pub fn complex_form_limits(&self, rules: &Rules) -> (usize, usize) {
        let free = self
            .magic_option(rules)
            .map_or(0, |o| usize::from(o.complex_forms));
        let resonance = self.natural(Attribute::Resonance);
        (
            free,
            usize::from(resonance) * usize::from(rules.creation.complex_forms_per_resonance),
        )
    }

    /// Power Points spent on adept powers and available: Magic for adepts, the
    /// bought ones for mystic adepts (Core p.69 / GRW p.69-70, p.106 errata).
    pub fn power_points(&self, rules: &Rules) -> (f64, f64) {
        let Some(magic) = &self.magic else {
            return (0.0, 0.0);
        };
        let spent = magic
            .powers
            .iter()
            .filter(|pick| !pick.mentor)
            .filter_map(|pick| {
                let power = rules.adept_powers.iter().find(|p| p.id == pick.id)?;
                let level = pick.level.unwrap_or(1);
                power
                    .cost
                    .or(power.per_level.map(|c| c * f64::from(level)))
                    .or_else(|| {
                        power
                            .levels
                            .get(usize::from(level).checked_sub(1)?)
                            .copied()
                    })
            })
            // `sum` of no floats is -0.0.
            .fold(0.0, |a, b| a + b);
        let available = match magic.kind.as_str() {
            ADEPT => self.natural(Attribute::Magic),
            MYSTIC_ADEPT => magic.power_points.unwrap_or(0),
            _ => 0,
        };
        (spent, f64::from(available))
    }

    /// The highest level a power pick may take: Magic, the power's level table
    /// if it has one, and for Improved Ability the skill's cap, less the levels
    /// of the other picks it stacks with (ruling Q8); at least 1.
    pub fn power_level_max(&self, rules: &Rules, pick: &PowerPick) -> u8 {
        let others = self
            .stacked_level(pick)
            .saturating_sub(pick.level.unwrap_or(0));
        let magic = self.natural(Attribute::Magic);
        let table = rules
            .adept_powers
            .iter()
            .find(|p| p.id == pick.id)
            .and_then(|p| u8::try_from(p.levels.len()).ok())
            .filter(|&n| n > 0)
            .unwrap_or(u8::MAX);
        let ability = self
            .improved_ability_max(rules, pick)
            .map_or(u8::MAX, |(_, _, max)| max);
        magic.min(table).min(ability).saturating_sub(others).max(1)
    }

    /// A power's levels over all picks of its choice, free and bought (ruling Q8).
    pub fn stacked_level(&self, pick: &PowerPick) -> u8 {
        self.magic
            .iter()
            .flat_map(|m| &m.powers)
            .filter(|p| p.same_choice(pick))
            .fold(0, |sum, p| sum.saturating_add(p.level.unwrap_or(0)))
    }

    /// Mentor power picks no adept advantage grants, and the advantage's free
    /// powers no pick takes.
    // shortcut: matches greedily, exact while a mentor's entries overlap only as
    // equals (Dog); use a full matching if one adds overlapping entries.
    pub fn mentor_powers<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> (Vec<&'a PowerPick>, Vec<&'a MentorPower>) {
        let mut free: Vec<&MentorPower> = self
            .qualities
            .iter()
            .filter(|p| self.mentor_side(p) == Some(MentorSide::Adept))
            .filter_map(|p| self.mentor(rules, p))
            .flat_map(|m| &m.adept)
            .collect();
        let mut extra = Vec::new();
        for pick in self
            .magic
            .iter()
            .flat_map(|m| &m.powers)
            .filter(|p| p.mentor)
        {
            match free.iter().position(|f| mentor_grants(rules, f, pick)) {
                Some(i) => drop(free.remove(i)),
                None => extra.push(pick),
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
        let ("improved-ability", Some(id)) = (pick.id.as_str(), &pick.skill) else {
            return None;
        };
        let rating = self.skill_rating(rules, id, pick.detail.as_deref());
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

    /// The Mentor Spirit pick's mentor.
    pub fn mentor<'a>(&self, rules: &'a Rules, pick: &QualityPick) -> Option<&'a MentorSpirit> {
        let id = pick.mentor.as_ref()?;
        rules.mentor_spirits.iter().find(|m| m.id == *id)
    }

    /// Which mentor advantage applies: magicians and aspected magicians get the
    /// magician one (ruling Q3), adepts the adept one, mystic adepts the one picked.
    pub fn mentor_side(&self, pick: &QualityPick) -> Option<MentorSide> {
        match self.magic.as_ref()?.kind.as_str() {
            "magician" | "aspected-magician" => Some(MentorSide::Magician),
            ADEPT => Some(MentorSide::Adept),
            MYSTIC_ADEPT => pick.side,
            _ => None,
        }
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

pub const ADEPT: &str = "adept";

pub const MYSTIC_ADEPT: &str = "mystic-adept";

pub const MENTOR_SPIRIT: &str = "mentor-spirit";

/// The spirit type a ritual pick names, for rituals learned per spirit type.
pub fn ritual_spirit<'a>(rules: &Rules, pick: &'a RitualPick) -> Option<&'a String> {
    let ritual = rules.rituals.iter().find(|r| r.id == pick.id)?;
    (ritual.version == Some(SpellVersion::Spirit)).then_some(pick.detail.as_ref()?)
}

/// Whether a pick takes this free mentor power: one of its powers, its free
/// levels exactly, its attribute and one of its skills if it names them.
pub fn mentor_grants(rules: &Rules, free: &MentorPower, pick: &PowerPick) -> bool {
    let skill = || {
        let skill = rules
            .skills
            .iter()
            .find(|s| Some(&s.id) == pick.skill.as_ref())?;
        Some(
            free.skills
                .iter()
                .any(|set| covers(set, Source::Granted(&NO_PARTS), skill)),
        )
    };
    free.power.contains(&pick.id)
        && pick.level.unwrap_or(1) == free.level.unwrap_or(1)
        && free.attribute.is_none_or(|a| pick.attribute == Some(a))
        && (free.skills.is_empty() || skill() == Some(true))
}

/// Whether a mentor's `chosen` skill may be this one.
pub fn mentor_offers_skill(mentor: &MentorSpirit, skill: &Skill) -> bool {
    mentor
        .skill_choice
        .iter()
        .any(|set| covers(set, Source::Granted(&NO_PARTS), skill))
}

/// Why a power can't name this skill, if it can't.
pub(super) fn power_skill_problem(
    rules: &Rules,
    power: &AdeptPower,
    id: &str,
    detail: Option<&str>,
) -> Option<String> {
    let Some(skill) = rules.skills.iter().find(|s| s.id == id) else {
        return Some(format!("unknown skill `{id}`"));
    };
    if skill.specific != detail.is_some() {
        let problem = if skill.specific {
            "needs a detail"
        } else {
            "takes no detail"
        };
        return Some(format!("skill `{id}` {problem}"));
    }
    (!power_allows_skill(power, skill)).then(|| format!("skill `{id}` not allowed"))
}

/// Whether a power may name this skill.
pub fn power_allows_skill(power: &AdeptPower, skill: &Skill) -> bool {
    power
        .skills
        .iter()
        .any(|set| covers(set, Source::Granted(&NO_PARTS), skill))
        && !power.except.contains(&skill.id)
}
