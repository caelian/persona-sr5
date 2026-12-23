use super::*;

impl Character {
    /// `base` plus the `modify` effects on `wanted`.
    pub(super) fn stat(&self, rules: &Rules, base: u8, wanted: Stat) -> u8 {
        let bonus = self.modifier(rules, |stat, pick| match (stat, &wanted) {
            (Stat::Limit(LimitRef::Chosen), Stat::Limit(LimitRef::Fixed(limit))) => {
                i32::from(pick.limit_share(*limit))
            }
            _ => i32::from(*stat == wanted),
        });
        (i32::from(base) + bonus).clamp(0, 255) as u8
    }

    /// Sum of the `modify` effects, each times how often its stat `applies` for the pick.
    pub(super) fn modifier(&self, rules: &Rules, applies: impl Fn(&Stat, Source) -> i32) -> i32 {
        let mut bonus = 0;
        self.each_effect(rules, |effect, pick| {
            if let Effect::Modify { stat, by } = effect {
                bonus += applies(stat, pick) * amount(by, pick);
            }
        });
        bonus
    }

    /// The qualities the character has without picking them, each once.
    pub fn granted_qualities<'a>(&'a self, rules: &'a Rules) -> Vec<GrantedQuality<'a>> {
        let mut granted = Vec::new();
        self.each_effect(rules, |effect, source| {
            if let Effect::Grant { quality, parts } = effect {
                let by = match source {
                    Source::Quality(pick) => Some(pick),
                    Source::Granted(_) | Source::Power(_) | Source::Gear(_) => None,
                };
                granted.push(GrantedQuality {
                    id: quality,
                    parts,
                    by,
                });
            }
        });
        granted
    }

