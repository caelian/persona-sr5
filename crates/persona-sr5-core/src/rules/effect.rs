use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{
    Attribute, GearCategory, MatrixAttribute, MentorTest, QualityId, SkillCategory, SkillId,
    SpellCategory, Tradition,
};
use crate::character::KnowledgeKind;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Effect {
    /// The quality without its Karma; `parts` picks its karma part options and `detail`
    /// one of its `details`.
    Grant {
        quality: QualityId,
        detail: Option<String>,
        #[serde(default)]
        parts: BTreeMap<String, String>,
    },
    Modify {
        stat: Stat,
        by: Amount,
    },
    /// The character picks one attribute; `then` applies to it via `"chosen"`.
    Choose {
        attribute: Vec<Attribute>,
        then: Vec<Effect>,
    },
    /// Dice added to every pool of `pool`; with `when`, only under that condition.
    /// Without `pool`, it applies to whatever test the condition describes.
    Dice {
        pool: Option<PoolTarget>,
        by: Amount,
        when: Option<String>,
    },
    /// Added to the test's threshold; negative makes it easier.
    Threshold {
        pool: PoolTarget,
        by: Amount,
        when: Option<String>,
    },
    /// Added to the number of 1s that glitch the test; negative glitches sooner. Without
    /// `pool` like `Dice`.
    Glitch {
        pool: Option<PoolTarget>,
        by: Amount,
        when: Option<String>,
    },
    /// Added to the limit of the pool's tests alone. Without `pool` like `Dice`.
    Limit {
        pool: Option<PoolTarget>,
        by: Amount,
        when: Option<String>,
    },
    /// Added to the Damage Value of attacks with the pool's skill.
    Damage {
        pool: PoolTarget,
        by: Amount,
        when: Option<String>,
    },
    /// Dice the opposing pool gets against the character's test.
    Opposed {
        pool: PoolTarget,
        by: Amount,
    },
    /// Cyberware costs this many times its Essence (Core p.83, GRW p.92).
    CyberwareEssence(u8),
    /// The body rejects bioware, written `"no-bioware"` (Core p.83, GRW p.92).
    NoBioware,
    /// The other hand is a main hand too, written `"no-off-hand"` (Core p.71, GRW p.83); with
    /// a second pair of arms the one the pick names (RF p.118, SL-DE p.95).
    NoOffHand,
    /// The specializations of the skill the pick names give no dice, written
    /// `"no-specialization"` (Core p.82, GRW p.96).
    NoSpecialization,
    /// Skills in the set without a rating can't be defaulted ("unaware", Core p.131,
    /// GRW p.131).
    Unaware(SkillSet),
    /// Skills in the set can't have a rating.
    ForbidSkills(SkillSet),
    /// Skill groups with a member in the set can't be learned.
    ForbidGroups(SkillSet),
    /// Ranks in the set cost `factor` times the Karma, and so does a group with a
    /// member in it. `skill-points` extends it to the skill, group and knowledge
    /// points; `specializations` to the specializations' Karma, and together with
    /// `skill-points` to their skill points.
    Cost {
        skills: SkillSet,
        factor: u8,
        #[serde(default, rename = "skill-points")]
        skill_points: bool,
        #[serde(default)]
        specializations: bool,
    },
    /// In play a rank in the set from rating `from` up, at most `to`, costs this much less
    /// `karma`, or more if negative, but not that of a group. It costs at least 1.
    RankDiscount {
        skills: SkillSet,
        from: u8,
        to: Option<u8>,
        karma: i8,
    },
    /// At creation the ranks of these knowledge skills together cost half the points and half
    /// the Karma, each rounded up; specializations cost the same as ever.
    HalfPrice(KnowledgeKind),
    /// Karma part option -> what the fund pays every month.
    TrustFund(BTreeMap<String, Fund>),
    /// Percent more or less time to learn something in play.
    Training {
        of: Trained,
        percent: i32,
    },
}

