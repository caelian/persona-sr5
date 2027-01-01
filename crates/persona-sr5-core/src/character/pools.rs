use super::foci::only_best_focus;
use super::implants::boosts_reaction;
use super::initiation::{DANGER_SENSE, DIVINED_DANGER_SENSE};
use super::*;
use crate::rules::{Autosoft, Fires, GearChoice, Weapon};

static RUNNING: SkillId = SkillId::new("skill/running");
const ATTRIBUTE_BOOST: &str = "adept-power/attribute-boost";
const WALL_RUNNING: &str = "adept-power/wall-running";

/// Force or level is the limit of their tests (Core p.250, p.281-307, GRW p.249,
/// p.279-306). The other magical and Resonance skills go by inherent limits, as the Astral one
/// is the better of two (Core p.278, GRW p.276).
pub(super) const LIMITED_BY_FORCE: [&str; 8] = [
    "skill/alchemy",
    "skill/artificing",
    "skill/binding",
    "skill/compiling",
    "skill/registering",
    "skill/ritual-spellcasting",
    "skill/spellcasting",
    "skill/summoning",
];

impl Character {
    /// `base` plus the `modify` effects on `wanted`.
    pub(super) fn stat(&self, rules: &Rules, base: u8, wanted: Stat) -> u8 {
        clamped(i32::from(base) + self.stat_bonus(rules, wanted))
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

    /// Sum of the `modify` effects on `wanted`.
    pub(super) fn stat_bonus(&self, rules: &Rules, wanted: Stat) -> i32 {
        self.modifier(rules, |stat, _| i32::from(*stat == wanted))
    }

    /// The qualities the character has without picking them, each once.
    pub fn granted_qualities<'a>(&'a self, rules: &'a Rules) -> Vec<GrantedQuality<'a>> {
        let mut granted = Vec::new();
        self.each_effect(rules, |effect, source| {
            if let Effect::Grant {
                quality,
                detail,
                parts,
            } = effect
            {
                granted.push(GrantedQuality {
                    id: quality,
                    detail: detail.as_deref(),
                    parts,
                    by: source,
                });
            }
        });
        granted
    }

    /// The ids of the picked and granted qualities.
    pub fn quality_ids<'a>(&'a self, rules: &'a Rules) -> BTreeSet<&'a QualityId> {
        let granted = self.granted_qualities(rules).into_iter().map(|g| g.id);
        let picked = self.qualities.iter().map(|q| &q.id);
        picked.chain(granted).collect()
    }

    /// Visits the effects other than `choose` of the metatype, the tradition, the picked
    /// and granted qualities, the adept powers, what initiates learned, the worn gear, the
    /// drugs taken, the homes and, in dracoform, the drake powers, with their source. A quality
    /// granted twice counts once, its `grant` too. Where a power and an implant can't both raise
    /// Reaction or Initiative, the implant does.
    pub(super) fn each_effect<'a>(
        &'a self,
        rules: &'a Rules,
        mut visit: impl FnMut(&'a Effect, Source<'a>),
    ) {
        let quality = |id: &QualityId| rules.qualities.iter().find(|q| q.id == *id);
        let metatype = rules.metatypes.iter().filter(|m| m.id == self.metatype);
        let mut pending: Vec<(&[Effect], Source)> = metatype
            .map(|m| {
                (
                    m.effects.as_slice(),
                    Source::entry(Category::Metatypes, &m.id),
                )
            })
            .chain(self.tradition(rules).map(|t| {
                (
                    t.effects.as_slice(),
                    Source::entry(Category::Traditions, &t.id),
                )
            }))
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
                let chosen = pick.advantage.as_ref();
                let chosen = chosen.and_then(|id| mentor.all_choice.get(id));
                let chosen = chosen.map_or(&[][..], Vec::as_slice);
                for effects in [mentor.all.as_slice(), chosen, &mentor.disadvantage]
                    .into_iter()
                    .chain(side.into_iter().flatten())
                {
                    pending.push((effects, Source::Mentor(pick)));
                }
            }
        }
        let mut outdone: Vec<&PowerPick> = Vec::new();
        let powers = self.active_powers(rules);
        let divines = self.divines_danger(&powers);
        for (effects, source) in self.initiate_effects(rules) {
            let divined =
                matches!(source, Source::Granted { id, .. } if id == DIVINED_DANGER_SENSE);
            if divines || !divined {
                pending.push((effects, source));
            }
        }
        for active in powers {
            if divines && active.pick.id == DANGER_SENSE {
                continue;
            }
            if let Some(p) = active.pick.power(rules) {
                pending.push((&p.effects, Source::Power(active)));
                if self.outdone_by(rules, active.pick).is_some() {
                    outdone.push(active.pick);
                }
            }
        }
        for (pick, host) in self.worn_gear(rules) {
            if let Some(gear) = pick.gear(rules) {
                let device = !gear.is_bioware();
                let source = Source::Gear { pick, host, device };
                pending.push((&gear.effects, source));
                if self.wifi_on(rules, pick) {
                    pending.push((&gear.wifi_effects, source));
                }
            }
        }
        for (pick, effect) in self.drug_effects(rules) {
            let source = Source::Gear {
                pick,
                host: None,
                device: false,
            };
            pending.push((std::slice::from_ref(effect), source));
        }
        for (effects, source, times) in self.home_effects(rules) {
            pending.extend(std::iter::repeat_n((effects, source), times));
        }
        if self.shifted {
            for (power, times) in self.drake_powers(rules) {
                let source = Source::entry(Category::DrakePowers, &power.id);
                let effects = (power.effects.as_slice(), source);
                pending.extend(std::iter::repeat_n(effects, times.into()));
            }
        }
        let mut granted: BTreeSet<_> = self.replaced_qualities(rules).collect();
        while let Some((effects, pick)) = pending.pop() {
            for effect in effects {
                match effect {
                    Effect::Grant {
                        quality: id, parts, ..
                    } => {
                        if let Some(q) = quality(id).filter(|_| granted.insert(id)) {
                            visit(effect, pick);
                            let source = Source::Granted {
                                category: Category::Qualities,
                                id,
                                parts,
                                level: None,
                            };
                            pending.push((&q.effects, source));
                        }
                    }
                    Effect::Choose { then, .. } => pending.push((then, pick)),
                    Effect::Modify { .. }
                        if matches!(pick, Source::Power(p) if outdone.contains(&p.pick)
                            && boosts_reaction(effect, p.pick.attribute)) => {}
                    Effect::Modify { .. }
                    | Effect::Dice { .. }
                    | Effect::Threshold { .. }
                    | Effect::Glitch { .. }
                    | Effect::Limit { .. }
                    | Effect::Damage { .. }
                    | Effect::Opposed { .. }
                    | Effect::CyberwareEssence(_)
                    | Effect::NoBioware
                    | Effect::NoOffHand
                    | Effect::NoSpecialization
                    | Effect::Unaware(_)
                    | Effect::ForbidSkills(_)
                    | Effect::ForbidGroups(_)
                    | Effect::Cost { .. }
                    | Effect::RankDiscount { .. }
                    | Effect::HalfPrice(_)
                    | Effect::TrustFund(_)
                    | Effect::Training { .. } => visit(effect, pick),
                }
            }
        }
    }

    /// The skill's dice from natural ratings and effects. Untrained, it defaults to
    /// the attribute - 1 (Core p.130, GRW p.55); `None` for an unknown skill or one
    /// that cannot be defaulted.
    pub fn dice_pool<'a>(
        &'a self,
        rules: &'a Rules,
        skill: &SkillId,
        detail: Option<&Picked>,
    ) -> Option<DicePool<'a>> {
        let s = rules.skills.iter().find(|s| s.id == *skill)?;
        self.skill_pool(rules, s, detail, s.attribute, None)
    }

    /// The skill's dice in an attack, or with a vehicle, that these of its specializations
    /// always cover; `None` like `dice_pool`.
    pub(super) fn attack_pool<'a>(
        &'a self,
        rules: &'a Rules,
        skill: &SkillId,
        detail: Option<&Picked>,
        specializations: &[String],
    ) -> Option<DicePool<'a>> {
        let s = rules.skills.iter().find(|s| s.id == *skill)?;
        let attack = Against::Attack(specializations);
        self.skill_pool(rules, s, detail, s.attribute, Some(attack))
    }

    /// The skill's dice as far as they help the Defense Test that it is added to; `None` like
    /// `dice_pool`.
    pub(super) fn defense_skill_pool<'a>(
        &'a self,
        rules: &'a Rules,
        skill: &SkillId,
        detail: Option<&Picked>,
        specializations: &[String],
    ) -> Option<DicePool<'a>> {
        let s = rules.skills.iter().find(|s| s.id == *skill)?;
        let against = Some(Against::Attack(specializations));
        self.skill_pool(rules, s, detail, Attribute::Reaction, against)
    }

    /// The dice to fire a vehicle's weapon by remote control or by hand (Core p.183, GRW p.186);
    /// `None` like `dice_pool`.
    pub(super) fn gunnery_pool<'a>(
        &'a self,
        rules: &'a Rules,
        weapon: &Weapon,
        by_hand: bool,
    ) -> Option<DicePool<'a>> {
        let s = rules.skills.iter().find(|s| s.id == GUNNERY)?;
        let attribute = match by_hand {
            true => s.attribute,
            false => Attribute::Logic,
        };
        // The books don't say which one covers launchers, cannons and the like: any may.
        let ballistic = matches!(weapon.fires, Some(Fires::Class(_)));
        let ballistic = ballistic.then(|| ["ballistic".to_owned()]);
        let against = ballistic.as_ref().map(|b| Against::Attack(b));
        self.skill_pool(rules, s, None, attribute, against)
    }

    /// The skill's test against spirits of the type, e.g. Binding (Core p.300,
    /// GRW p.300); `None` like `dice_pool`.
    pub fn spirit_pool<'a>(
        &'a self,
        rules: &'a Rules,
        skill: &SkillId,
        spirit: &str,
    ) -> Option<DicePool<'a>> {
        let s = rules.skills.iter().find(|s| s.id == *skill)?;
        self.skill_pool(rules, s, None, s.attribute, Some(Against::Spirit(spirit)))
    }

    /// The skill's test casting a spell, preparation or ritual of the category
    /// (Core p.320, GRW p.319); `None` like `dice_pool`.
    pub fn spell_pool<'a>(
        &'a self,
        rules: &'a Rules,
        skill: &SkillId,
        category: SpellCategory,
    ) -> Option<DicePool<'a>> {
        let s = rules.skills.iter().find(|s| s.id == *skill)?;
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
    pub fn matrix_pool<'a>(&'a self, rules: &'a Rules, action: &str) -> Option<DicePool<'a>> {
        let a = rules.matrix_actions.iter().find(|a| a.id == action)?;
        let test = a.test.as_ref()?;
        self.attributes.get(&test.attribute)?;
        let s = rules.skills.iter().find(|s| s.id == test.skill)?;
        let against = Some(Against::Action(action));
        let mut pool = self.skill_pool(rules, s, None, test.attribute, against)?;
        pool.bonuses.extend(self.persona_bonuses(rules, action));
        Some(self.with_other_limit(rules, pool))
    }

    /// The Resonance action's test (Core p.250-251, GRW p.248-250); `None` for an unknown
    /// action, one without a test, without a living persona and like `dice_pool`.
    pub fn resonance_pool<'a>(&'a self, rules: &'a Rules, action: &str) -> Option<DicePool<'a>> {
        self.with_resonance(rules, action, Against::Action(action))
    }

    /// The test to thread the complex form; `None` like `resonance_pool`.
    pub fn threading_pool<'a>(&'a self, rules: &'a Rules, form: &str) -> Option<DicePool<'a>> {
        // A specialization has the name of its form.
        let name = form.strip_prefix("complex-form/").unwrap_or(form);
        self.with_resonance(rules, THREADING, Against::Attack(&[name.to_owned()]))
    }

    fn with_resonance<'a>(
        &'a self,
        rules: &'a Rules,
        action: &str,
        against: Against,
    ) -> Option<DicePool<'a>> {
        self.living_persona(rules)?;
        let a = rules.resonance_actions.iter().find(|a| a.id == action)?;
        let test = a.test.as_ref()?;
        let s = rules.skills.iter().find(|s| s.id == test.skill)?;
        let pool = self.skill_pool(rules, s, None, Attribute::Resonance, Some(against))?;
        Some(match test.limit {
            Some(_) => pool,
            None => self.with_other_limit(rules, pool),
        })
    }

    /// What changes every limit that is not an inherent one: Force, level, Accuracy and those of
    /// devices and vehicles. The inherent ones have it in them already.
    pub fn other_limits<'a>(&'a self, rules: &'a Rules) -> Value<'a> {
        self.value(rules, Vec::new(), BonusKind::Limit, &[Stat::AllLimits])
    }

    /// The pool of a test that goes by such a limit.
    pub(super) fn with_other_limit<'a>(
        &'a self,
        rules: &'a Rules,
        mut pool: DicePool<'a>,
    ) -> DicePool<'a> {
        pool.bonuses.extend(self.other_limits(rules).bonuses);
        pool
    }

    /// The limit of the character's tests with a device or vehicle that has the `printed` one.
    pub fn gear_limit(&self, rules: &Rules, printed: u8) -> u8 {
        clamped(i32::from(printed) + self.stat_bonus(rules, Stat::AllLimits))
    }

    /// The skill with `attribute`, which may differ from its linked one, `against`
    /// what if given; by a skillsoft where that is better.
    fn skill_pool<'a>(
        &'a self,
        rules: &'a Rules,
        s: &'a Skill,
        detail: Option<&Picked>,
        attribute: Attribute,
        against: Option<Against>,
    ) -> Option<DicePool<'a>> {
        let linked = self.part(rules, attribute);
        let learned = match self.skill_rating(rules, &s.id, detail) {
            0 if s.defaultable && !self.unaware(rules, s) => {
                Some(vec![linked, (BasePart::Defaulting, -1)])
            }
            0 => None,
            rating => Some(vec![(BasePart::Rating, rating.into()), linked]),
        };
        let key = SkillKey::Active(&s.id, detail);
        let everything = |applies: bool| applies.then_some(Scope::All);
        let scope = |target: &'a PoolTarget, pick: Source<'a>| {
            let scope = match target {
                PoolTarget::All | PoolTarget::Actions => everything(true),
                PoolTarget::Skill(SkillRef::Id(id)) => everything(*id == s.id),
                PoolTarget::Skill(SkillRef::Chosen) => everything(pick.skill_key() == Some(key)),
                PoolTarget::Attribute(a) => everything(*a == attribute),
                PoolTarget::Attributes(kind) => everything(kind.attributes().contains(&attribute)),
                PoolTarget::AnyAttribute(any) => everything(any.contains(&attribute)),
                PoolTarget::Dependency => everything(pick.withdrawal_affects(rules, &[attribute])),
                PoolTarget::Category(c) => everything(*c == s.category),
                PoolTarget::MatrixAction(r) => {
                    let id = match r {
                        SkillRef::Id(id) => id,
                        SkillRef::Chosen => pick.matrix_action()?,
                    };
                    let action = rules.matrix_actions.iter().find(|a| a.id == id)?;
                    let tested = action.test.as_ref().is_some_and(|t| t.skill == s.id);
                    tested.then_some(Scope::Action(id))
                }
                PoolTarget::Spirit {
                    skill,
                    spirit,
                    except,
                } => {
                    let scope = match spirit {
                        Some(SkillRef::Id(id)) => Scope::Spirit(id),
                        Some(SkillRef::Chosen) => Scope::Spirit(pick.spirit()?),
                        None => Scope::OtherSpirits(except),
                    };
                    (*skill == s.id).then_some(scope)
                }
                PoolTarget::SpellCategory(c) => {
                    let casts = [
                        "skill/spellcasting",
                        "skill/alchemy",
                        "skill/ritual-spellcasting",
                    ];
                    casts.contains(&&*s.id).then_some(Scope::Spell(*c))
                }
                PoolTarget::ChosenSpells(id) => {
                    let scope = Scope::Spell(pick.spells()?);
                    (*id == s.id).then_some(scope)
                }
                PoolTarget::Knowledge | PoolTarget::Language | PoolTarget::Test(_) => None,
            }?;
            match against {
                Some(against) if scope != Scope::All => scope.covers(against).then_some(Scope::All),
                _ => Some(scope),
            }
        };
        let known = self
            .known_by_name()
            .filter(|_| s.category == SkillCategory::Social);
        let mut learned = learned.map(|base| self.pool(rules, base, scope));
        if let Some(pool) = &mut learned {
            pool.bonuses.extend(known.clone());
        }
        let mut picks = self.skills.iter();
        let pick = picks.find(|p| p.id == s.id && p.detail.as_ref() == detail && p.rating > 0);
        let pick = pick.filter(|_| self.specializations_count(rules, key));
        let special = pick.map_or_else(Vec::new, |p| specialized(p, against));
        let source = Source::entry(Category::Skills, &s.id);
        if let Some(pool) = &mut learned {
            let dice = special.iter();
            let dice =
                dice.map(|(name, of)| Bonus::specialized(name, SPECIALIZATION_DICE, *of, source));
            pool.bonuses.extend(dice);
        }
        if LIMITED_BY_FORCE.contains(&&*s.id) {
            return learned.map(|pool| self.with_other_limit(rules, pool));
        }
        let Some((soft, wires)) = self.activesoft(rules, &s.id, detail) else {
            return learned;
        };
        let rating = soft.rating.unwrap_or(0).into();
        let base = vec![(BasePart::Skillsoft, rating), linked];
        let mut chipped = self.pool(rules, base, |target, pick| match pick {
            // It raises the learned skill only (ruling, user 2026-12-24).
            Source::Power(p) if p.pick.id == IMPROVED_ABILITY => None,
            _ => scope(target, pick),
        });
        chipped.bonuses.extend(known);
        // As good, the learned skill has Edge on its side.
        if let Some(learned) = learned {
            let ahead = learned.sum() - chipped.sum();
            if ahead >= 0 {
                return Some(learned);
            }
            let ahead = ahead + SPECIALIZATION_DICE;
            if ahead >= 0 {
                let instead = Specialized::LearnedInstead;
                // One that covers all of it is in the learned dice already.
                let dice = special.iter().filter(|(_, c)| *c == Specialized::SomeTests);
                let dice = dice.map(|(name, _)| Bonus::specialized(name, ahead, instead, source));
                chipped.bonuses.extend(dice);
            }
        }
        if !wires.offline {
            chipped.bonuses.push(Bonus {
                kind: BonusKind::Limit,
                scope: Scope::All,
                when: None,
                by: 1,
                source: Source::Gear {
                    pick: wires,
                    host: None,
                    device: true,
                },
            });
        }
        Some(chipped)
    }

    fn specializations_count(&self, rules: &Rules, skill: SkillKey) -> bool {
        let mut count = true;
        self.each_effect(rules, |effect, source| {
            let lost = matches!(effect, Effect::NoSpecialization);
            count &= !(lost && source.skill_key() == Some(skill));
        });
        count
    }

    /// The knowledge skill's or language's dice; `None` for a native language, which
    /// needs no test.
    pub fn knowledge_pool<'a>(
        &'a self,
        rules: &'a Rules,
        pick: &'a KnowledgePick,
    ) -> Option<DicePool<'a>> {
        let rating = (BasePart::Rating, pick.rating?.into());
        let mut pool = self.knowledge_dice(rules, &pick.name, pick.kind, rating);
        let source = Source::entry(Category::KnowledgeSkills, pick.name.stored());
        let own = &pick.custom_specializations;
        let special = pick.specializations.iter().chain(own);
        let key = SkillKey::Knowledge(&pick.name);
        let special = special.filter(|_| self.specializations_count(rules, key));
        let some = Specialized::SomeTests;
        let special =
            special.map(|name| Bonus::specialized(name, SPECIALIZATION_DICE, some, source));
        pool.bonuses.extend(special);
        Some(pool)
    }

    /// The dice with one of `skillsoft_knowledge`; `None` where its kind, and so the
    /// attribute, is unknown.
    pub fn knowledge_soft_pool<'a>(
        &'a self,
        rules: &'a Rules,
        soft: &'a GearPick,
    ) -> Option<DicePool<'a>> {
        let name = soft.detail.as_ref()?;
        let own = self.knowledge.iter().find(|k| k.name == *name);
        let kind = match soft.gear(rules)?.choice? {
            GearChoice::Language => KnowledgeKind::Language,
            GearChoice::Knowledge => {
                let listed = || Some(rules.knowledge_skill(name.id()?)?.kind);
                own.map(|k| k.kind).or_else(listed)?
            }
            _ => return None,
        };
        let rating = (BasePart::Skillsoft, soft.rating.unwrap_or(0).into());
        Some(self.knowledge_dice(rules, name, kind, rating))
    }

    fn knowledge_dice<'a>(
        &'a self,
        rules: &'a Rules,
        name: &Picked,
        kind: KnowledgeKind,
        rating: (BasePart, i32),
    ) -> DicePool<'a> {
        let attribute = kind.attribute();
        let language = kind == KnowledgeKind::Language;
        let applies = |target: &PoolTarget, source: Source| match target {
            PoolTarget::All | PoolTarget::Actions => true,
            PoolTarget::Skill(SkillRef::Chosen) => {
                source.skill_key() == Some(SkillKey::Knowledge(name))
            }
            PoolTarget::Attribute(a) => *a == attribute,
            PoolTarget::Attributes(kind) => kind.attributes().contains(&attribute),
            PoolTarget::AnyAttribute(any) => any.contains(&attribute),
            PoolTarget::Dependency => source.withdrawal_affects(rules, &[attribute]),
            PoolTarget::Knowledge => !language,
            PoolTarget::Language => language,
            PoolTarget::Skill(SkillRef::Id(_))
            | PoolTarget::Category(_)
            | PoolTarget::Test(_)
            | PoolTarget::MatrixAction(_)
            | PoolTarget::Spirit { .. }
            | PoolTarget::ChosenSpells(_)
            | PoolTarget::SpellCategory(_) => false,
        };
        let base = vec![rating, self.part(rules, attribute)];
        self.pool(rules, base, |t, s| applies(t, s).then_some(Scope::All))
    }

    pub fn test_pool<'a>(&'a self, rules: &'a Rules, test: Test) -> DicePool<'a> {
        if test == Test::WallRunning
            && let Some(pool) = self.dice_pool(rules, &RUNNING, None)
        {
            return pool;
        }
        let attributes = test.attributes(self.tradition(rules), self.mentor_test(rules));
        let mut base: Vec<_> = attributes.iter().map(|a| self.part(rules, *a)).collect();
        if test == Test::DamageResistance {
            base.push((BasePart::Armor, self.armor(rules).total().into()));
        }
        if let Test::AttributeBoost(attribute) = test {
            let level = self.boost_level(rules, attribute).unwrap_or(0);
            base.push((BasePart::Level, level.into()));
        }
        let (parts, bonuses) = self.persona_part(rules, test);
        base.extend(parts);
        let applies = |target: &PoolTarget, source: Source| match target {
            PoolTarget::All => true,
            PoolTarget::Actions => !test.resists(),
            PoolTarget::Skill(_)
            | PoolTarget::Category(_)
            | PoolTarget::Knowledge
            | PoolTarget::Language
            | PoolTarget::MatrixAction(_)
            | PoolTarget::Spirit { .. }
            | PoolTarget::ChosenSpells(_)
            | PoolTarget::SpellCategory(_) => false,
            PoolTarget::Attribute(a) => attributes.contains(a),
            PoolTarget::Attributes(kind) => {
                attributes.iter().any(|a| kind.attributes().contains(a))
            }
            PoolTarget::AnyAttribute(any) => attributes.iter().any(|a| any.contains(a)),
            PoolTarget::Dependency => source.withdrawal_affects(rules, attributes),
            PoolTarget::Test(t) => *t == test,
        };
        let mut pool = self.pool(rules, base, |t, s| applies(t, s).then_some(Scope::All));
        pool.bonuses.extend(bonuses);
        if let Test::Spell(attack) = test {
            for mut bonus in self.situational_dice(rules) {
                if let Some(always) = bonus.when.and_then(|when| attack.meets(when)) {
                    bonus.when = bonus.when.filter(|_| !always);
                    pool.bonuses.push(bonus);
                }
            }
        }
        pool
    }

    /// What Counterspelling gives to share out in Spell Defense, with what helps there (Core
    /// p.294, GRW p.292); 0 without the skill.
    pub fn spell_defense(&self, rules: &Rules) -> i32 {
        let rating =
            i32::from(self.skill_rating(rules, &SkillId::new("skill/counterspelling"), None));
        if rating == 0 {
            return 0;
        }
        let helps = self.situational_dice(rules).into_iter();
        let helps = helps.filter(|bonus| bonus.when == Some("condition/spell-defense"));
        rating + helps.map(|bonus| bonus.by).sum::<i32>()
    }

    /// The tests of attributes alone in combat; `drain_tests` has those for Drain and Fading.
    pub const COMBAT_TESTS: [Test; 4] = [
        Test::Defense,
        Test::DamageResistance,
        Test::ToxinResistance,
        Test::Surprise,
    ];

    /// The tests against Drain and Fading the character makes.
    pub fn drain_tests(&self, rules: &Rules) -> Vec<Test> {
        // An adept's tradition gives no spellcasting Drain.
        let casts = self.follows_tradition(rules) && self.tradition(rules).is_some();
        let magic = self.magic.as_ref();
        let adept = magic.is_some_and(|m| matches!(m.kind.as_str(), ADEPT | MYSTIC_ADEPT));
        let fades = self.living_persona(rules).is_some();
        let tests = [
            (casts, Test::Drain),
            (adept, Test::AdeptDrain),
            (fades, Test::Fading),
        ];
        made(tests)
    }

    /// The other tests of attributes alone the character makes outside of combat, and those of powers. Those for
    /// addictions depend on the habit: `addiction_pools`, `withdrawal_pools`.
    pub fn attribute_tests(&self, rules: &Rules) -> Vec<Test> {
        let ids = self.quality_ids(rules);
        let has = |id| ids.contains(&QualityId::new(id));
        let sensitive = has("quality/sensitive-system") && self.magic_attribute(rules).is_some();
        let powers = self.active_powers(rules);
        let runs_walls = powers.iter().any(|p| p.pick.id == WALL_RUNNING)
            && self.dice_pool(rules, &RUNNING, None).is_some();
        let boosted = AttributeKind::Physical.attributes().iter();
        let boosted = boosted.filter(|a| self.boost_level(rules, **a).is_some());
        let tests = [
            (true, Test::Composure),
            (true, Test::JudgeIntentions),
            (true, Test::Memory),
            (has("quality/unsteady-hands"), Test::UnsteadyHands),
            (sensitive, Test::SensitiveSystem),
            (has("quality/scorched"), Test::Scorched),
            (has("quality/symbiosis"), Test::Attunement),
            (self.mentor_test(rules).is_some(), Test::Mentor),
            (runs_walls, Test::WallRunning),
        ];
        let mut tests = made(tests);
        tests.extend(boosted.map(|a| Test::AttributeBoost(*a)));
        tests
    }

    /// The level of Attribute Boost for the attribute, own and from foci; `None` without it.
    fn boost_level(&self, rules: &Rules, attribute: Attribute) -> Option<u8> {
        let powers = self.active_powers(rules).into_iter();
        let boosts =
            powers.filter(|p| p.pick.id == ATTRIBUTE_BOOST && p.pick.attribute == Some(attribute));
        boosts.filter_map(|p| p.level).reduce(u8::saturating_add)
    }

    /// What limits the test, where that is no matter of the skill.
    pub fn test_limit(&self, rules: &Rules, test: Test) -> Option<u8> {
        (test == Test::WallRunning).then(|| self.attribute(rules, Attribute::Magic))
    }

    /// The hits the test needs, where that is always the same.
    pub fn test_threshold(&self, rules: &Rules, test: Test) -> Option<u8> {
        match test {
            Test::Surprise | Test::Attunement => Some(3),
            Test::UnsteadyHands | Test::SensitiveSystem | Test::Scorched => Some(4),
            Test::Mentor => self.mentor_test(rules)?.threshold,
            _ => None,
        }
    }

    pub(super) fn pool<'a>(
        &'a self,
        rules: &'a Rules,
        base: Vec<(BasePart, i32)>,
        scope: impl Fn(&'a PoolTarget, Source<'a>) -> Option<Scope<'a>>,
    ) -> DicePool<'a> {
        let mut bonuses = Vec::new();
        self.each_effect(rules, |effect, source| {
            let (kind, target, by, when) = match effect {
                Effect::Dice {
                    pool: Some(target),
                    by,
                    when,
                } => (BonusKind::Dice, target, by, when.as_deref()),
                Effect::Glitch {
                    pool: Some(target),
                    by,
                    when,
                } => (BonusKind::Glitch, target, by, when.as_deref()),
                Effect::Limit {
                    pool: Some(target),
                    by,
                    when,
                } => (BonusKind::Limit, target, by, when.as_deref()),
                Effect::Threshold { pool, by, when } => {
                    (BonusKind::Threshold, pool, by, when.as_deref())
                }
                Effect::Damage { pool, by, when } => (BonusKind::Damage, pool, by, when.as_deref()),
                Effect::Opposed { pool, by } => (BonusKind::Opposed, pool, by, None),
                _ => return,
            };
            if let Some(scope) = scope(target, source) {
                let by = amount(by, source);
                let bonus = Bonus {
                    kind,
                    scope,
                    when,
                    by,
                    source,
                };
                bonus.add_to(&mut bonuses);
            }
        });
        only_best_focus(&mut bonuses);
        DicePool { base, bonuses }
    }

    /// Dice, limits and glitches for the tests a condition describes rather than a pool.
    pub fn situational_dice<'a>(&'a self, rules: &'a Rules) -> Vec<Bonus<'a>> {
        let mut dice = Vec::new();
        self.each_effect(rules, |effect, source| {
            let (kind, pool, by, when) = match effect {
                Effect::Dice { pool, by, when } => (BonusKind::Dice, pool, by, when),
                Effect::Glitch { pool, by, when } => (BonusKind::Glitch, pool, by, when),
                Effect::Limit { pool, by, when } => (BonusKind::Limit, pool, by, when),
                _ => return,
            };
            if pool.is_none() {
                let bonus = Bonus {
                    kind,
                    // Foci for other spells help against others.
                    scope: source.spells().map_or(Scope::All, Scope::Spell),
                    when: when.as_deref(),
                    by: amount(by, source),
                    source,
                };
                bonus.add_to(&mut dice);
            }
        });
        dice
    }

    /// Core p.101, from the augmented ratings.
    pub fn limit<'a>(&'a self, rules: &'a Rules, limit: Limit) -> Value<'a> {
        let a = |attribute| self.part(rules, attribute);
        let parts = match limit {
            Limit::Physical => [Attribute::Strength, Attribute::Body, Attribute::Reaction].map(a),
            Limit::Mental => [Attribute::Logic, Attribute::Intuition, Attribute::Willpower].map(a),
            Limit::Social => [
                a(Attribute::Charisma),
                a(Attribute::Willpower),
                self.essence_part(rules),
            ],
        };
        let mut bonuses = self.stat_bonuses(rules, BonusKind::Limit, |stat, source| match stat {
            Stat::Limit(LimitRef::Fixed(l)) => i32::from(*l == limit),
            Stat::Limit(LimitRef::Chosen) => source.limit_share(limit).into(),
            Stat::AllLimits => 1,
            _ => 0,
        });
        if limit == Limit::Social {
            let stigmas = self.stat_value(rules, Stat::Stigma).bonuses.into_iter();
            let thirds = stigmas.skip(2).step_by(3);
            bonuses.extend(thirds.map(|b| Bonus {
                kind: BonusKind::Limit,
                by: -1,
                ..b
            }));
        }
        Value {
            base: Base::Limit(parts),
            bonuses,
        }
    }

    /// What is left, rounded up (Core p.95).
    fn essence_part(&self, rules: &Rules) -> (BasePart, i32) {
        let essence = self.essence(rules).max(Essence::default());
        (BasePart::Essence(essence), essence.rounded_up() as i32)
    }

    /// The `modify` effects, each times how often its stat `applies` for the pick.
    fn stat_bonuses<'a>(
        &'a self,
        rules: &'a Rules,
        kind: BonusKind,
        applies: impl Fn(&Stat, Source) -> i32,
    ) -> Vec<Bonus<'a>> {
        let mut bonuses = Vec::new();
        self.each_effect(rules, |effect, source| {
            if let Effect::Modify { stat, by } = effect {
                let bonus = Bonus {
                    kind,
                    scope: Scope::All,
                    when: None,
                    by: applies(stat, source) * amount(by, source),
                    source,
                };
                bonus.add_to(&mut bonuses);
            }
        });
        bonuses
    }

    /// A stat only effects give.
    pub fn stat_value<'a>(&'a self, rules: &'a Rules, wanted: Stat) -> Value<'a> {
        self.value(rules, Vec::new(), BonusKind::Value, &[wanted])
    }

    pub(super) fn value<'a>(
        &'a self,
        rules: &'a Rules,
        base: Vec<(BasePart, i32)>,
        kind: BonusKind,
        stats: &[Stat],
    ) -> Value<'a> {
        Value {
            base: Base::Sum(base),
            bonuses: self.stat_bonuses(rules, kind, |stat, _| stats.contains(stat).into()),
        }
    }

    pub(super) fn part(&self, rules: &Rules, attribute: Attribute) -> (BasePart, i32) {
        let rating = self.attribute(rules, attribute);
        (BasePart::Attribute(attribute), rating.into())
    }

    /// Without the dice, which the bonuses add to.
    pub fn initiative<'a>(&'a self, rules: &'a Rules) -> Value<'a> {
        let base = [Attribute::Reaction, Attribute::Intuition].map(|a| self.part(rules, a));
        let dice = BonusKind::InitiativeDice;
        let mut value = self.value(rules, base.into(), dice, &[Stat::InitiativeDice]);
        // Not cumulative with any other enhancement (RF p.148, SL-DE p.124).
        if !value.bonuses.iter().any(|b| b.by > 0) {
            for kind in [BonusKind::Value, dice] {
                let natural = self.value(rules, Vec::new(), kind, &[Stat::LightningReflexes]);
                value.bonuses.extend(natural.bonuses);
            }
        }
        value
    }

    /// The Physical monitor from Body and the cyberlimbs, the Stun monitor from Willpower.
    pub fn monitor<'a>(&'a self, rules: &'a Rules, attribute: Attribute) -> Value<'a> {
        let (limbs, stats): (_, &[Stat]) = match attribute {
            Attribute::Body => (
                self.limb_boxes(rules),
                &[Stat::ConditionMonitors, Stat::PhysicalMonitor],
            ),
            _ => (0, &[Stat::ConditionMonitors, Stat::StunMonitor]),
        };
        Value {
            base: Base::Monitor(self.part(rules, attribute), limbs),
            ..self.value(rules, Vec::new(), BonusKind::Boxes, stats)
        }
    }

    pub fn overflow<'a>(&'a self, rules: &'a Rules) -> Value<'a> {
        let base = vec![self.part(rules, Attribute::Body)];
        self.value(rules, base, BonusKind::Boxes, &[Stat::Overflow])
    }

    pub fn armor<'a>(&'a self, rules: &'a Rules) -> Value<'a> {
        let worn = self.worn_armor(rules);
        let mut base = vec![
            (BasePart::WornArmor, worn.rating.into()),
            (BasePart::Accessories, worn.bonus.into()),
        ];
        base.retain(|(_, n)| *n > 0);
        let stats = [Stat::Armor, Stat::HardenedArmor];
        self.value(rules, base, BonusKind::Value, &stats)
    }

    /// What the adept powers alone add, each target once per condition.
    pub fn power_bonuses<'a>(&'a self, rules: &'a Rules) -> Vec<SourceBonus<'a>> {
        let mut bonuses: Vec<SourceBonus> = Vec::new();
        self.each_effect(rules, |effect, source| {
            if !matches!(source, Source::Power(_)) {
                return;
            }
            let Some(new) = SourceBonus::of(effect, source) else {
                return;
            };
            let same =
                |b: &&mut SourceBonus| (&b.to, b.when, b.kind) == (&new.to, new.when, new.kind);
            match bonuses.iter_mut().find(same) {
                Some(bonus) => bonus.by += new.by,
                None => bonuses.push(new),
            }
        });
        for bonus in &mut bonuses {
            if matches!(bonus.to, BonusTo::Attribute(_)) {
                bonus.by = bonus.by.min(AUGMENTED_MAX);
            }
        }
        bonuses
    }

    /// The augmented rating: natural plus what `augmented` effects raise it by, at most
    /// `AUGMENTED_MAX` or what two implants made for it add together, less what others lower it
    /// by, the penalty for armor too heavy and what broken strictures take; 0 without the attribute.
    pub fn attribute(&self, rules: &Rules, attribute: Attribute) -> u8 {
        if !self.attributes.contains_key(&attribute) {
            return 0;
        }
        let natural = self.natural(rules, attribute);
        let (mut raised, mut lowered, mut reduced) = (0, 0, false);
        self.each_effect(rules, |effect, pick| match effect {
            Effect::Modify {
                stat: Stat::Augmented(r),
                by,
            } if names(r, pick, attribute) => match amount(by, pick) {
                by if by > 0 => raised += by,
                by => lowered -= by,
            },
            Effect::Modify {
                stat: Stat::ReducedToOne(a),
                ..
            } => reduced |= *a == attribute,
            _ => {}
        });
        if reduced {
            return 1;
        }
        let max = AUGMENTED_MAX.max(self.uncapped(rules, attribute));
        let penalty = match attribute {
            Attribute::Agility | Attribute::Reaction => self.worn_armor(rules).penalty,
            _ => 0,
        };
        lowered += i32::from(penalty) + i32::from(self.stricture_loss(attribute));
        let value = clamped(i32::from(natural) + raised.min(max) - lowered);
        self.frail(rules, attribute, value)
    }

    /// The value, at most the natural maximum of a Physical attribute if the body is too frail
    /// for more.
    pub(super) fn frail(&self, rules: &Rules, attribute: Attribute, value: u8) -> u8 {
        let physical = AttributeKind::Physical.attributes().contains(&attribute);
        let frail = physical && self.stat_bonus(rules, Stat::Frail) > 0;
        let max = self.attribute_max(rules, attribute).filter(|_| frail);
        max.map_or(value, |max| value.min(max))
    }

    /// Of a quality and drugs only the highest counts (ruling, user 2026-12-25).
    fn high_pain_tolerance(&self, rules: &Rules) -> u8 {
        let values = self.stat_value(rules, Stat::HighPainTolerance).bonuses;
        clamped(values.iter().map(|b| b.by).max().unwrap_or(0))
    }

    /// Elves and trolls do (Core p.137, GRW p.137), and so their variants.
    fn swims_far(&self, rules: &Rules) -> bool {
        let base = rules
            .metatype(&self.metatype)
            .and_then(|m| m.variant_of.as_deref());
        let base = base.unwrap_or(&self.metatype);
        ["metatype/elf", "metatype/troll"].contains(&base)
    }

    /// Core p.101, p.162 and p.169, from the augmented ratings and the effects.
    /// Test pools are [`Self::test_pool`].
    pub fn derived(&self, rules: &Rules) -> Derived {
        let a = |attribute| self.attribute(rules, attribute);
        let stat = |base, wanted| self.stat(rules, base, wanted);
        let limit = |limit| self.limit(rules, limit).total();
        let (str, int) = (a(Attribute::Strength), a(Attribute::Intuition));
        let initiative = self.initiative(rules);
        let (walk_rate, run_rate) = match self.stat_bonus(rules, Stat::Wheelchair) {
            1.. => WHEELCHAIR_RATES,
            _ => (stat(2, Stat::WalkRate), stat(4, Stat::RunRate)),
        };
        Derived {
            initiative: Initiative {
                base: clamped(initiative.base.value() + initiative.bonus_of(BonusKind::Value)),
                dice: clamped(1 + initiative.bonus_of(BonusKind::InitiativeDice))
                    .min(INITIATIVE_DICE_MAX),
            },
            astral_initiative: self.can_project(rules).then_some(Initiative {
                base: int * 2,
                dice: 2,
            }),
            physical_limit: limit(Limit::Physical),
            mental_limit: limit(Limit::Mental),
            social_limit: limit(Limit::Social),
            unlisted_limits: self.stat_bonus(rules, Stat::AllLimits),
            physical_monitor: self.monitor(rules, Attribute::Body).total(),
            stun_monitor: self.monitor(rules, Attribute::Willpower).total(),
            overflow: self.overflow(rules).total(),
            lift: u16::from(str) * 15,
            carry: u16::from(str) * 10,
            walk: a(Attribute::Agility).saturating_mul(walk_rate),
            run: a(Attribute::Agility).saturating_mul(run_rate),
            sprint_per_hit: stat(
                rules
                    .metatype(&self.metatype)
                    .map_or(0, |m| m.sprint_per_hit),
                Stat::SprintPerHit,
            ),
            swim: (a(Attribute::Agility).saturating_add(str)).div_ceil(2),
            swim_per_hit: if self.swims_far(rules) { 2 } else { 1 },
            armor: self.armor(rules).total(),
            hardened_armor: stat(0, Stat::HardenedArmor),
            hardened_mystic_armor: stat(0, Stat::HardenedMysticArmor),
            reach: stat(0, Stat::Reach),
            biofeedback_filtering: stat(0, Stat::BiofeedbackFiltering),
            wound_interval: stat(3, Stat::WoundInterval),
            wound_boxes_ignored: stat(self.high_pain_tolerance(rules), Stat::WoundBoxesIgnored),
            wound_boxes_shared: stat(0, Stat::WoundBoxesShared),
            no_wound_modifiers: stat(0, Stat::NoWoundModifiers) > 0,
            street_cred: self.street_cred().total(),
            notoriety: self.notoriety(rules).total(),
            public_awareness: self.public_awareness(rules).total(),
            sustain_free: stat(0, Stat::SustainFree),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct Derived {
    /// Also the Matrix AR initiative.
    pub initiative: Initiative,
    /// Only while projecting: who only perceives acts on the physical one.
    pub astral_initiative: Option<Initiative>,
    pub physical_limit: u8,
    pub mental_limit: u8,
    pub social_limit: u8,
    /// What changes a limit nothing here gives the number of, e.g. Force or level. That of a
    /// weapon or vehicle has it in it.
    pub unlisted_limits: i32,
    pub physical_monitor: u8,
    pub stun_monitor: u8,
    pub overflow: u8,
    /// Kilograms without a test.
    pub lift: u16,
    /// Kilograms carried without a test (Core p.152 / GRW p.422 errata).
    pub carry: u16,
    /// Meters per Combat Turn.
    pub walk: u8,
    pub run: u8,
    /// Meters added to `run` per hit on a Sprint test.
    pub sprint_per_hit: u8,
    /// Meters per Combat Turn (Core p.137, GRW p.137).
    pub swim: u8,
    /// Meters added to `swim` per hit on a Swimming test.
    pub swim_per_hit: u8,
    pub armor: u8,
    /// The part of `armor` that is hardened.
    pub hardened_armor: u8,
    pub hardened_mystic_armor: u8,
    pub reach: u8,
    pub biofeedback_filtering: u8,
    /// Damage boxes per -1 wound modifier.
    pub wound_interval: u8,
    /// Damage boxes not counted for wound modifiers, on each monitor.
    pub wound_boxes_ignored: u8,
    /// More of them, on one monitor or split between the two.
    pub wound_boxes_shared: u8,
    pub no_wound_modifiers: bool,
    pub street_cred: u8,
    pub notoriety: u8,
    pub public_awareness: u8,
    /// Highest Force or level sustained once without the penalty; 0 = none.
    pub sustain_free: u8,
}

pub static GUNNERY: SkillId = SkillId::new("skill/gunnery");

/// On tests the specialization covers (Core p.129, GRW p.129).
pub const SPECIALIZATION_DICE: i32 = 2;

/// Those that cover some attacks with any weapon of the skill, or tests with any vehicle; the rest
/// of what a weapon or vehicle doesn't name never covers one with it.
const AT_TIMES: [&str; 6] = [
    "extended-range-shots",
    "long-range-shots",
    "non-standard-ammunition",
    "remote",
    "remote-operation",
    "subduing-combat",
];

/// The specializations that can matter `against` it, one at most covering all of it.
fn specialized<'a>(pick: &'a SkillPick, against: Option<Against>) -> Vec<(&'a str, Specialized)> {
    let listed = pick.specializations.iter().map(String::as_str);
    let custom = pick.custom_specializations.iter().map(String::as_str);
    let some = |name| (name, Specialized::SomeTests);
    let Some(Against::Attack(fitting)) = against else {
        return listed.chain(custom).map(some).collect();
    };
    let mut fits = listed
        .clone()
        .filter(|name| fitting.iter().any(|f| f == name));
    if let Some(name) = fits.next() {
        return vec![(name, Specialized::Always)];
    }
    let at_times = listed.filter(|name| AT_TIMES.contains(name));
    at_times.chain(custom).map(some).collect()
}

const THREADING: &str = "resonance-action/thread-complex-form";

/// Core p.159, GRW p.161.
const INITIATIVE_DICE_MAX: u8 = 5;

/// What Agility is multiplied by to walk and to run, whatever else would change it
/// (RF p.157, SL-DE p.135).
const WHEELCHAIR_RATES: (u8, u8) = (3, 4);

/// The most all sources together add to an attribute (GRW p.78).
const AUGMENTED_MAX: i32 = 4;

/// What an adept power or an item adds to one target.
#[derive(Debug, PartialEq, Eq)]
pub struct SourceBonus<'a> {
    pub to: BonusTo<'a>,
    /// The condition it needs.
    pub when: Option<&'a str>,
    pub kind: BonusKind,
    pub by: i32,
}