    /// Visits the effects other than `choose` of the metatype, the tradition, the picked
    /// and granted qualities, the adept powers, the worn gear and, in dracoform, the drake
    /// powers, with their source. A quality granted twice counts once, its `grant` too.
    pub(super) fn each_effect<'a>(
        &'a self,
        rules: &'a Rules,
        mut visit: impl FnMut(&'a Effect, Source<'a>),
    ) {
        let quality = |id: &str| rules.qualities.iter().find(|q| q.id == id);
        let mut pending: Vec<(&[Effect], Source)> = rules
            .metatypes
            .iter()
            .filter(|m| m.id == self.metatype)
            .map(|m| (m.effects.as_slice(), Source::Granted(&NO_PARTS)))
            .chain(
                self.tradition(rules)
                    .map(|t| (t.effects.as_slice(), Source::Granted(&NO_PARTS))),
            )
            .collect();
        for pick in &self.qualities {
            if let Some(q) = quality(&pick.id) {
                pending.push((&q.effects, Source::Quality(pick)));
            }
            if let Some(mentor) = self.mentor(rules, pick) {
                // The adept advantage is power picks, read with the powers.
                let magician = self
                    .mentor_sides(rules, pick)
                    .contains(&MentorSide::Magician);
                let side = magician.then(|| magician_advantage(mentor, pick));
                for effects in [mentor.all.as_slice(), &mentor.disadvantage]
                    .into_iter()
                    .chain(side.into_iter().flatten())
                {
                    pending.push((effects, Source::Quality(pick)));
                }
            }
        }
        for pick in self.magic.iter().flat_map(|m| &m.powers) {
            if let Some(p) = rules.adept_powers.iter().find(|p| p.id == pick.id) {
                pending.push((&p.effects, Source::Power(pick)));
            }
        }
        for pick in self.worn_gear(rules) {
            if let Some(gear) = pick.gear(rules) {
                pending.push((&gear.effects, Source::Gear(pick)));
            }
        }
        if self.shifted {
            for (power, times) in self.drake_powers(rules) {
                let effects = (power.effects.as_slice(), Source::Granted(&NO_PARTS));
                pending.extend(std::iter::repeat_n(effects, times.into()));
            }
        }
        let mut granted = BTreeSet::new();
        while let Some((effects, pick)) = pending.pop() {
            for effect in effects {
                match effect {
                    Effect::Grant { quality: id, parts } => {
                        if let Some(q) = quality(id).filter(|_| granted.insert(id)) {
                            visit(effect, pick);
                            pending.push((&q.effects, Source::Granted(parts)));
                        }
                    }
                    Effect::Choose { then, .. } => pending.push((then, pick)),
                    Effect::Modify { .. }
                    | Effect::Dice { .. }
                    | Effect::Threshold { .. }
                    | Effect::Glitch { .. }
                    | Effect::Limit { .. }
                    | Effect::Opposed { .. }
                    | Effect::Unaware(_)
                    | Effect::ForbidSkills(_)
                    | Effect::ForbidGroups(_)
                    | Effect::Cost { .. } => visit(effect, pick),
                }
            }
        }
    }

    /// The skill's dice from natural ratings and effects. Untrained, it defaults to
    /// the attribute - 1 (Core p.130, GRW p.55); `None` for an unknown skill or one
    /// that cannot be defaulted.
    pub fn dice_pool(&self, rules: &Rules, skill: &str, detail: Option<&str>) -> Option<DicePool> {
        let s = rules.skills.iter().find(|s| s.id == skill)?;
        self.skill_pool(rules, s, detail, s.attribute, None)
    }

    /// The skill's test against spirits of the type, e.g. Binding (Core p.300,
    /// GRW p.300); `None` like `dice_pool`.
    pub fn spirit_pool(&self, rules: &Rules, skill: &str, spirit: &str) -> Option<DicePool> {
        let s = rules.skills.iter().find(|s| s.id == skill)?;
        self.skill_pool(rules, s, None, s.attribute, Some(Against::Spirit(spirit)))
    }

    /// The skill's test casting a spell, preparation or ritual of the category
    /// (Core p.320, GRW p.319); `None` like `dice_pool`.
    pub fn spell_pool(
        &self,
        rules: &Rules,
        skill: &str,
        category: SpellCategory,
    ) -> Option<DicePool> {
        let s = rules.skills.iter().find(|s| s.id == skill)?;
        self.skill_pool(rules, s, None, s.attribute, Some(Against::Spell(category)))
    }

    /// Extra services from each spirit of the type.
    pub fn spirit_services(&self, rules: &Rules, spirit: &str) -> i32 {
        self.modifier(rules, |stat, pick| match stat {
            Stat::SpiritServices(SkillRef::Id(id)) if id == ANY_SPIRIT => 1,
            Stat::SpiritServices(r) => i32::from(names_spirit(r, pick, spirit)),
            _ => 0,
        })
    }

    /// The Matrix action's test (Core p.237, GRW p.234); `None` for an unknown action,
    /// one without a test, or one whose skill can't be defaulted. Ruling (user): without
    /// a Resonance attribute there is no Erase Matrix Signature.
    pub fn matrix_pool(&self, rules: &Rules, action: &str) -> Option<DicePool> {
        let a = rules.matrix_actions.iter().find(|a| a.id == action)?;
        let test = a.test.as_ref()?;
        self.attributes.get(&test.attribute)?;
        let s = rules.skills.iter().find(|s| s.id == test.skill)?;
        self.skill_pool(
            rules,
            s,
            None,
            test.attribute,
            Some(Against::Action(action)),
        )
    }

    /// The skill with `attribute`, which may differ from its linked one, `against`
    /// what if given.
    fn skill_pool(
        &self,
        rules: &Rules,
        s: &Skill,
        detail: Option<&str>,
        attribute: Attribute,
        against: Option<Against>,
    ) -> Option<DicePool> {
        let (action, spirit, category) = match against {
            Some(Against::Action(a)) => (Some(a), None, None),
            Some(Against::Spirit(t)) => (None, Some(t), None),
            Some(Against::Spell(c)) => (None, None, Some(c)),
            None => (None, None, None),
        };
        let value = i32::from(self.attribute(rules, attribute));
        let base = match self.skill_rating(rules, &s.id, detail) {
            0 if s.defaultable && !self.unaware(rules, s) => value - 1,
            0 => return None,
            rating => i32::from(rating) + value,
        };
        let key = SkillKey::Active(&s.id, detail);
        Some(self.pool(rules, base, |target, pick| match target {
            PoolTarget::Skill(SkillRef::Id(id)) => *id == s.id,
            PoolTarget::Skill(SkillRef::Chosen) => pick.skill_key() == Some(key),
            PoolTarget::Attribute(a) => *a == attribute,
            PoolTarget::Attributes(kind) => kind.attributes().contains(&attribute),
            PoolTarget::Category(c) => *c == s.category,
            PoolTarget::MatrixAction(SkillRef::Id(id)) => action == Some(id.as_str()),
            PoolTarget::MatrixAction(SkillRef::Chosen) => {
                action.is_some() && pick.matrix_action() == action
            }
            PoolTarget::Spirit {
                skill,
                spirit: r,
                except,
            } => {
                *skill == s.id
                    && spirit.is_some_and(|id| match r {
                        Some(r) => names_spirit(r, pick, id),
                        None => !except.iter().any(|e| e == id),
                    })
            }
            PoolTarget::SpellCategory(c) => category == Some(*c),
            PoolTarget::Test(_) => false,
        }))
    }

    pub fn test_pool(&self, rules: &Rules, test: Test) -> DicePool {
        let attributes = test.attributes(self.tradition(rules), self.mentor_test(rules));
        let mut base = attributes
            .iter()
            .map(|a| i32::from(self.attribute(rules, *a)))
            .sum();
        if test == Test::DamageResistance {
            base += i32::from(self.armor(rules));
        }
        self.pool(rules, base, |target, _| match target {
            PoolTarget::Skill(_)
            | PoolTarget::Category(_)
            | PoolTarget::MatrixAction(_)
            | PoolTarget::Spirit { .. }
            | PoolTarget::SpellCategory(_) => false,
            PoolTarget::Attribute(a) => attributes.contains(a),
            PoolTarget::Attributes(kind) => {
                attributes.iter().any(|a| kind.attributes().contains(a))
            }
            PoolTarget::Test(t) => *t == test,
        })
    }

    fn pool(
        &self,
        rules: &Rules,
        base: i32,
        applies: impl Fn(&PoolTarget, Source) -> bool,
    ) -> DicePool {
        let mut pool = DicePool {
            base,
            modifier: 0,
            conditional: Vec::new(),
            threshold: Vec::new(),
            glitch: Vec::new(),
            limit: Vec::new(),
            opposed: 0,
        };
        // Of the same protection only the highest counts (Core p.448, GRW p.453), and so
        // for enhancements in several devices worn. Dice and limits (`true`) apart.
        let mut from_gear: BTreeMap<(bool, &str), i32> = BTreeMap::new();
        self.each_effect(rules, |effect, pick| {
            let (target, by, when, list) = match effect {
                Effect::Dice {
                    pool: Some(target),
                    by,
                    when,
                } => (target, by, when, None),
                Effect::Threshold { pool: t, by, when } => (t, by, when, Some(&mut pool.threshold)),
                Effect::Glitch { pool: t, by, when } => (t, by, when, Some(&mut pool.glitch)),
                Effect::Limit { pool: t, by, when } => (t, by, when, Some(&mut pool.limit)),
                Effect::Opposed { pool: t, by } => {
                    if applies(t, pick) {
                        pool.opposed += amount(by, pick);
                    }
                    return;
                }
                _ => return,
            };
            let n = amount(by, pick);
            // 0 = a karma part option the effect leaves out.
            if n == 0 || !applies(target, pick) {
                return;
            }
            match (list, when) {
                (list, Some(condition)) if matches!(pick, Source::Gear(_)) => {
                    let most = from_gear.entry((list.is_some(), condition)).or_insert(n);
                    *most = n.max(*most);
                }
                (Some(list), when) => list.push((when.clone(), n)),
                (None, Some(condition)) => pool.conditional.push((condition.clone(), n)),
                (None, None) => pool.modifier += n,
            }
        });
        for ((limit, condition), n) in from_gear {
            let condition = condition.to_owned();
            if limit {
                pool.limit.push((Some(condition), n));
            } else {
                pool.conditional.push((condition, n));
            }
        }
        pool
    }

    /// Dice for the tests a condition describes rather than a pool: condition id and dice.
    pub fn situational_dice(&self, rules: &Rules) -> Vec<(String, i32)> {
        let mut dice = Vec::new();
        self.each_effect(rules, |effect, pick| {
            if let Effect::Dice {
                pool: None,
                by,
                when: Some(condition),
            } = effect
                && let n = amount(by, pick)
                && n != 0
            {
                dice.push((condition.clone(), n));
            }
        });
        dice
    }

    /// What the adept powers alone add, each target once per condition.
    pub fn power_bonuses<'a>(&'a self, rules: &'a Rules) -> Vec<PowerBonus<'a>> {
        let mut bonuses: Vec<PowerBonus> = Vec::new();
        self.each_effect(rules, |effect, source| {
            let Source::Power(pick) = source else {
                return;
            };
            // shortcut: no power has another kind of effect, a test counts them; add them here once one does.
            let (to, by, when, threshold) = match effect {
                Effect::Modify { stat, by } => (BonusTo::stat(stat, pick), by, None, false),
                Effect::Dice { pool, by, when } => {
                    let to = pool
                        .as_ref()
                        .map_or(BonusTo::Situation, |p| BonusTo::pool(p, source));
                    (to, by, when.as_deref(), false)
                }
                Effect::Threshold { pool, by, when } => {
                    (BonusTo::pool(pool, source), by, when.as_deref(), true)
                }
                _ => return,
            };
            let by = amount(by, source);
            let same = |b: &&mut PowerBonus| (&b.to, b.when, b.threshold) == (&to, when, threshold);
            match bonuses.iter_mut().find(same) {
                Some(bonus) => bonus.by += by,
                None => bonuses.push(PowerBonus {
                    to,
                    when,
                    threshold,
                    by,
                }),
            }
        });
        for bonus in &mut bonuses {
            if matches!(bonus.to, BonusTo::Attribute(_)) {
                bonus.by = bonus.by.min(AUGMENTED_MAX);
            }
        }
        bonuses
    }

    fn armor(&self, rules: &Rules) -> u8 {
        let hardened = self.stat(rules, 0, Stat::HardenedArmor);
        let worn = self.worn_armor(rules);
        self.stat(rules, hardened, Stat::Armor)
            .saturating_add(worn.rating)
            .saturating_add(worn.bonus)
    }

    /// The natural rating; 0 without the attribute.
    pub fn natural(&self, attribute: Attribute) -> u8 {
        self.attributes.get(&attribute).copied().unwrap_or(0)
    }

    /// The augmented rating: natural plus `augmented` effects, whose sum is at most
    /// `AUGMENTED_MAX`, less the penalty for armor too heavy; 0 without the attribute.
    pub fn attribute(&self, rules: &Rules, attribute: Attribute) -> u8 {
        let Some(&natural) = self.attributes.get(&attribute) else {
            return 0;
        };
        let bonus = self.modifier(rules, |stat, pick| match stat {
            Stat::Augmented(r) => i32::from(names(r, pick, attribute)),
            _ => 0,
        });
        let penalty = match attribute {
            Attribute::Agility | Attribute::Reaction => self.worn_armor(rules).penalty,
            _ => 0,
        };
        (i32::from(natural) + bonus.min(AUGMENTED_MAX) - i32::from(penalty)).clamp(0, 255) as u8
    }

    /// Core p.101, p.162 and p.169, from the augmented ratings and the effects.
    /// Test pools are [`Self::test_pool`].
    pub fn derived(&self, rules: &Rules) -> Derived {
        let a = |attribute| self.attribute(rules, attribute);
        let stat = |base, wanted| self.stat(rules, base, wanted);
        let limit = |base, limit| stat(base, Stat::Limit(LimitRef::Fixed(limit)));
        let (bod, rea, str, wil) = (
            a(Attribute::Body),
            a(Attribute::Reaction),
            a(Attribute::Strength),
            a(Attribute::Willpower),
        );
        let (log, int, cha) = (
            a(Attribute::Logic),
            a(Attribute::Intuition),
            a(Attribute::Charisma),
        );
        // ponytail: Essence fixed at 6 until augmentations; it is fractional then.
        let essence = 6;
        Derived {
            initiative: Initiative {
                base: int + rea,
                dice: stat(1, Stat::InitiativeDice),
            },
            astral_initiative: Initiative {
                base: int * 2,
                dice: 2,
            },
            physical_limit: limit((str * 2 + bod + rea).div_ceil(3), Limit::Physical),
            mental_limit: limit((log * 2 + int + wil).div_ceil(3), Limit::Mental),
            social_limit: limit((cha * 2 + wil + essence).div_ceil(3), Limit::Social),
            physical_monitor: stat(bod.div_ceil(2) + 8, Stat::ConditionMonitors),
            stun_monitor: stat(wil.div_ceil(2) + 8, Stat::ConditionMonitors),
            overflow: stat(bod, Stat::Overflow),
            lift: u16::from(str) * 15,
            carry: u16::from(str) * 10,
            walk: a(Attribute::Agility) * 2,
            run: a(Attribute::Agility) * 4,
            armor: self.armor(rules),
            hardened_armor: stat(0, Stat::HardenedArmor),
            hardened_mystic_armor: stat(0, Stat::HardenedMysticArmor),
            reach: stat(0, Stat::Reach),
            biofeedback_filtering: stat(0, Stat::BiofeedbackFiltering),
            wound_interval: stat(3, Stat::WoundInterval),
            wound_boxes_ignored: stat(0, Stat::WoundBoxesIgnored),
            notoriety: stat(0, Stat::Notoriety),
            sustain_free: stat(0, Stat::SustainFree),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Derived {
    /// Also the Matrix AR initiative.
    pub initiative: Initiative,
    pub astral_initiative: Initiative,
    pub physical_limit: u8,
    pub mental_limit: u8,
    pub social_limit: u8,
    pub physical_monitor: u8,
    pub stun_monitor: u8,
    pub overflow: u8,
    /// Kilograms without a test.
    pub lift: u16,
    /// Kilograms carried without a test (Core p.152 / GRW p.422 errata).
    pub carry: u16,
    /// Meters per Combat Turn; the Sprint bonus is `Metatype::sprint_per_hit`.
    pub walk: u8,
    pub run: u8,
    pub armor: u8,
    /// The part of `armor` that is hardened.
    pub hardened_armor: u8,
    pub hardened_mystic_armor: u8,
    pub reach: u8,
    pub biofeedback_filtering: u8,
    /// Damage boxes per -1 wound modifier.
    pub wound_interval: u8,
    /// Damage boxes not counted for wound modifiers.
    pub wound_boxes_ignored: u8,
    pub notoriety: u8,
    /// Highest Force or level sustained once without the penalty; 0 = none.
    pub sustain_free: u8,
}

/// The most all sources together add to an attribute (GRW p.78).
const AUGMENTED_MAX: i32 = 4;

/// What the adept powers add to one target.
#[derive(Debug, PartialEq, Eq)]
pub struct PowerBonus<'a> {
    pub to: BonusTo<'a>,
    /// The condition it needs.
    pub when: Option<&'a str>,
    /// Changes the tests' threshold instead of the dice.
    pub threshold: bool,
    pub by: i32,
}

/// What a bonus goes to, with the pick's choice filled in.
#[derive(Debug, PartialEq, Eq)]
pub enum BonusTo<'a> {
    Attribute(Attribute),
    Limit(Limit),
    /// Any other stat.
    Stat(&'a Stat),
    Skill(SkillKey<'a>),
    /// Any other pool.
    Pool(&'a PoolTarget),
    /// Whatever test the condition describes.
    Situation,
}

impl<'a> BonusTo<'a> {
    fn stat(stat: &'a Stat, pick: &PowerPick) -> Self {
        let attribute = match stat {
            Stat::Augmented(AttributeRef::Fixed(a)) => Some(*a),
            Stat::Augmented(AttributeRef::Chosen) => pick.attribute,
            _ => None,
        };
        let limit = match stat {
            Stat::Limit(LimitRef::Fixed(l)) => Some(*l),
            Stat::Limit(LimitRef::Chosen) => pick.limit,
            _ => None,
        };
        attribute
            .map(BonusTo::Attribute)
            .or(limit.map(BonusTo::Limit))
            .unwrap_or(BonusTo::Stat(stat))
    }

    fn pool(pool: &'a PoolTarget, source: Source<'a>) -> Self {
        let skill = match pool {
            PoolTarget::Skill(SkillRef::Id(id)) => Some(SkillKey::Active(id, None)),
            PoolTarget::Skill(SkillRef::Chosen) => source.skill_key(),
            _ => None,
        };
        skill.map_or(BonusTo::Pool(pool), BonusTo::Skill)
    }
}

/// A quality that comes with something else, without its Karma.
#[derive(Debug, PartialEq)]
pub struct GrantedQuality<'a> {
    pub id: &'a str,
    /// The karma part options the grant names.
    pub parts: &'a BTreeMap<String, String>,
    /// The pick that brings it, its mentor included; `None` for the metatype.
    // shortcut: also `None` for a tradition or power, tell them apart once the data has one that grants.
    pub by: Option<&'a QualityPick>,
}

/// A test's dice before situational modifiers.
#[derive(Debug, PartialEq, Eq)]
pub struct DicePool {
    pub base: i32,
    /// Unconditional effects.
    pub modifier: i32,
    /// Condition id and dice; listed, not added, as only the table knows if it applies.
    pub conditional: Vec<(String, i32)>,
    /// Threshold changes, each with its condition if it has one.
    pub threshold: Vec<(Option<String>, i32)>,
    /// Changes to the 1s needed to glitch, each with its condition if it has one.
    pub glitch: Vec<(Option<String>, i32)>,
    /// Changes to the limit of these tests alone, each with its condition if it has one.
    pub limit: Vec<(Option<String>, i32)>,
    /// Dice the opposing pool gets.
    pub opposed: i32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Initiative {
    pub base: u8,
    /// Number of D6 added.
    pub dice: u8,
}

/// What a skill test is against, beyond the skill.
#[derive(Clone, Copy)]
enum Against<'a> {
    Action(&'a str),
    Spirit(&'a str),
    Spell(SpellCategory),
}

pub(super) static NO_PARTS: BTreeMap<String, String> = BTreeMap::new();

/// Where an effect comes from: the metatype or a granted quality with the karma
/// parts the grant names (drake powers too), a quality pick (with its mentor's effects), an
/// adept power pick or worn gear.
#[derive(Debug, Clone, Copy)]
pub(super) enum Source<'a> {
    Granted(&'a BTreeMap<String, String>),
    Quality(&'a QualityPick),
    Power(&'a PowerPick),
    Gear(&'a GearPick),
}

impl<'a> Source<'a> {
    pub(super) fn name(self) -> &'a str {
        match self {
            Source::Granted(_) => "a granted quality",
            Source::Quality(p) => &p.id,
            Source::Power(p) => &p.id,
            Source::Gear(p) => &p.id,
        }
    }

    pub(super) fn skill_key(self) -> Option<SkillKey<'a>> {
        match self {
            Source::Granted(_) | Source::Gear(_) => None,
            Source::Quality(p) => p.skill_key(),
            Source::Power(p) => Some(SkillKey::Active(p.skill.as_deref()?, p.detail.as_deref())),
        }
    }

    pub(super) fn attribute(self) -> Option<Attribute> {
        match self {
            Source::Granted(_) | Source::Gear(_) => None,
            Source::Quality(p) => p.attribute,
            Source::Power(p) => p.attribute,
        }
    }

    /// Levels of a `chosen` limit effect that go to `limit`.
    fn limit_share(self, limit: Limit) -> u8 {
        match self {
            Source::Granted(_) | Source::Gear(_) => 0,
            Source::Quality(p) => p.limits.get(&limit).copied().unwrap_or(0),
            Source::Power(p) => u8::from(p.limit == Some(limit)),
        }
    }

    fn matrix_action(self) -> Option<&'a str> {
        match self {
            Source::Quality(p) => p.matrix_action.as_deref(),
            Source::Granted(_) | Source::Power(_) | Source::Gear(_) => None,
        }
    }

    fn spirit(self) -> Option<&'a str> {
        match self {
            Source::Quality(p) => p.spirit.as_deref(),
            Source::Granted(_) | Source::Power(_) | Source::Gear(_) => None,
        }
    }

    pub(super) fn group(self) -> Option<&'a str> {
        match self {
            Source::Quality(p) => p.group.as_deref(),
            Source::Granted(_) | Source::Power(_) | Source::Gear(_) => None,
        }
    }
}

/// Whether the spirit type is `spirit`.
fn names_spirit(r: &SkillRef, source: Source, spirit: &str) -> bool {
    match r {
        SkillRef::Id(id) => id == spirit,
        SkillRef::Chosen => source.spirit() == Some(spirit),
    }
}

/// An effect's amount for its source; only a pick has a rating, level or parts.
fn amount(by: &Amount, source: Source) -> i32 {
    match source {
        Source::Quality(p) => by.at(p.rating, &p.parts),
        Source::Power(p) => by.at(p.level, &NO_PARTS),
        Source::Gear(p) => by.at(p.rating, &NO_PARTS),
        Source::Granted(parts) => by.at(None, parts),
    }
}