/// What training is for.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Trained {
    /// Attributes and skills of any kind, with their groups and specializations.
    Ratings,
    Attributes(AttributeKind),
    /// The group and its members.
    Group(String),
    /// The ranks of languages.
    Languages,
    /// The Magic attribute, magical skills, spells, preparations, rituals and enchantments.
    Magic,
}

impl Effect {
    /// The tests it changes, where it names them.
    pub(crate) fn pool(&self) -> Option<&PoolTarget> {
        match self {
            Effect::Dice { pool, .. }
            | Effect::Glitch { pool, .. }
            | Effect::Limit { pool, .. } => pool.as_ref(),
            Effect::Threshold { pool, .. }
            | Effect::Damage { pool, .. }
            | Effect::Opposed { pool, .. } => Some(pool),
            _ => None,
        }
    }

    pub(crate) fn skill_set(&self) -> Option<&SkillSet> {
        match self {
            Effect::Unaware(set)
            | Effect::ForbidSkills(set)
            | Effect::ForbidGroups(set)
            | Effect::Cost { skills: set, .. }
            | Effect::RankDiscount { skills: set, .. } => Some(set),
            _ => None,
        }
    }
}

/// The skills an effect covers.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkillSet {
    /// The members of a skill group: an id, or the pick's `group`.
    Group(SkillRef<String>),
    /// The active skills of a category.
    Category(SkillCategory),
    /// Knowledge skills of these kinds.
    Knowledge(Vec<KnowledgeKind>),
    /// Knowledge skills that can't be learned without reading.
    Reading,
    /// Active, knowledge and language skills.
    All,
    Skill(SkillId),
}

/// What each point rolled for a trust fund is worth.
pub(crate) const FUND_DICE_NUYEN: u32 = 100;

/// The lifestyle a trust fund pays, and what it leaves a month.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fund {
    pub lifestyle: String,
    pub nuyen: u32,
    /// D6 whose sum times `FUND_DICE_NUYEN` comes on top.
    #[serde(default)]
    pub dice: u8,
}

/// A fixed amount, one value per quality rating, one per option of a karma part, or
/// one per adept power level or gear Rating.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Amount {
    Flat(i32),
    PerRating(Vec<i32>),
    PerLevel {
        #[serde(rename = "per-level")]
        per_level: i32,
    },
    /// Karma part -> option -> value; a single part, options left out are 0.
    PerPart(BTreeMap<String, BTreeMap<String, i32>>),
}