impl<'a> SourceBonus<'a> {
    /// What the effect adds; `None` for a granted quality, and where the pick's Rating or
    /// choice adds nothing.
    // shortcut: no power, gear, mentor or tradition has another kind of effect, tests count them; add them here once one does.
    pub fn of(effect: &'a Effect, source: Source<'a>) -> Option<Self> {
        let (to, by, when, kind) = match effect {
            Effect::Modify { stat, by } => {
                let kind = match stat {
                    Stat::InitiativeDice | Stat::HotSimDice => BonusKind::InitiativeDice,
                    Stat::ConditionMonitors
                    | Stat::PhysicalMonitor
                    | Stat::StunMonitor
                    | Stat::WoundBoxesIgnored
                    | Stat::WoundBoxesShared
                    | Stat::HighPainTolerance => BonusKind::Boxes,
                    _ => BonusKind::Value,
                };
                (BonusTo::stat(stat, source), by, None, kind)
            }
            Effect::Dice { pool, by, when }
            | Effect::Glitch { pool, by, when }
            | Effect::Limit { pool, by, when } => {
                let pool = pool.as_ref();
                let to = pool.map_or(BonusTo::Situation, |p| BonusTo::pool(p, source));
                let kind = match effect {
                    Effect::Dice { .. } => BonusKind::Dice,
                    Effect::Glitch { .. } => BonusKind::Glitch,
                    _ => BonusKind::Limit,
                };
                (to, by, when.as_deref(), kind)
            }
            Effect::Damage { pool, by, when } => {
                let to = BonusTo::pool(pool, source);
                (to, by, when.as_deref(), BonusKind::Damage)
            }
            Effect::Threshold { pool, by, when } => {
                let to = BonusTo::pool(pool, source);
                (to, by, when.as_deref(), BonusKind::Threshold)
            }
            Effect::Opposed { pool, by } => {
                (BonusTo::pool(pool, source), by, None, BonusKind::Opposed)
            }
            _ => return None,
        };
        let by = amount(by, source);
        (by != 0).then_some(SourceBonus { to, when, kind, by })
    }
}