impl Amount {
    /// The value at the pick's rating (an adept power's level, gear's Rating) and karma part
    /// options; a granted quality has neither and takes the first rating's value,
    /// a power without levels counts as level 1.
    pub(crate) fn at(&self, rating: Option<u8>, parts: &BTreeMap<String, String>) -> i32 {
        match self {
            Amount::Flat(by) => *by,
            Amount::PerLevel { per_level } => per_level * i32::from(rating.unwrap_or(1)),
            Amount::PerRating(by) => {
                let index = usize::from(rating.unwrap_or(1).max(1)) - 1;
                by.get(index).or(by.last()).copied().unwrap_or(0)
            }
            Amount::PerPart(by) => by
                .iter()
                .find_map(|(part, values)| values.get(parts.get(part)?))
                .copied()
                .unwrap_or(0),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PoolTarget {
    Skill(SkillRef),
    /// Every pool.
    All,
    /// Every pool but those that only resist something.
    Actions,
    /// Every pool that uses the attribute.
    Attribute(Attribute),
    /// Every pool that uses an attribute of the kind.
    Attributes(AttributeKind),
    /// Every pool that uses one of these, once however many of them it uses.
    AnyAttribute(Vec<Attribute>),
    /// Every pool that withdrawal from what the pick names makes harder.
    Dependency,
    /// Every pool of a skill in the category.
    Category(SkillCategory),
    /// Every pool of a knowledge skill, languages not among them.
    Knowledge,
    /// Every pool of a language.
    Language,
    Test(Test),
    MatrixAction(SkillRef<String>),
    /// The skill's tests against one spirit type, or with `except` against
    /// every type but those, also types a metamagic adds (FA p.74 Ancestor
    /// Shamans). The loader requires exactly one of the two.
    Spirit {
        skill: SkillId,
        #[serde(rename = "type")]
        spirit: Option<SkillRef<String>>,
        #[serde(default)]
        except: Vec<String>,
    },
    /// Tests casting a spell, preparation or ritual of the category.
    SpellCategory(SpellCategory),
    /// The skill's tests with or against spells of the category a focus is made for.
    ChosenSpells(SkillId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AttributeKind {
    /// Core p.51-52, GRW p.53.
    Physical,
    Mental,
}

impl AttributeKind {
    pub fn attributes(self) -> &'static [Attribute] {
        match self {
            AttributeKind::Physical => &[
                Attribute::Body,
                Attribute::Agility,
                Attribute::Reaction,
                Attribute::Strength,
            ],
            AttributeKind::Mental => &[
                Attribute::Willpower,
                Attribute::Logic,
                Attribute::Intuition,
                Attribute::Charisma,
            ],
        }
    }
}

/// Tests with a fixed formula.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Test {
    /// Core p.152, GRW p.152.
    Composure,
    JudgeIntentions,
    Memory,
    /// Body + armor (Core p.168, GRW p.171).
    DamageResistance,
    /// Body + Willpower + protective gear (Core p.409, GRW p.411).
    ToxinResistance,
    /// Reaction + Intuition, threshold 3 (Core p.192, GRW p.192).
    Surprise,
    /// Reaction + Intuition (Core p.173, GRW p.159).
    Defense,
    /// Body + Willpower for each hour of rest (Core p.207, GRW p.206).
    StunRecovery,
    /// Body x 2 for each day of rest (Core p.207, GRW p.206).
    PhysicalRecovery,
    /// Agility + Body (4) after a stressful encounter, for Unsteady Hands
    /// (Core p.87, GRW p.91).
    UnsteadyHands,
    /// Body + Willpower (4) before Drain or Fading, for Sensitive System; a failure adds 2
    /// to its value (GRW p.92 errata; Core p.83: Willpower (2)).
    SensitiveSystem,
    /// Body + Willpower (4) on entering VR or slotting a BTL chip, for Scorched
    /// (Core p.83, GRW p.91).
    Scorched,
    /// Body + Willpower (3) every month at home, for Symbiosis (RF p.122, SL-DE p.99).
    Attunement,
    /// The tradition's two attributes (Core p.279-280, GRW p.277-278).
    Drain,
    /// Drain from adept powers, Stun unless the power says otherwise
    /// (Core p.308, GRW p.308).
    AdeptDrain,
    /// Magic + the power's level, each hit raises the attribute (Core p.309, GRW p.308).
    AttributeBoost(Attribute),
    /// Running + Strength [Magic], a meter per hit (Core p.311, GRW p.311).
    WallRunning,
    /// Resonance + Willpower (Core p.251, GRW p.250).
    Fading,
    /// The mentor's attributes, mostly Charisma + Willpower, against its
    /// disadvantage (Core p.321-324, GRW p.320-323).
    Mentor,
    /// Logic + Willpower, also as the Withdrawal Test (Core p.414-415, GRW p.416-417).
    PsychologicalAddiction,
    /// The same with Body.
    PhysiologicalAddiction,
    /// Device Rating + Firewall (Core p.228, GRW p.226).
    MatrixDamage,
    /// Willpower + Firewall (Core p.229, GRW p.226).
    BiofeedbackDamage,
    /// Willpower + Sleaze, against Trace Icon (Core p.243, GRW p.237).
    TraceDefense,
    /// Against a spell that is resisted with attributes (Core p.283-292, GRW p.281-290).
    Spell(SpellAttack),
}

/// Spells by what resists them. Indirect combat spells need a Defense test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpellAttack {
    DirectMana,
    DirectPhysical,
    Detection,
    ManaIllusion,
    PhysicalIllusion,
    MentalControl,
    PhysicalChange,
}

impl SpellAttack {
    pub const ALL: [SpellAttack; 7] = [
        SpellAttack::DirectMana,
        SpellAttack::DirectPhysical,
        SpellAttack::Detection,
        SpellAttack::ManaIllusion,
        SpellAttack::PhysicalIllusion,
        SpellAttack::MentalControl,
        SpellAttack::PhysicalChange,
    ];

    fn attributes(self) -> &'static [Attribute] {
        match self {
            SpellAttack::DirectMana => &[Attribute::Willpower],
            SpellAttack::DirectPhysical => &[Attribute::Body],
            SpellAttack::Detection => &[Attribute::Willpower, Attribute::Logic],
            SpellAttack::ManaIllusion | SpellAttack::MentalControl => {
                &[Attribute::Logic, Attribute::Willpower]
            }
            SpellAttack::PhysicalIllusion => &[Attribute::Intuition, Attribute::Logic],
            SpellAttack::PhysicalChange => &[Attribute::Body, Attribute::Strength],
        }
    }

    /// Whether what helps under the condition always helps against these spells, or, if
    /// `Some(false)`, only at times.
    pub(crate) fn meets(self, condition: &str) -> Option<bool> {
        let illusion = matches!(
            self,
            SpellAttack::ManaIllusion | SpellAttack::PhysicalIllusion
        );
        let (concerns, always) = match condition {
            "condition/resisting-spells" | "condition/resisting-spells-and-preparations" => {
                (true, true)
            }
            "condition/resisting-detection-spells" => (self == SpellAttack::Detection, true),
            "condition/resisting-illusions" => (illusion, true),
            "condition/resisting-mind-control" => (self == SpellAttack::MentalControl, true),
            "condition/resisting-spells-of-the-focus" => (true, false),
            "condition/resisting-detection-spells-in-stillness" => {
                (self == SpellAttack::Detection, false)
            }
            _ => (false, false),
        };
        concerns.then_some(always)
    }
}

impl Test {
    /// Whether it only resists something or recovers, which is no action.
    pub(crate) fn resists(self) -> bool {
        match self {
            Test::DamageResistance
            | Test::ToxinResistance
            | Test::StunRecovery
            | Test::PhysicalRecovery
            | Test::Drain
            | Test::AdeptDrain
            | Test::Fading
            | Test::SensitiveSystem
            | Test::Scorched
            | Test::Mentor
            | Test::PsychologicalAddiction
            | Test::PhysiologicalAddiction
            | Test::MatrixDamage
            | Test::BiofeedbackDamage
            | Test::Spell(_) => true,
            Test::Composure
            | Test::JudgeIntentions
            | Test::Memory
            | Test::Surprise
            | Test::Defense
            | Test::UnsteadyHands
            | Test::Attunement
            | Test::AttributeBoost(_)
            | Test::WallRunning
            | Test::TraceDefense => false,
        }
    }

    /// The formula's attributes; `Character::test_pool` adds armor and what the persona has.
    /// Drain without a tradition has none, nor `Mentor` without a mentor test.
    pub(crate) fn attributes<'a>(
        self,
        tradition: Option<&'a Tradition>,
        mentor: Option<&'a MentorTest>,
    ) -> &'a [Attribute] {
        match self {
            Test::Drain => tradition.map_or(&[], |t| &t.drain),
            Test::Spell(attack) => attack.attributes(),
            Test::Composure => &[Attribute::Charisma, Attribute::Willpower],
            Test::JudgeIntentions => &[Attribute::Charisma, Attribute::Intuition],
            Test::Memory | Test::PsychologicalAddiction => {
                &[Attribute::Logic, Attribute::Willpower]
            }
            Test::DamageResistance => &[Attribute::Body],
            Test::Surprise | Test::Defense => &[Attribute::Reaction, Attribute::Intuition],
            Test::UnsteadyHands => &[Attribute::Agility, Attribute::Body],
            Test::PhysicalRecovery => &[Attribute::Body, Attribute::Body],
            Test::ToxinResistance
            | Test::StunRecovery
            | Test::AdeptDrain
            | Test::SensitiveSystem
            | Test::Scorched
            | Test::Attunement
            | Test::PhysiologicalAddiction => &[Attribute::Body, Attribute::Willpower],
            Test::AttributeBoost(_) => &[Attribute::Magic],
            Test::WallRunning => &[Attribute::Strength],
            Test::Fading => &[Attribute::Resonance, Attribute::Willpower],
            Test::Mentor => mentor.map_or(&[], |t| &t.attributes),
            Test::MatrixDamage => &[],
            Test::BiofeedbackDamage | Test::TraceDefense => &[Attribute::Willpower],
        }
    }
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stat {
    AttributeMax(AttributeRef),
    /// Bonus on top of the natural rating, for pools, limits and initiative only.
    Augmented(AttributeRef),
    /// Above 0: the augmented attribute is 1, whatever else changes it.
    ReducedToOne(Attribute),
    /// Initiative Dice beyond the first.
    InitiativeDice,
    /// As many points of Initiative and Initiative Dice, but none beside other Initiative Dice.
    LightningReflexes,
    /// Added to the Initiative Score for one Combat Turn once the power is used, so no part of
    /// Initiative.
    InitiativeBoost,
    /// Above 0: nothing raises a Physical attribute above its natural maximum.
    Frail,
    /// Added to the attribute of a cyberdeck that `GearPick::overclocked` names.
    Overclocking,
    /// Initiative Dice of a living persona in hot-sim beyond those of hot-sim.
    HotSimDice,
    /// Free native languages at creation.
    NativeLanguages,
    /// Damage Overflow boxes (Core p.101).
    Overflow,
    BiofeedbackFiltering,
    Reach,
    /// Strength for shooting a bow without penalty, not for its damage or range.
    BowStrength,
    /// Strength for the range of thrown weapons.
    ThrowingRange,
    /// AP of attacks without a weapon.
    UnarmedAp,
    /// Damage of attacks without a weapon, but not with a cyberlimb.
    UnarmedDamage,
    /// Above 0: the same attacks do Physical damage instead of Stun.
    UnarmedPhysical,
    /// Above 0: any attack without a weapon does Physical or Stun damage as the attacker likes.
    UnarmedEither,
    /// Above 0: kicks are attacks of their own, with this much more damage.
    KickDamage,
    /// Above 0: there is a second pair of arms.
    SecondArms,
    /// Added to the 2 that Agility is multiplied by for the Walk rate.
    WalkRate,
    /// Added to the 4 that Agility is multiplied by for the Run rate.
    RunRate,
    /// Above 0: the character moves by wheelchair, at its rates.
    Wheelchair,
    /// Meters more for each hit on a Sprint test.
    SprintPerHit,
    Armor,
    /// Armor whose rating also stops weaker attacks outright (Core p.397, GRW p.401).
    HardenedArmor,
    /// The same against attacks on the astral plane.
    HardenedMysticArmor,
    /// Boxes of damage per -1 wound modifier (Core p.169).
    WoundInterval,
    /// Damage boxes not counted for wound modifiers, on each monitor.
    WoundBoxesIgnored,
    /// The same, but in all: on one monitor or split between the two (Core p.460, GRW p.466).
    WoundBoxesShared,
    /// The same as `WoundBoxesIgnored`, but of several only the highest counts (ruling,
    /// user 2026-12-25).
    HighPainTolerance,
    /// Above 0: no wound modifiers at all.
    NoWoundModifiers,
    /// Core p.368, GRW p.371; never below 0.
    Notoriety,
    PublicAwareness,
    /// Above 0: a cap on Public Awareness and on lifestyles kept for longer than a month.
    Erased,
    /// Nuyen a month from a day job.
    Salary,
    /// What the salary is multiplied by, if there is one.
    SalaryFactor,
    Limit(LimitRef),
    /// A look others shun; every three lower the Social limit by 1 (RF p.123, SL-DE p.100).
    Stigma,
    /// Every limit, that of a weapon or device too (ruling, user 2026-12-25).
    AllLimits,
    /// The highest rating at creation.
    SkillMax(SkillRef),
    /// Extra services from each spirit of the type, or of every type (`ANY_SPIRIT`).
    SpiritServices(SkillRef<String>),
    /// Highest Force or level of the one spell or complex form sustained without
    /// the sustaining penalty.
    SustainFree,
    /// Boxes on both condition monitors.
    ConditionMonitors,
    PhysicalMonitor,
    StunMonitor,
    /// Spells learned for free besides the magic option's, the only ones an
    /// adept may have.
    FreeSpells,
    /// Percent on top of what a lifestyle costs the character.
    LifestyleCost,
    /// Percent on top of what clothing and armor cost, without the parts in them.
    ClothingCost,
    /// Percent on top of what vehicles cost without the parts in them, but not drones nor what has
    /// a rigger interface.
    VehicleCost,
    /// How many levels above the one chosen a lifestyle is paid for.
    LifestyleLevel,
    /// Nuyen a month, unless a lifestyle covers it.
    Upkeep,
    /// Up to this much Karma may be turned into nuyen, if that is more than usual.
    GearKarma,
    /// Nuyen to spend at creation, in place of any that Karma is turned into.
    BorrowedNuyen,
    /// Free Karma per point of Charisma for contacts of a high Connection alone, see
    /// `Character::is_high_contact`.
    HighContacts,
    /// How many items may exceed the usual Availability at creation, see `RESTRICTED_GEAR_MAX`.
    RestrictedGear,
    /// Added to Magic for the Force of foci in use without a risk of addiction.
    FocusAddiction,
    /// Power of the toxins the character uses.
    ToxinPower,
    /// Points of `WeaponModification`s one weapon can have.
    WeaponModifications,
    /// Concealability of what the character hides, for up to Agility / 2 (rounded up) items.
    HiddenItems,
    /// Of the device a program runs on; only programs have it.
    Matrix(MatrixAttribute),
    /// How many more programs run on the device; only programs have it.
    ProgramSlots,
}