impl GearPick {
    /// What the item does by itself, a power in it included, its parts and what needs WiFi
    /// left out; the qualities it grants are in its data.
    pub fn bonuses<'a>(&'a self, rules: &'a Rules) -> Vec<SourceBonus<'a>> {
        let mut bonuses = self.bonuses_of(self.gear(rules).map_or(&[], |g| &g.effects));
        if let Some(pick) = &self.power {
            let source = Source::Power(ActivePower {
                pick,
                level: pick.level,
                focus: Some(self),
            });
            let effects = pick.power(rules).map_or(&[][..], |p| &p.effects);
            bonuses.extend(effects.iter().filter_map(|e| SourceBonus::of(e, source)));
        }
        // While its choice is still to be made there is nothing to name.
        bonuses.retain(|b| !b.to.is_open());
        bonuses
    }

    /// What the item does more while its WiFi is on.
    pub fn wifi_bonuses<'a>(&'a self, rules: &'a Rules) -> Vec<SourceBonus<'a>> {
        self.bonuses_of(self.gear(rules).map_or(&[], |g| &g.wifi_effects))
    }

    pub(super) fn bonuses_of<'a>(&'a self, effects: &'a [Effect]) -> Vec<SourceBonus<'a>> {
        let source = Source::Gear {
            pick: self,
            host: None,
            device: true,
        };
        let bonuses = effects.iter().filter_map(|e| SourceBonus::of(e, source));
        bonuses.collect()
    }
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
    /// Whether it depends on a choice the pick lacks.
    fn is_open(&self) -> bool {
        matches!(
            self,
            BonusTo::Pool(PoolTarget::Skill(SkillRef::Chosen))
                | BonusTo::Stat(
                    Stat::Augmented(AttributeRef::Chosen) | Stat::Limit(LimitRef::Chosen)
                )
        )
    }