/// A skill id, or the one the pick names in `skill` or `knowledge`; in a
/// `SkillSet`, a skill group id or the pick's `group`; as a Matrix action target, an
/// action id or the pick's `matrix-action`; as a spirit type, a spirit id or the
/// pick's `spirit`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkillRef<I = SkillId> {
    Chosen,
    #[serde(untagged)]
    Id(I),
}

/// Whether a quality pick has to name a skill group.
pub fn chooses_group(effects: &[Effect]) -> bool {
    effects
        .iter()
        .any(|e| matches!(e.skill_set(), Some(SkillSet::Group(SkillRef::Chosen))))
}

/// Whether a quality pick has to name a Matrix action.
pub fn chooses_matrix_action(effects: &[Effect]) -> bool {
    effects.iter().any(|e| {
        matches!(
            e,
            Effect::Dice {
                pool: Some(PoolTarget::MatrixAction(SkillRef::Chosen)),
                ..
            }
        )
    })
}

/// Whether a quality pick has to name a spirit type.
pub fn chooses_spirit(effects: &[Effect]) -> bool {
    effects.iter().any(|e| match e {
        Effect::Modify {
            stat: Stat::SpiritServices(SkillRef::Chosen),
            ..
        } => true,
        _ => matches!(
            e.pool(),
            Some(PoolTarget::Spirit {
                spirit: Some(SkillRef::Chosen),
                ..
            })
        ),
    })
}