    fn stat(stat: &'a Stat, source: Source) -> Self {
        let attribute = match stat {
            Stat::Augmented(AttributeRef::Fixed(a)) => Some(*a),
            Stat::Augmented(AttributeRef::Chosen) => source.attribute(),
            _ => None,
        };
        let limit = match stat {
            Stat::Limit(LimitRef::Fixed(l)) => Some(*l),
            Stat::Limit(LimitRef::Chosen) => match source {
                Source::Power(p) => p.pick.limit,
                _ => None,
            },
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
    pub id: &'a QualityId,
    /// The detail the grant names, one of the quality's `details`.
    pub detail: Option<&'a str>,
    /// The karma part options the grant names.
    pub parts: &'a BTreeMap<String, String>,
    pub by: Source<'a>,
}

impl GrantedQuality<'_> {
    /// The same as a pick of the character's own.
    pub fn as_pick(&self) -> QualityPick {
        QualityPick {
            id: self.id.clone(),
            detail: self.detail.map(|d| Picked::Listed(d.into())),
            parts: self.parts.clone(),
            ..Default::default()
        }
    }
}

/// A test's dice and where they come from.
#[derive(Debug, PartialEq)]
pub struct DicePool<'a> {
    pub base: Vec<(BasePart, i32)>,
    pub bonuses: Vec<Bonus<'a>>,
}