/// Whether a quality pick names what the character is addicted to.
pub fn chooses_dependency(effects: &[Effect]) -> bool {
    effects
        .iter()
        .any(|e| e.pool() == Some(&PoolTarget::Dependency))
}

/// Whether a pick has to name a skill.
pub fn chooses_skill(effects: &[Effect]) -> bool {
    effects.iter().any(|e| match e {
        Effect::Modify {
            stat: Stat::SkillMax(SkillRef::Chosen),
            ..
        } => true,
        Effect::Choose { then, .. } => chooses_skill(then),
        _ => matches!(e.pool(), Some(PoolTarget::Skill(SkillRef::Chosen))),
    })
}

/// Whether a power pick has to name an attribute.
pub(crate) fn chooses_attribute(effects: &[Effect]) -> bool {
    effects.iter().any(|e| {
        matches!(
            e,
            Effect::Modify {
                stat: Stat::AttributeMax(AttributeRef::Chosen)
                    | Stat::Augmented(AttributeRef::Chosen),
                ..
            }
        )
    })
}

/// Whether a pick has to name a limit.
pub fn chooses_limit(effects: &[Effect]) -> bool {
    effects.iter().any(|e| match e {
        Effect::Modify {
            stat: Stat::Limit(LimitRef::Chosen),
            ..
        } => true,
        Effect::Choose { then, .. } => chooses_limit(then),
        _ => false,
    })
}