impl DicePool<'_> {
    /// The dice before situational modifiers.
    pub fn total(&self) -> i32 {
        self.total_with(0)
    }

    /// The dice with that many more.
    pub fn total_with(&self, more: i32) -> i32 {
        (self.sum() + more).max(0)
    }

    /// The total, but below 0 where the penalties take more than there is.
    pub fn sum(&self) -> i32 {
        self.base() + self.modifier()
    }

    /// That sum below 0, which further dice make up for first; `None` for any other.
    pub fn below_zero(&self) -> Option<i32> {
        Some(self.sum()).filter(|n| *n < 0)
    }

    /// The Rating of the skillsoft used in place of the skill.
    pub fn skillsoft(&self) -> Option<i32> {
        let soft = |(part, n): &(BasePart, i32)| (*part == BasePart::Skillsoft).then_some(*n);
        self.base.iter().find_map(soft)
    }

    pub fn base(&self) -> i32 {
        self.base.iter().map(|(_, n)| n).sum()
    }

    /// The dice that need no condition.
    pub(super) fn modifier(&self) -> i32 {
        let counted = self.bonuses.iter().filter(|b| b.in_total());
        counted.map(|b| b.by).sum()
    }
}

/// The tests that are made.
fn made<const N: usize>(tests: [(bool, Test); N]) -> Vec<Test> {
    let made = tests.into_iter().filter(|(made, _)| *made);
    made.map(|(_, test)| test).collect()
}

/// A value other than dice and where it comes from.
#[derive(Debug, PartialEq)]
pub struct Value<'a> {
    pub base: Base,
    /// None of them needs a condition.
    pub bonuses: Vec<Bonus<'a>>,
}

impl Value<'_> {
    pub fn total(&self) -> u8 {
        clamped(self.base.value().saturating_add(self.bonus()))
    }

    fn bonus(&self) -> i32 {
        self.bonuses.iter().map(|b| b.by).sum()
    }

    fn bonus_of(&self, kind: BonusKind) -> i32 {
        let bonuses = self.bonuses.iter().filter(|b| b.kind == kind);
        bonuses.map(|b| b.by).sum()
    }
}

/// How a value without bonuses comes about.
#[derive(Debug, PartialEq)]
pub enum Base {
    Sum(Vec<(BasePart, i32)>),
    /// A third of the sum, rounded up, the first counted twice.
    Limit([(BasePart, i32); 3]),
    /// 8 and half of it, rounded up, and the boxes for cyberlimbs.
    Monitor((BasePart, i32), i32),
}

impl Base {
    pub fn value(&self) -> i32 {
        match self {
            Base::Sum(parts) => parts.iter().fold(0, |sum, (_, n)| sum.saturating_add(*n)),
            Base::Limit([(_, twice), (_, b), (_, c)]) => (2 * twice + b + c + 2) / 3,
            Base::Monitor((_, n), limbs) => 8 + (n + 1) / 2 + limbs,
        }
    }
}