/// An inherent limit, or the pick's `limits` share for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LimitRef {
    Chosen,
    #[serde(untagged)]
    Fixed(Limit),
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Limit {
    Physical,
    Mental,
    Social,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AttributeRef {
    Chosen,
    #[serde(untagged)]
    Fixed(Attribute),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Requirement {
    All(Vec<Requirement>),
    Any(Vec<Requirement>),
    Not(Box<Requirement>),
    Quality(QualityId),
    /// The quality with one of these karma part options.
    QualityOption {
        id: QualityId,
        options: Vec<String>,
    },
    Metatype(String),
    /// A magic user, written `"magic"`: a magic type with the Magic attribute,
    /// whatever the current rating. Technomancers have a magic type but only
    /// Resonance.
    Magic,
    MagicType(String),
    Tradition(String),
    /// The natural attribute at `min`.
    Attribute {
        id: Attribute,
        min: u8,
    },
    /// The aspected magician's skill group.
    Aspect(String),
    AdeptPower(String),
    /// Learned at a grade of initiation before.
    Metamagic(String),
    /// Any grade of initiation, written `"initiate"`.
    Initiate,
    Ritual(String),
    /// Followers of the tradition summon this type of spirit.
    Spirit(String),
    /// An item, by itself or in another, in use or not.
    Gear(String),
    /// The same for any item of the category.
    GearOf(GearCategory),
    /// A bought power of the dracoform.
    DrakePower(String),
    /// The skill is available to the character.
    Skill(SkillId),
    /// The skill at `min`, listed per level of the quality, the last for any
    /// further level; with one of `specializations`, or `min` + 2 without
    /// (FA p.31 / VK p.33).
    SkillRating {
        id: SkillId,
        min: Vec<u8>,
        #[serde(default)]
        specializations: Vec<String>,
    },
    /// A knowledge skill at `min`, per level like `SkillRating`.
    KnowledgeRating {
        id: String,
        min: Vec<u8>,
    },
    /// `count` academic knowledge skills at `min`.
    AcademicSkills {
        count: usize,
        min: u8,
    },
    /// `count` learned spells of the category.
    SpellsOf {
        category: SpellCategory,
        count: usize,
    },
    /// `count` learned spells out of these; each version counts.
    SpellsAmong {
        ids: Vec<String>,
        count: usize,
    },
    /// At least this much Essence, in points.
    Essence(u8),
    /// The quality is taken at no higher level.
    RatingMax(u8),
    /// No more Notoriety than this.
    NotorietyMax(u8),
    /// A fake SIN of at least this Rating that isn't burned.
    FakeSin(u8),
    /// No restricted or forbidden implant, written `"legal-augmentations"`.
    LegalAugmentations,
    /// A contact with at least this Connection.
    Contact(u8),
    /// Needs something the data does not have yet, written `"unavailable"`.
    Unavailable,
}