fn clamped(n: i32) -> u8 {
    n.clamp(0, 255) as u8
}

/// What a value is worked out from, before the effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BasePart {
    /// The skill's.
    Rating,
    /// The adept power's.
    Level,
    /// Used in place of the skill's; no Edge on the test.
    Skillsoft,
    /// Off the attribute without the skill.
    Defaulting,
    Attribute(Attribute),
    /// Of the limbs used where one of them is cyber.
    LimbAttribute(Attribute, Striking),
    /// The penalty for it.
    OffHand,
    /// The penalty for a bow with a Rating above the Strength used.
    HeavyBow,
    Armor,
    WornArmor,
    /// Worn with the armor, as far as Strength lets them count.
    Accessories,
    /// Exact; the value is rounded up.
    Essence(Essence),
    /// What a vehicle has in place of attributes.
    Pilot,
    /// What it has in place of the skill.
    Autosoft(Autosoft),
    /// Of the device or living persona.
    Matrix(MatrixAttribute),
    DeviceRating,
    /// A tenth of it, rounded down.
    KarmaEarned,
    /// By the gamemaster.
    Awarded,
    /// Lost or given up.
    Removed,
    /// Makes up for qualities that would take the start below 0.
    StartsAtZero,
}

/// What one source adds to a test or limit.
#[derive(Debug, Clone, PartialEq)]
pub struct Bonus<'a> {
    pub kind: BonusKind,
    pub scope: Scope<'a>,
    /// The condition it needs; listed, not added, as only the table knows if it applies.
    pub when: Option<&'a str>,
    pub by: i32,
    pub source: Source<'a>,
}

impl<'a> Bonus<'a> {
    fn specialized(name: &'a str, by: i32, covers: Specialized, source: Source<'a>) -> Self {
        Bonus {
            kind: BonusKind::Dice,
            scope: Scope::Specialization { name, covers },
            when: None,
            by,
            source,
        }
    }

    /// Whether a pool's total has it.
    pub fn in_total(&self) -> bool {
        let always = match self.scope {
            Scope::Specialization { covers, .. } => covers == Specialized::Always,
            scope => scope == Scope::All,
        };
        self.kind == BonusKind::Dice && always && self.when.is_none()
    }

    /// Whether it applies to every use of the pool.
    pub(super) fn is_general(&self) -> bool {
        self.when.is_none() && self.scope == Scope::All
    }

    /// Whether the total has it, or a value beside it: those have what always applies to the
    /// kinds in `beside`.
    pub fn is_counted(&self, beside: &[BonusKind]) -> bool {
        self.in_total() || self.is_general() && beside.contains(&self.kind)
    }

    /// Joins what the same source already adds. Of the same protection only the highest
    /// counts (Core p.448, GRW p.453), and so for enhancements in several devices worn.
    fn add_to(self, bonuses: &mut Vec<Bonus<'a>>) {
        // 0 = a karma part option the effect leaves out.
        if self.by == 0 {
            return;
        }
        let gear =
            |b: &Bonus| b.when.is_some() && matches!(b.source, Source::Gear { device: true, .. });
        let same = bonuses
            .iter_mut()
            .filter(|b| (b.kind, b.scope, b.when) == (self.kind, self.scope, self.when))
            .find(|b| gear(b) && gear(&self) || b.source == self.source);
        match same {
            Some(other) if !gear(&self) => other.by += self.by,
            Some(other) if other.by >= self.by => {}
            Some(other) => *other = self,
            None => bonuses.push(self),
        }
    }
}

/// What a bonus changes about a test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BonusKind {
    Dice,
    Threshold,
    /// The number of 1s that glitch it.
    Glitch,
    Limit,
    /// The Damage Value of an attack.
    Damage,
    /// Dice the opposing pool gets.
    Opposed,
    InitiativeDice,
    /// Damage boxes.
    Boxes,
    /// Any other value.
    Value,
}

/// Which of a skill's tests a bonus is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope<'a> {
    All,
    Action(&'a str),
    /// Against spirits of the type.
    Spirit(&'a str),
    /// Against spirits of every type but these.
    OtherSpirits(&'a [String]),
    /// With or against a spell, preparation or ritual of the category.
    Spell(SpellCategory),
    /// What the specialization covers.
    Specialization {
        name: &'a str,
        covers: Specialized,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Specialized {
    SomeTests,
    /// The attack the dice are for.
    Always,
    /// Some tests, with the learned skill instead of the skillsoft and so with Edge.
    LearnedInstead,
}

impl Scope<'_> {
    fn covers(self, against: Against) -> bool {
        match (self, against) {
            (Scope::Action(id), Against::Action(action)) => id == action,
            (Scope::Spirit(id), Against::Spirit(spirit)) => id == spirit,
            (Scope::OtherSpirits(not), Against::Spirit(spirit)) => !not.iter().any(|n| n == spirit),
            (Scope::Spell(c), Against::Spell(category)) => c == category,
            _ => false,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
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
    /// With a weapon, vehicle or complex form that these specializations of the skill cover.
    Attack(&'a [String]),
}

pub(super) static NO_PARTS: BTreeMap<String, String> = BTreeMap::new();

/// Where an effect comes from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Source<'a> {
    /// Not a pick: the metatype, the tradition, a drake power or a granted quality.
    Granted {
        /// The entry's language file.
        category: Category,
        id: &'a str,
        /// The karma part options a grant names.
        parts: &'a BTreeMap<String, String>,
        /// The initiate grade, for what a grade gave.
        level: Option<u8>,
    },
    Quality(&'a QualityPick),
    /// The mentor of the quality pick.
    Mentor(&'a QualityPick),
    Power(ActivePower<'a>),
    /// Worn gear and what it is part of.
    Gear {
        pick: &'a GearPick,
        host: Option<&'a GearPick>,
        /// Not a part of the body like bioware, whose bonus adds to a device's.
        device: bool,
    },
}

impl<'a> Source<'a> {
    /// For a skill set that names no choice of a pick.
    pub(super) const NONE: Source<'static> = Source::entry(Category::Skills, "");

    pub const fn entry(category: Category, id: &'a str) -> Self {
        Source::Granted {
            category,
            id,
            parts: &NO_PARTS,
            level: None,
        }
    }

    /// Something an initiate of the grade learned.
    pub const fn learned(category: Category, id: &'a str, grade: u8) -> Self {
        Source::Granted {
            category,
            id,
            parts: &NO_PARTS,
            level: Some(grade),
        }
    }

    pub(super) fn name(self) -> &'a str {
        match self {
            Source::Granted { .. } => "a granted quality",
            Source::Quality(p) | Source::Mentor(p) => &p.id,
            Source::Power(p) => &p.pick.id,
            Source::Gear { pick: p, .. } => &p.id,
        }
    }

    pub(crate) fn skill_key(self) -> Option<SkillKey<'a>> {
        match self {
            Source::Granted { .. } => None,
            Source::Gear { pick: p, .. } => {
                Some(SkillKey::Active(p.skill.as_ref()?, p.detail.as_ref()))
            }
            Source::Quality(p) | Source::Mentor(p) => p.skill_key(),
            Source::Power(ActivePower { pick: p, .. }) => {
                Some(SkillKey::Active(p.skill.as_ref()?, p.detail.as_ref()))
            }
        }
    }

    pub(crate) fn attribute(self) -> Option<Attribute> {
        match self {
            Source::Granted { .. } | Source::Gear { .. } => None,
            Source::Quality(p) | Source::Mentor(p) => p.attribute,
            Source::Power(p) => p.pick.attribute,
        }
    }

    /// Levels per limit of a quality's `chosen` limit effect.
    pub(crate) fn limits(self) -> &'a BTreeMap<Limit, u8> {
        static NONE: BTreeMap<Limit, u8> = BTreeMap::new();
        match self {
            Source::Quality(p) | Source::Mentor(p) => &p.limits,
            Source::Granted { .. } | Source::Gear { .. } | Source::Power(_) => &NONE,
        }
    }

    /// Levels of a `chosen` limit effect that go to `limit`.
    fn limit_share(self, limit: Limit) -> u8 {
        match self {
            Source::Granted { .. } | Source::Gear { .. } => 0,
            Source::Quality(p) | Source::Mentor(p) => p.limits.get(&limit).copied().unwrap_or(0),
            Source::Power(p) => u8::from(p.pick.limit == Some(limit)),
        }
    }

    pub(crate) fn matrix_action(self) -> Option<&'a str> {
        match self {
            Source::Quality(p) | Source::Mentor(p) => p.matrix_action.as_deref(),
            Source::Granted { .. } | Source::Power(_) | Source::Gear { .. } => None,
        }
    }

    /// Whether a test with these attributes is harder in withdrawal from what the pick names.
    fn withdrawal_affects(self, rules: &Rules, attributes: &[Attribute]) -> bool {
        let kind = match self {
            Source::Quality(p) => p.depends(rules),
            _ => None,
        };
        kind.is_some_and(|kind| attributes.iter().any(|a| kind.affects(*a)))
    }

    pub(crate) fn spirit(self) -> Option<&'a str> {
        match self {
            Source::Quality(p) | Source::Mentor(p) => p.spirit.as_deref(),
            Source::Gear { pick: p, .. } => p.spirit.as_deref(),
            Source::Granted { .. } | Source::Power(_) => None,
        }
    }

    /// The spells a focus is made for.
    fn spells(self) -> Option<SpellCategory> {
        match self {
            Source::Gear { pick, .. } => pick.spells,
            _ => None,
        }
    }

    pub(crate) fn group(self) -> Option<&'a str> {
        match self {
            Source::Quality(p) | Source::Mentor(p) => p.group.as_deref(),
            Source::Granted { .. } | Source::Power(_) | Source::Gear { .. } => None,
        }
    }
}

/// Whether the spirit type is `spirit`.
fn names_spirit(r: &SkillRef<String>, source: Source, spirit: &str) -> bool {
    match r {
        SkillRef::Id(id) => id == spirit,
        SkillRef::Chosen => source.spirit() == Some(spirit),
    }
}

/// An effect's amount for its source; only a pick has a rating, level or parts.
fn amount(by: &Amount, source: Source) -> i32 {
    match source {
        Source::Quality(p) | Source::Mentor(p) => match p.detail.as_ref().and_then(Picked::id) {
            Some(detail) => {
                let mut parts = p.parts.clone();
                parts.insert("detail".into(), detail.into());
                by.at(p.rating, &parts)
            }
            None => by.at(p.rating, &p.parts),
        },
        Source::Power(p) => {
            let detail = p.pick.detail.iter().filter_map(Picked::id);
            by.at(
                p.level,
                &detail.map(|d| ("detail".into(), d.into())).collect(),
            )
        }
        Source::Gear { pick: p, .. } => by.at(p.rating, &NO_PARTS),
        Source::Granted { parts, level, .. } => by.at(level, parts),
    }
}
