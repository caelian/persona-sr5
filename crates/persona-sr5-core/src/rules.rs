//! Rules data as authored in `data/`. Names and book references live in the
//! per-language files under `data/lang/<language>/`, keyed by entry id.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::{fmt, fs, io};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::character::{KnowledgeKind, Level, Priority};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    pub id: String,
    pub code: String,
    pub name: String,
    pub language: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metatype {
    pub id: String,
    /// Meters added to the Run rate per hit on a Sprint test.
    #[serde(rename = "sprint-per-hit")]
    pub sprint_per_hit: u8,
    pub attributes: MetatypeAttributes,
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// Has rules effects that `effects` does not (fully) express yet.
    #[serde(default)]
    pub unmodelled: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetatypeAttributes {
    pub body: Range,
    pub agility: Range,
    pub reaction: Range,
    pub strength: Range,
    pub willpower: Range,
    pub logic: Range,
    pub intuition: Range,
    pub charisma: Range,
    pub edge: Range,
}

impl MetatypeAttributes {
    /// `None` for Magic and Resonance, which no metatype rates.
    pub fn get(&self, attribute: Attribute) -> Option<&Range> {
        Some(match attribute {
            Attribute::Body => &self.body,
            Attribute::Agility => &self.agility,
            Attribute::Reaction => &self.reaction,
            Attribute::Strength => &self.strength,
            Attribute::Willpower => &self.willpower,
            Attribute::Logic => &self.logic,
            Attribute::Intuition => &self.intuition,
            Attribute::Charisma => &self.charisma,
            Attribute::Edge => &self.edge,
            Attribute::Magic | Attribute::Resonance => return None,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MagicType {
    pub id: String,
    /// Magic or Resonance.
    pub attribute: Attribute,
    /// Skill groups of which the character picks one; empty = no aspect.
    #[serde(default)]
    pub aspects: Vec<String>,
}

/// Natural minimum and maximum; augmented limits are derived.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Range {
    pub min: u8,
    pub max: u8,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillGroup {
    pub id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    pub id: String,
    pub category: SkillCategory,
    pub attribute: Attribute,
    pub group: Option<String>,
    pub defaultable: bool,
    /// Taken once per weapon or vehicle; each pick names it in `detail`.
    #[serde(default)]
    pub specific: bool,
    #[serde(default)]
    pub specializations: Vec<String>,
    /// Who may take the skill at all; absent = everyone.
    pub requires: Option<Requirement>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quality {
    pub id: String,
    pub kind: QualityKind,
    /// Absent, like `ratings` and `karma_parts`, for qualities that can only be granted.
    pub karma: Option<u16>,
    /// Karma for rating 1, 2, ...; replaces `karma` for rated qualities.
    #[serde(default)]
    pub ratings: Vec<u16>,
    /// Part name -> its options in book order; one option per part, added up.
    /// Replaces `karma` for compound costs.
    #[serde(default, rename = "karma-parts")]
    pub karma_parts: BTreeMap<String, Vec<PartOption>>,
    #[serde(default)]
    pub effects: Vec<Effect>,
    pub requires: Option<Requirement>,
    /// May be picked more than once, with a different `detail` each time.
    #[serde(default)]
    pub repeatable: bool,
    /// The lowest rating the chosen skill may have.
    #[serde(rename = "skill-min")]
    pub skill_min: Option<u8>,
    /// Has rules effects that `effects` does not (fully) express yet.
    #[serde(default)]
    pub unmodelled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Attribute {
    Body,
    Agility,
    Reaction,
    Strength,
    Willpower,
    Logic,
    Intuition,
    Charisma,
    Edge,
    Magic,
    Resonance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkillCategory {
    Combat,
    Physical,
    Social,
    Magical,
    Resonance,
    Technical,
    Vehicle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QualityKind {
    Positive,
    Negative,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartOption {
    pub id: String,
    pub karma: u16,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Effect {
    Grant {
        quality: String,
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
    /// Added to the number of 1s that glitch the test; negative glitches sooner.
    Glitch {
        pool: PoolTarget,
        by: Amount,
        when: Option<String>,
    },
    /// Skills in the set without a rating can't be defaulted ("unaware", Core p.131,
    /// GRW p.131).
    Unaware(SkillSet),
    /// Skills in the set can't have a rating.
    ForbidSkills(SkillSet),
    /// Skill groups with a member in the set can't be learned.
    ForbidGroups(SkillSet),
    /// Ranks in the set cost `factor` times the Karma, and so does a group with a
    /// member in it. The flags extend it to the skill points for ranks and to the
    /// Karma for specializations.
    Cost {
        skills: SkillSet,
        factor: u8,
        #[serde(default, rename = "skill-points")]
        skill_points: bool,
        #[serde(default)]
        specializations: bool,
    },
}

impl Effect {
    pub fn skill_set(&self) -> Option<&SkillSet> {
        match self {
            Effect::Unaware(set)
            | Effect::ForbidSkills(set)
            | Effect::ForbidGroups(set)
            | Effect::Cost { skills: set, .. } => Some(set),
            _ => None,
        }
    }
}

/// The skills an effect covers.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkillSet {
    /// The members of a skill group: an id, or the pick's `group`.
    Group(SkillRef),
    /// The active skills of a category.
    Category(SkillCategory),
    /// Knowledge skills of these kinds.
    Knowledge(Vec<KnowledgeKind>),
    Skill(String),
}

/// A fixed amount, one value per quality rating, one per option of a karma part, or
/// one per adept power level.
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
    /// The value at the pick's rating and karma part options; a granted quality has
    /// neither and takes the first rating's value.
    pub fn at(&self, rating: Option<u8>, parts: &BTreeMap<String, String>) -> i32 {
        match self {
            Amount::Flat(by) => *by,
            Amount::PerLevel { per_level } => *per_level,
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

    /// The value at an adept power's level; a power without levels counts as level 1.
    pub fn at_level(&self, level: Option<u8>) -> i32 {
        match self {
            Amount::PerLevel { per_level } => per_level * i32::from(level.unwrap_or(1)),
            _ => self.at(None, &BTreeMap::new()),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PoolTarget {
    Skill(SkillRef),
    /// Every pool that uses the attribute.
    Attribute(Attribute),
    /// Every pool that uses an attribute of the kind.
    Attributes(AttributeKind),
    /// Every pool of a skill in the category.
    Category(SkillCategory),
    Test(Test),
    MatrixAction(SkillRef),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AttributeKind {
    /// Core p.51-52, GRW p.53.
    Physical,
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
    /// Agility + Body (4) after a stressful encounter, for Unsteady Hands
    /// (Core p.87, GRW p.91).
    UnsteadyHands,
}

impl Test {
    /// The formula's attributes; `Character::test_pool` adds armor and gear.
    pub fn attributes(self) -> &'static [Attribute] {
        match self {
            Test::Composure => &[Attribute::Charisma, Attribute::Willpower],
            Test::JudgeIntentions => &[Attribute::Charisma, Attribute::Intuition],
            Test::Memory => &[Attribute::Logic, Attribute::Willpower],
            Test::DamageResistance => &[Attribute::Body],
            Test::ToxinResistance => &[Attribute::Body, Attribute::Willpower],
            Test::Surprise | Test::Defense => &[Attribute::Reaction, Attribute::Intuition],
            Test::UnsteadyHands => &[Attribute::Agility, Attribute::Body],
        }
    }
}

/// A situation a conditional dice bonus applies in; its wording is in the texts.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub id: String,
}

/// Core p.237, GRW p.234.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixAction {
    pub id: String,
    /// Absent for actions without a test.
    pub test: Option<MatrixTest>,
}

/// Core p.283, GRW p.281.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spell {
    pub id: String,
    pub category: SpellCategory,
    /// Set when each version is learned as its own spell.
    pub version: Option<SpellVersion>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpellCategory {
    Combat,
    Detection,
    Health,
    Illusion,
    Manipulation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpellVersion {
    /// One per Physical or Mental attribute.
    Attribute,
    /// One per named target, e.g. a life form.
    Detail,
}

/// Core p.297, GRW p.296.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ritual {
    pub id: String,
}

/// Core p.308, GRW p.308. Costs are in Power Points; exactly one is set.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct AdeptPower {
    pub id: String,
    /// Bought once.
    pub cost: Option<f64>,
    /// For each level, up to Magic.
    pub per_level: Option<f64>,
    /// Total cost of each level.
    #[serde(default)]
    pub levels: Vec<f64>,
    pub choice: Option<PowerChoice>,
    /// For a `skill` choice: the skills it may name, minus `except`.
    #[serde(default)]
    pub skills: Vec<SkillSet>,
    #[serde(default)]
    pub except: Vec<String>,
    /// `chosen` refers to the pick's `skill` or `limit`.
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// Has rules effects the data does not express yet.
    #[serde(default)]
    pub unmodelled: bool,
}

/// What an adept power is bought for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PowerChoice {
    /// A Physical attribute.
    Attribute,
    Skill,
    Limit,
    /// Free text, e.g. a sense.
    Detail,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixTest {
    pub skill: String,
    pub attribute: Attribute,
    pub limit: MatrixAttribute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MatrixAttribute {
    Attack,
    Sleaze,
    DataProcessing,
    Firewall,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stat {
    AttributeMax(AttributeRef),
    /// Free native languages at creation.
    NativeLanguages,
    /// Damage Overflow boxes (Core p.101).
    Overflow,
    BiofeedbackFiltering,
    Reach,
    Armor,
    /// Boxes of damage per -1 wound modifier (Core p.169).
    WoundInterval,
    /// Damage boxes not counted for wound modifiers.
    WoundBoxesIgnored,
    /// Core p.368, GRW p.371; never below 0.
    Notoriety,
    Limit(LimitRef),
    /// The highest rating at creation.
    SkillMax(SkillRef),
}

/// A skill id, or the one the pick names in `skill` or `knowledge`; in a
/// `SkillSet`, a skill group id or the pick's `group`; as a Matrix action target, an
/// action id or the pick's `matrix-action`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkillRef {
    Chosen,
    #[serde(untagged)]
    Id(String),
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

/// Whether a pick has to name a skill.
pub fn chooses_skill(effects: &[Effect]) -> bool {
    effects.iter().any(|e| match e {
        Effect::Modify {
            stat: Stat::SkillMax(SkillRef::Chosen),
            ..
        }
        | Effect::Dice {
            pool: Some(PoolTarget::Skill(SkillRef::Chosen)),
            ..
        } => true,
        Effect::Threshold { pool, .. } | Effect::Glitch { pool, .. } => {
            matches!(pool, PoolTarget::Skill(SkillRef::Chosen))
        }
        Effect::Choose { then, .. } => chooses_skill(then),
        _ => false,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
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
#[serde(rename_all = "kebab-case")]
pub enum Requirement {
    All(Vec<Requirement>),
    Any(Vec<Requirement>),
    Not(Box<Requirement>),
    Quality(String),
    Metatype(String),
    /// A magic user, written `"magic"`: a magic type with the Magic attribute,
    /// whatever the current rating. Technomancers have a magic type but only
    /// Resonance.
    Magic,
    MagicType(String),
    /// The aspected magician's skill group.
    Aspect(String),
    AdeptPower(String),
}

/// Karma point-buy rates; raising a rating costs new rating x its multiplier.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct PointBuy {
    pub starting_karma: u16,
    pub nuyen_per_karma: u32,
    pub gear_karma_max: u16,
    pub attribute: u16,
    pub active_skill: u16,
    pub skill_group: u16,
    /// Also language skills.
    pub knowledge_skill: u16,
    pub specialization: u16,
    /// Per spell, preparation or ritual.
    pub spell: u16,
    /// Per Power Point a mystic adept buys.
    pub power_point: u16,
    pub contact_karma_per_charisma: u16,
    /// Magic or Resonance a magic type starts with.
    pub magic_type_rating: u8,
    /// Metatype id -> Karma.
    pub metatype_karma: BTreeMap<String, u16>,
    /// Magic type id -> Karma.
    pub magic_type_karma: BTreeMap<String, u16>,
}

/// Limits that hold for every creation method.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct CreationRules {
    pub positive_quality_karma_max: u16,
    pub negative_quality_karma_max: u16,
    pub active_skill_max: u8,
    pub knowledge_skill_max: u8,
    /// Connection + Loyalty.
    pub contact_karma_max: u16,
    pub karma_carry_over_max: u16,
    /// Free knowledge points per point of Intuition + Logic.
    pub knowledge_points_per_attribute: u16,
    pub native_languages: u8,
    /// Magic and Resonance at creation, before effects.
    pub magic_max: u8,
    /// Spells, preparations and rituals per point of Magic.
    pub spells_per_magic: u8,
    pub sum_to_ten_total: u8,
    /// Priority and Sum to Ten only.
    pub level: BTreeMap<Level, LevelRules>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct LevelRules {
    pub starting_karma: u16,
    /// Starting Karma + negative - positive quality Karma.
    pub karma_pool_max: u16,
    pub contact_karma_per_charisma: u16,
}

/// One row of the Priority Table.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct PriorityRow {
    pub sum_to_ten_cost: u8,
    pub attribute_points: u16,
    pub skill_points: u16,
    pub skill_group_points: u16,
    /// Metatype id -> special attribute points; a metatype not listed is not
    /// available at this priority.
    pub special_attribute_points: BTreeMap<String, u16>,
    /// Magic type id -> what it starts with; a type not listed is not
    /// available at this priority.
    #[serde(default)]
    pub magic: BTreeMap<String, MagicOption>,
}

/// One entry of the Priority Table's Magic or Resonance column.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct MagicOption {
    /// Magic or Resonance, as given by the magic type's attribute.
    pub rating: u8,
    pub free_skills: Option<FreeChoice>,
    pub free_skill_groups: Option<FreeChoice>,
    /// Spells, rituals and alchemical preparations combined.
    #[serde(default)]
    pub spells: u16,
    #[serde(default)]
    pub complex_forms: u16,
}

/// `count` distinct skills (or groups) at `rating`, free of points and Karma.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeChoice {
    pub count: u8,
    pub rating: u8,
    /// Only skills of this category.
    pub category: Option<SkillCategory>,
    /// Only members of these groups; for group choices, these groups. Empty = any.
    #[serde(default)]
    pub groups: Vec<String>,
}

impl FreeChoice {
    /// Whether `skill` passes the category and group filter of a skill choice.
    pub fn allows(&self, skill: &Skill) -> bool {
        self.category.is_none_or(|k| k == skill.category)
            && (self.groups.is_empty()
                || skill
                    .group
                    .as_ref()
                    .is_some_and(|g| self.groups.contains(g)))
    }
}

/// Language-specific text for one entry.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub name: String,
    pub source: Source,
    /// Specialization id to display name; skills only.
    #[serde(default)]
    pub specializations: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub book: String,
    pub page: Option<u16>,
}

/// All rules data from one data directory, checked for consistency.
#[derive(Debug)]
pub struct Rules {
    pub books: Vec<Book>,
    pub metatypes: Vec<Metatype>,
    pub magic_types: Vec<MagicType>,
    pub skill_groups: Vec<SkillGroup>,
    pub skills: Vec<Skill>,
    pub qualities: Vec<Quality>,
    pub conditions: Vec<Condition>,
    pub matrix_actions: Vec<MatrixAction>,
    pub spells: Vec<Spell>,
    pub rituals: Vec<Ritual>,
    pub adept_powers: Vec<AdeptPower>,
    pub point_buy: PointBuy,
    pub creation: CreationRules,
    pub priority: BTreeMap<Priority, PriorityRow>,
    /// Language -> category (file stem) -> entry id -> text.
    pub texts: BTreeMap<String, BTreeMap<String, BTreeMap<String, Text>>>,
}

/// A defect in the data; `file` is relative to the data directory.
#[derive(Debug)]
pub struct LoadError {
    pub file: String,
    pub id: Option<String>,
    pub message: String,
}

impl LoadError {
    fn new(file: &str, id: Option<&str>, message: impl Into<String>) -> Self {
        Self {
            file: file.to_owned(),
            id: id.map(str::to_owned),
            message: message.into(),
        }
    }
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.id {
            Some(id) => write!(f, "{}: {id}: {}", self.file, self.message),
            None => write!(f, "{}: {}", self.file, self.message),
        }
    }
}

const POINT_BUY: &str = "build/point-buy.toml";
const CREATION: &str = "build/creation.toml";
const PRIORITY: &str = "build/priority.toml";

const CATEGORIES: [&str; 10] = [
    "metatypes",
    "magic-types",
    "skill-groups",
    "skills",
    "qualities",
    "conditions",
    "matrix-actions",
    "spells",
    "rituals",
    "adept-powers",
];

/// (category, id) -> specialization ids.
type Index<'a> = BTreeMap<(&'a str, &'a str), &'a [String]>;

impl Rules {
    pub fn members<'a>(&'a self, group: &'a str) -> impl Iterator<Item = &'a Skill> {
        self.skills
            .iter()
            .filter(move |s| s.group.as_deref() == Some(group))
    }

    pub fn load(dir: &Path) -> Result<Rules, Vec<LoadError>> {
        let mut files = BTreeMap::new();
        read_tree(dir, "", &mut files).map_err(|e| {
            vec![LoadError::new(
                &dir.display().to_string(),
                None,
                e.to_string(),
            )]
        })?;
        Self::from_files(files)
    }

    /// `files` maps paths relative to the data directory, `/`-separated, to contents.
    fn from_files(mut files: BTreeMap<String, String>) -> Result<Rules, Vec<LoadError>> {
        let mut errors = Vec::new();
        let mut rules = Rules {
            books: list(&mut files, "books.toml", "book", &mut errors),
            metatypes: list(&mut files, "metatypes.toml", "metatype", &mut errors),
            magic_types: list(&mut files, "magic-types.toml", "magic-type", &mut errors),
            skill_groups: list(&mut files, "skill-groups.toml", "skill-group", &mut errors),
            skills: list(&mut files, "skills.toml", "skill", &mut errors),
            qualities: list(&mut files, "qualities.toml", "quality", &mut errors),
            conditions: list(&mut files, "conditions.toml", "condition", &mut errors),
            matrix_actions: list(
                &mut files,
                "matrix-actions.toml",
                "matrix-action",
                &mut errors,
            ),
            spells: list(&mut files, "spells.toml", "spell", &mut errors),
            rituals: list(&mut files, "rituals.toml", "ritual", &mut errors),
            adept_powers: list(&mut files, "adept-powers.toml", "adept-power", &mut errors),
            point_buy: table(&mut files, POINT_BUY, &mut errors),
            creation: table(&mut files, CREATION, &mut errors),
            priority: table(&mut files, PRIORITY, &mut errors),
            texts: BTreeMap::new(),
        };
        for (file, content) in &files {
            let text_file = match file.split('/').collect::<Vec<_>>()[..] {
                ["lang", lang, name] => name
                    .strip_suffix(".toml")
                    .filter(|c| CATEGORIES.contains(c))
                    .map(|c| (lang, c)),
                _ => None,
            };
            let Some((lang, category)) = text_file else {
                errors.push(LoadError::new(file, None, "unknown file"));
                continue;
            };
            let categories = rules.texts.entry(lang.to_owned()).or_default();
            match toml::from_str(content) {
                Ok(entries) => {
                    categories.insert(category.to_owned(), entries);
                }
                Err(e) => errors.push(LoadError::new(file, None, e.to_string())),
            }
        }
        rules.check(&mut errors);
        if errors.is_empty() {
            Ok(rules)
        } else {
            Err(errors)
        }
    }

    /// Entries and specializations without text in `lang`; English must have none.
    pub fn missing_text(&self, lang: &str) -> Vec<LoadError> {
        let texts = self.texts.get(lang);
        let mut missing = Vec::new();
        for ((category, id), specializations) in self.index() {
            let file = format!("lang/{lang}/{category}.toml");
            match texts.and_then(|t| t.get(category)).and_then(|t| t.get(id)) {
                None => missing.push(LoadError::new(&file, Some(id), "missing text")),
                Some(text) => {
                    for s in specializations {
                        if !text.specializations.contains_key(s) {
                            let message = format!("missing specialization `{s}`");
                            missing.push(LoadError::new(&file, Some(id), message));
                        }
                    }
                }
            }
        }
        missing
    }

    /// Text for an entry in `lang`, else in English.
    pub fn text(&self, lang: &str, category: &str, id: &str) -> Option<&Text> {
        [lang, "en"]
            .into_iter()
            .find_map(|lang| self.texts.get(lang)?.get(category)?.get(id))
    }

    fn index(&self) -> Index<'_> {
        let none: &[String] = &[];
        let metatypes = self.metatypes.iter().map(|m| (("metatypes", &*m.id), none));
        let magic_types = self
            .magic_types
            .iter()
            .map(|m| (("magic-types", &*m.id), none));
        let groups = self
            .skill_groups
            .iter()
            .map(|g| (("skill-groups", &*g.id), none));
        let skills = self
            .skills
            .iter()
            .map(|s| (("skills", &*s.id), &*s.specializations));
        let qualities = self.qualities.iter().map(|q| (("qualities", &*q.id), none));
        let conditions = self
            .conditions
            .iter()
            .map(|c| (("conditions", &*c.id), none));
        let matrix_actions = self
            .matrix_actions
            .iter()
            .map(|a| (("matrix-actions", &*a.id), none));
        let spells = self.spells.iter().map(|s| (("spells", &*s.id), none));
        let rituals = self.rituals.iter().map(|r| (("rituals", &*r.id), none));
        let adept_powers = self
            .adept_powers
            .iter()
            .map(|p| (("adept-powers", &*p.id), none));
        metatypes
            .chain(magic_types)
            .chain(groups)
            .chain(skills)
            .chain(qualities)
            .chain(conditions)
            .chain(matrix_actions)
            .chain(spells)
            .chain(rituals)
            .chain(adept_powers)
            .collect()
    }

    fn check(&self, errors: &mut Vec<LoadError>) {
        for book in &self.books {
            if !self.texts.contains_key(&book.language) {
                let message = format!("language `{0}` has no lang/{0} directory", book.language);
                errors.push(LoadError::new("books.toml", Some(&book.id), message));
            }
        }
        if self.texts.contains_key("en") {
            errors.extend(self.missing_text("en"));
        } else {
            errors.push(LoadError::new(
                "lang/en",
                None,
                "English texts are required",
            ));
        }

        let index = self.index();
        for skill in &self.skills {
            let mut problems = Vec::new();
            if let Some(group) = &skill.group {
                require(&index, "skill-groups", group, &mut problems);
            }
            if let Some(requires) = &skill.requires {
                requirement_problems(requires, &index, &mut problems);
            }
            report(errors, "skills.toml", &skill.id, problems);
        }
        for action in &self.matrix_actions {
            let mut problems = Vec::new();
            if let Some(test) = &action.test {
                require(&index, "skills", &test.skill, &mut problems);
            }
            report(errors, "matrix-actions.toml", &action.id, problems);
        }
        for power in &self.adept_powers {
            let costs = [
                power.cost.is_some(),
                power.per_level.is_some(),
                !power.levels.is_empty(),
            ];
            let mut problems = Vec::new();
            if costs.iter().filter(|&&set| set).count() != 1 {
                problems.push("needs exactly one of `cost`, `per-level`, `levels`".to_owned());
            }
            // ponytail: quarters add up exactly in f64; a cost in thirds would need an exact type.
            let costs = power
                .cost
                .iter()
                .chain(&power.per_level)
                .chain(&power.levels);
            if costs
                .into_iter()
                .any(|&c| c <= 0.0 || (c * 4.0).fract() != 0.0)
            {
                problems.push("costs are positive multiples of 0.25 Power Points".to_owned());
            }
            if (power.choice == Some(PowerChoice::Skill)) == power.skills.is_empty() {
                problems.push("`skills` goes with a `skill` choice, and only there".to_owned());
            }
            for set in &power.skills {
                if matches!(set, SkillSet::Group(SkillRef::Chosen)) {
                    problems.push("a power cannot use the `chosen` group".to_owned());
                }
                skill_set_problems(Some(set), &index, &mut problems);
            }
            for id in &power.except {
                require(&index, "skills", id, &mut problems);
            }
            effect_problems(&power.effects, false, 0, None, true, &index, &mut problems);
            let choice = power.choice;
            if chooses_skill(&power.effects) && choice != Some(PowerChoice::Skill) {
                problems.push("the `chosen` skill needs a `skill` choice".to_owned());
            }
            if chooses_limit(&power.effects) && choice != Some(PowerChoice::Limit) {
                problems.push("the `chosen` limit needs a `limit` choice".to_owned());
            }
            if chooses_group(&power.effects) || chooses_matrix_action(&power.effects) {
                problems.push("a power cannot use the `chosen` group or Matrix action".to_owned());
            }
            report(errors, "adept-powers.toml", &power.id, problems);
        }
        let metatypes = self
            .metatypes
            .iter()
            .map(|m| ("metatypes.toml", &m.id, &m.effects, None, 0, None));
        let qualities = self.qualities.iter().map(|q| {
            let requires = q.requires.as_ref();
            (
                "qualities.toml",
                &q.id,
                &q.effects,
                requires,
                q.ratings.len(),
                Some(&q.karma_parts),
            )
        });
        for (file, id, effects, requires, ratings, parts) in metatypes.chain(qualities) {
            let mut problems = Vec::new();
            effect_problems(effects, false, ratings, parts, false, &index, &mut problems);
            // Only a quality pick can name the skill.
            if parts.is_none() && chooses_skill(effects) {
                problems.push("a metatype cannot use the `chosen` skill".to_owned());
            }
            if parts.is_none() && chooses_group(effects) {
                problems.push("a metatype cannot use the `chosen` group".to_owned());
            }
            if parts.is_none() && chooses_matrix_action(effects) {
                problems.push("a metatype cannot use the `chosen` Matrix action".to_owned());
            }
            if let Some(requires) = requires {
                requirement_problems(requires, &index, &mut problems);
            }
            report(errors, file, id, problems);
        }
        for q in &self.qualities {
            let mut problems = Vec::new();
            let costs = [
                q.karma.is_some(),
                !q.ratings.is_empty(),
                !q.karma_parts.is_empty(),
            ];
            if costs.iter().filter(|&&set| set).count() > 1 {
                problems.push("sets more than one of `karma`, `ratings`, `karma-parts`".to_owned());
            }
            for (part, options) in &q.karma_parts {
                if options.is_empty() {
                    problems.push(format!("karma part `{part}` has no options"));
                }
                let mut seen = BTreeSet::new();
                for option in options.iter().filter(|o| !seen.insert(&o.id)) {
                    problems.push(format!("karma part `{part}` lists `{}` twice", option.id));
                }
            }
            report(errors, "qualities.toml", &q.id, problems);
        }
        for id in self.point_buy.metatype_karma.keys() {
            let mut problems = Vec::new();
            require(&index, "metatypes", id, &mut problems);
            report(errors, POINT_BUY, id, problems);
        }
        for m in &self.metatypes {
            if !self.point_buy.metatype_karma.contains_key(&m.id) {
                errors.push(LoadError::new(
                    POINT_BUY,
                    Some(&m.id),
                    "no `metatype-karma`",
                ));
            }
            if !self
                .priority
                .values()
                .any(|row| row.special_attribute_points.contains_key(&m.id))
            {
                errors.push(LoadError::new(PRIORITY, Some(&m.id), "at no priority"));
            }
        }
        for id in self.point_buy.magic_type_karma.keys() {
            let mut problems = Vec::new();
            require(&index, "magic-types", id, &mut problems);
            report(errors, POINT_BUY, id, problems);
        }
        for m in &self.magic_types {
            if !self.point_buy.magic_type_karma.contains_key(&m.id) {
                errors.push(LoadError::new(
                    POINT_BUY,
                    Some(&m.id),
                    "no `magic-type-karma`",
                ));
            }
            if !matches!(m.attribute, Attribute::Magic | Attribute::Resonance) {
                errors.push(LoadError::new(
                    "magic-types.toml",
                    Some(&m.id),
                    "`attribute` is not magic or resonance",
                ));
            }
            let mut problems = Vec::new();
            for group in &m.aspects {
                require(&index, "skill-groups", group, &mut problems);
            }
            report(errors, "magic-types.toml", &m.id, problems);
            if !self
                .priority
                .values()
                .any(|row| row.magic.contains_key(&m.id))
            {
                errors.push(LoadError::new(PRIORITY, Some(&m.id), "at no priority"));
            }
        }
        for letter in [
            Priority::A,
            Priority::B,
            Priority::C,
            Priority::D,
            Priority::E,
        ] {
            match self.priority.get(&letter) {
                None => errors.push(LoadError::new(PRIORITY, None, format!("no `{letter:?}`"))),
                Some(row) => {
                    for id in row.special_attribute_points.keys() {
                        let mut problems = Vec::new();
                        require(&index, "metatypes", id, &mut problems);
                        report(errors, PRIORITY, id, problems);
                    }
                    for (id, option) in &row.magic {
                        let mut problems = Vec::new();
                        require(&index, "magic-types", id, &mut problems);
                        let choices = [&option.free_skills, &option.free_skill_groups];
                        for choice in choices.into_iter().flatten() {
                            for group in &choice.groups {
                                require(&index, "skill-groups", group, &mut problems);
                            }
                            if choice.category.is_some() && !choice.groups.is_empty() {
                                problems.push("sets both `category` and `groups`".to_owned());
                            }
                        }
                        report(errors, PRIORITY, id, problems);
                    }
                }
            }
        }
        for level in [Level::Street, Level::Standard, Level::Prime] {
            if !self.creation.level.contains_key(&level) {
                let message = format!("no `level.{}`", format!("{level:?}").to_lowercase());
                errors.push(LoadError::new(CREATION, None, message));
            }
        }

        for (lang, categories) in &self.texts {
            for (category, entries) in categories {
                let file = format!("lang/{lang}/{category}.toml");
                for (id, text) in entries {
                    let mut problems = Vec::new();
                    match index.get(&(category.as_str(), id.as_str())) {
                        None => problems.push(format!("`{id}` not found in {category}")),
                        Some(specializations) => {
                            for s in text.specializations.keys() {
                                if !specializations.contains(s) {
                                    problems.push(format!("unknown specialization `{s}`"));
                                }
                            }
                        }
                    }
                    let book = &text.source.book;
                    match self.books.iter().find(|b| b.id == *book) {
                        None => problems.push(format!("unknown book `{book}`")),
                        Some(b) if b.language != *lang => {
                            problems.push(format!("book `{book}` is in `{}`", b.language));
                        }
                        Some(_) => {}
                    }
                    report(errors, &file, id, problems);
                }
            }
        }
    }
}

fn report(errors: &mut Vec<LoadError>, file: &str, id: &str, problems: Vec<String>) {
    errors.extend(
        problems
            .into_iter()
            .map(|p| LoadError::new(file, Some(id), p)),
    );
}

fn require(index: &Index, category: &str, id: &str, problems: &mut Vec<String>) {
    if !index.contains_key(&(category, id)) {
        problems.push(format!("`{id}` not found in {category}"));
    }
}

/// `ratings` is the entry's rating count, 0 when it has none.
fn effect_problems(
    effects: &[Effect],
    in_choose: bool,
    ratings: usize,
    parts: Option<&BTreeMap<String, Vec<PartOption>>>,
    power: bool,
    index: &Index,
    problems: &mut Vec<String>,
) {
    for effect in effects {
        let (by, pool, when) = match effect {
            Effect::Modify { by, .. } => (Some(by), None, None),
            Effect::Dice { pool, by, when } => (Some(by), pool.as_ref(), when.as_ref()),
            Effect::Threshold { pool, by, when } | Effect::Glitch { pool, by, when } => {
                (Some(by), Some(pool), when.as_ref())
            }
            Effect::Grant { .. }
            | Effect::Choose { .. }
            | Effect::Unaware(_)
            | Effect::ForbidSkills(_)
            | Effect::ForbidGroups(_)
            | Effect::Cost { .. } => (None, None, None),
        };
        match by {
            Some(Amount::PerRating(by)) if by.len() != ratings => problems.push(match ratings {
                0 => "a value per rating needs `ratings`".to_owned(),
                n => format!("{} values for {n} ratings", by.len()),
            }),
            Some(Amount::PerPart(by)) => amount_part_problems(by, parts, problems),
            Some(Amount::PerLevel { .. }) if !power => {
                problems.push("a value per level is for adept powers".to_owned())
            }
            _ => {}
        }
        match pool {
            Some(PoolTarget::Skill(SkillRef::Id(id))) => require(index, "skills", id, problems),
            Some(PoolTarget::MatrixAction(SkillRef::Id(id))) => {
                require(index, "matrix-actions", id, problems)
            }
            _ => {}
        }
        if let Some(id) = when {
            require(index, "conditions", id, problems);
        }
        match effect {
            Effect::Grant { .. } | Effect::Choose { .. } if power => {
                problems.push("a power cannot `grant` or `choose`".to_owned())
            }
            Effect::Grant { quality } => require(index, "qualities", quality, problems),
            Effect::Modify {
                stat: Stat::SkillMax(SkillRef::Id(id)),
                ..
            } => require(index, "skills", id, problems),
            Effect::Modify {
                stat: Stat::AttributeMax(AttributeRef::Chosen),
                ..
            } if !in_choose => problems.push("`chosen` outside `choose`".to_owned()),
            Effect::Choose { attribute, then } => {
                if attribute.is_empty() {
                    problems.push("`choose` lists no attributes".to_owned());
                }
                effect_problems(then, true, ratings, parts, power, index, problems);
            }
            Effect::Dice {
                pool: None,
                when: None,
                ..
            } => problems.push("`dice` needs a `pool` or a `when`".to_owned()),
            Effect::Modify { .. }
            | Effect::Dice { .. }
            | Effect::Threshold { .. }
            | Effect::Glitch { .. }
            | Effect::Unaware(_)
            | Effect::ForbidSkills(_)
            | Effect::ForbidGroups(_)
            | Effect::Cost { .. } => {}
        }
        skill_set_problems(effect.skill_set(), index, problems);
    }
}

fn skill_set_problems(set: Option<&SkillSet>, index: &Index, problems: &mut Vec<String>) {
    match set {
        Some(SkillSet::Group(SkillRef::Id(id))) => require(index, "skill-groups", id, problems),
        Some(SkillSet::Skill(id)) => require(index, "skills", id, problems),
        _ => {}
    }
}

fn amount_part_problems(
    by: &BTreeMap<String, BTreeMap<String, i32>>,
    parts: Option<&BTreeMap<String, Vec<PartOption>>>,
    problems: &mut Vec<String>,
) {
    if by.len() != 1 {
        problems.push("a value per option names exactly one karma part".to_owned());
    }
    for (part, values) in by {
        let Some(options) = parts.and_then(|parts| parts.get(part)) else {
            problems.push(format!("`{part}` is not a karma part"));
            continue;
        };
        for option in values.keys() {
            if !options.iter().any(|o| o.id == *option) {
                problems.push(format!("karma part `{part}` has no option `{option}`"));
            }
        }
    }
}

fn requirement_problems(requirement: &Requirement, index: &Index, problems: &mut Vec<String>) {
    match requirement {
        Requirement::All(all) | Requirement::Any(all) => {
            for r in all {
                requirement_problems(r, index, problems);
            }
        }
        Requirement::Not(r) => requirement_problems(r, index, problems),
        Requirement::Quality(id) => require(index, "qualities", id, problems),
        Requirement::Metatype(id) => require(index, "metatypes", id, problems),
        Requirement::MagicType(id) => require(index, "magic-types", id, problems),
        Requirement::Aspect(id) => require(index, "skill-groups", id, problems),
        Requirement::AdeptPower(id) => require(index, "adept-powers", id, problems),
        Requirement::Magic => {}
    }
}

trait HasId {
    fn id(&self) -> &str;
}

macro_rules! has_id {
    ($($t:ty),*) => {
        $(impl HasId for $t {
            fn id(&self) -> &str {
                &self.id
            }
        })*
    };
}

has_id!(
    Book,
    Metatype,
    MagicType,
    SkillGroup,
    Skill,
    Quality,
    Condition,
    MatrixAction,
    Spell,
    Ritual,
    AdeptPower
);

/// Parses `file`, which must hold only `[[key]]` tables with unique ids.
fn list<T: DeserializeOwned + HasId>(
    files: &mut BTreeMap<String, String>,
    file: &str,
    key: &str,
    errors: &mut Vec<LoadError>,
) -> Vec<T> {
    let Some(content) = files.remove(file) else {
        errors.push(LoadError::new(file, None, "missing file"));
        return Vec::new();
    };
    let mut tables: BTreeMap<String, Vec<T>> = match toml::from_str(&content) {
        Ok(tables) => tables,
        Err(e) => {
            errors.push(LoadError::new(file, None, e.to_string()));
            return Vec::new();
        }
    };
    let entries = tables.remove(key).unwrap_or_default();
    for other in tables.keys() {
        let message = format!("unexpected `[[{other}]]`, expected `[[{key}]]`");
        errors.push(LoadError::new(file, None, message));
    }
    let mut seen = BTreeSet::new();
    for entry in &entries {
        if !seen.insert(entry.id()) {
            errors.push(LoadError::new(file, Some(entry.id()), "duplicate id"));
        }
    }
    entries
}

/// Parses `file`, which holds a single table.
fn table<T: DeserializeOwned + Default>(
    files: &mut BTreeMap<String, String>,
    file: &str,
    errors: &mut Vec<LoadError>,
) -> T {
    let Some(content) = files.remove(file) else {
        errors.push(LoadError::new(file, None, "missing file"));
        return T::default();
    };
    toml::from_str(&content).unwrap_or_else(|e| {
        errors.push(LoadError::new(file, None, e.to_string()));
        T::default()
    })
}

fn read_tree(dir: &Path, prefix: &str, files: &mut BTreeMap<String, String>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            read_tree(&entry.path(), &format!("{name}/"), files)?;
        } else {
            files.insert(name, fs::read_to_string(entry.path())?);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");

    fn data() -> BTreeMap<String, String> {
        let mut files = BTreeMap::new();
        read_tree(Path::new(DATA), "", &mut files).unwrap();
        files
    }

    fn append(files: &mut BTreeMap<String, String>, file: &str, text: &str) {
        files.get_mut(file).unwrap().push_str(text);
    }

    /// Loads `files` and asserts it fails with an error at `file`/`id` containing `message`.
    #[track_caller]
    fn assert_error(files: BTreeMap<String, String>, file: &str, id: Option<&str>, message: &str) {
        let errors = Rules::from_files(files).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| e.file == file && e.id.as_deref() == id && e.message.contains(message)),
            "no `{message}` at {file} {id:?} in {errors:#?}"
        );
    }

    #[track_caller]
    fn find<'a, T: HasId>(entries: &'a [T], id: &str) -> &'a T {
        entries
            .iter()
            .find(|e| e.id() == id)
            .unwrap_or_else(|| panic!("no `{id}`"))
    }

    #[test]
    fn data_loads() {
        let rules = Rules::load(Path::new(DATA)).unwrap_or_else(|e| panic!("{e:#?}"));
        assert!(rules.missing_text("de").is_empty());

        let elf = find(&rules.metatypes, "elf");
        assert_eq!(
            (elf.attributes.charisma.min, elf.attributes.charisma.max),
            (3, 8)
        );
        assert!(
            matches!(&elf.effects[0], Effect::Grant { quality } if quality == "low-light-vision")
        );
        assert!(!elf.unmodelled);
        let troll = find(&rules.metatypes, "troll");
        assert_eq!(
            (troll.attributes.body.min, troll.attributes.body.max),
            (5, 10)
        );
        assert!(troll.unmodelled);
        assert!(find(&rules.qualities, "weak-immune-system").unmodelled);

        let skill = find(&rules.skills, "aeronautics-mechanic");
        assert_eq!(skill.attribute, Attribute::Logic);
        assert_eq!(skill.group.as_deref(), Some("engineering"));

        let exceptional = find(&rules.qualities, "exceptional-attribute");
        let Effect::Choose { attribute, then } = &exceptional.effects[0] else {
            panic!("expected choose");
        };
        assert!(!attribute.contains(&Attribute::Edge));
        assert!(matches!(
            then[0],
            Effect::Modify {
                stat: Stat::AttributeMax(AttributeRef::Chosen),
                by: Amount::Flat(1)
            }
        ));
        let lucky = find(&rules.qualities, "lucky");
        assert!(matches!(
            lucky.effects[0],
            Effect::Modify {
                stat: Stat::AttributeMax(AttributeRef::Fixed(Attribute::Edge)),
                by: Amount::Flat(1)
            }
        ));
        assert!(matches!(&lucky.requires, Some(Requirement::Not(_))));

        let aero = &rules.texts["en"]["skills"]["aeronautics-mechanic"];
        assert_eq!(aero.specializations["lta"], "LTA (blimp)");

        let point_buy = &rules.point_buy;
        assert_eq!(point_buy.starting_karma, 800);
        assert_eq!(point_buy.gear_karma_max, 225);
        assert_eq!(
            ["human", "elf", "dwarf", "ork", "troll"].map(|id| point_buy.metatype_karma[id]),
            [0, 40, 50, 50, 90]
        );
        let technomancer = find(&rules.magic_types, "technomancer");
        assert_eq!(technomancer.attribute, Attribute::Resonance);
        assert_eq!(point_buy.magic_type_karma["mystic-adept"], 35);
        assert_eq!(point_buy.magic_type_rating, 1);
        let aspects = &find(&rules.magic_types, "aspected-magician").aspects;
        assert_eq!(aspects, &["sorcery", "conjuring", "enchanting"]);
        assert_eq!(rules.creation.magic_max, 6);
        let aspected = &rules.texts["de"]["magic-types"]["aspected-magician"];
        assert_eq!(aspected.name, "Aspektzauberer");
        assert_eq!(rules.creation.active_skill_max, 6);
        assert_eq!(
            rules.creation.level[&Level::Prime].contact_karma_per_charisma,
            6
        );
        let c = &rules.priority[&Priority::C];
        assert_eq!((c.sum_to_ten_cost, c.skill_points), (2, 28));
        assert_eq!(c.special_attribute_points["elf"], 3);
        assert!(!c.special_attribute_points.contains_key("troll"));
        let technomancer = |letter| {
            let t = &rules.priority[&letter].magic["technomancer"];
            let skills = t.free_skills.as_ref().unwrap();
            (t.rating, skills.count, skills.rating, t.complex_forms)
        };
        assert_eq!(technomancer(Priority::A), (6, 3, 5, 7));
        assert_eq!(technomancer(Priority::B), (4, 3, 4, 4));
        assert_eq!(technomancer(Priority::C), (3, 3, 2, 3));
        let adept = &rules.priority[&Priority::B].magic["adept"];
        let free = adept.free_skills.as_ref().unwrap();
        assert_eq!((adept.rating, free.count, free.rating), (6, 1, 4));
        assert!(free.category.is_none() && free.groups.is_empty());
        let d = &rules.priority[&Priority::D].magic;
        assert_eq!(d["adept"].rating, 2);
        assert!(d["adept"].free_skills.is_none());
        assert!(!d.contains_key("magician"));
        assert!(rules.priority[&Priority::E].magic.is_empty());
        assert_eq!(rules.creation.contact_karma_max, 7);

        let action = find(&rules.matrix_actions, "matrix-perception");
        let test = action.test.as_ref().unwrap();
        assert_eq!(
            (&*test.skill, test.attribute, test.limit),
            (
                "computer",
                Attribute::Intuition,
                MatrixAttribute::DataProcessing
            )
        );
        assert!(find(&rules.matrix_actions, "grid-hop").test.is_none());
        let de = &rules.texts["de"]["matrix-actions"]["control-device"];
        assert_eq!(de.name, "Gerät steuern");

        let increase = find(&rules.spells, "increase-attribute");
        assert_eq!(
            (increase.category, increase.version),
            (SpellCategory::Health, Some(SpellVersion::Attribute))
        );
        assert_eq!(find(&rules.spells, "fireball").version, None);
        assert_eq!(
            rules.texts["de"]["rituals"]["watcher"].source.page,
            Some(297)
        );

        let reflexes = find(&rules.adept_powers, "improved-reflexes");
        assert_eq!(reflexes.levels, [1.5, 2.5, 3.5]);
        let ability = find(&rules.adept_powers, "improved-ability");
        assert_eq!(
            (ability.per_level, ability.choice),
            (Some(0.5), Some(PowerChoice::Skill))
        );
        assert_eq!(
            find(&rules.adept_powers, "astral-perception").cost,
            Some(1.0)
        );
        let de = &rules.texts["de"]["adept-powers"]["improved-ability"];
        assert_eq!(de.source.page, Some(311));
    }

    #[test]
    fn adept_power_needs_one_cost() {
        for (cost, message) in [
            ("", "needs exactly one of `cost`, `per-level`, `levels`"),
            (
                "cost = 2\nper-level = 1\n",
                "needs exactly one of `cost`, `per-level`, `levels`",
            ),
            (
                "cost = 0.3\n",
                "costs are positive multiples of 0.25 Power Points",
            ),
            (
                "levels = [1, 0]\n",
                "costs are positive multiples of 0.25 Power Points",
            ),
        ] {
            let mut files = data();
            append(
                &mut files,
                "adept-powers.toml",
                &format!("[[adept-power]]\nid = \"nah\"\n{cost}"),
            );
            append(
                &mut files,
                "lang/en/adept-powers.toml",
                "[nah]\nname = \"Nah\"\nsource = { book = \"sr5\" }\n",
            );
            assert_error(files, "adept-powers.toml", Some("nah"), message);
        }
    }

    #[test]
    fn adept_power_skills() {
        let cases = [
            (
                "choice = \"skill\"",
                "`skills` goes with a `skill` choice, and only there",
            ),
            (
                "skills = [{ category = \"combat\" }]",
                "`skills` goes with a `skill` choice, and only there",
            ),
            (
                "choice = \"skill\"\nskills = [{ skill = \"no-skill\" }]",
                "`no-skill` not found in skills",
            ),
            (
                "choice = \"skill\"\nskills = [{ group = \"chosen\" }]",
                "a power cannot use the `chosen` group",
            ),
            (
                "choice = \"skill\"\nskills = [{ category = \"combat\" }]\nexcept = [\"no-skill\"]",
                "`no-skill` not found in skills",
            ),
        ];
        for (fields, message) in cases {
            let mut files = data();
            append(
                &mut files,
                "adept-powers.toml",
                &format!("[[adept-power]]\nid = \"nah\"\ncost = 1\n{fields}\n"),
            );
            append(
                &mut files,
                "lang/en/adept-powers.toml",
                "[nah]\nname = \"Nah\"\nsource = { book = \"sr5\" }\n",
            );
            assert_error(files, "adept-powers.toml", Some("nah"), message);
        }
    }

    #[test]
    fn adept_power_effects() {
        let skill = "{ dice = { pool = { skill = \"chosen\" }, by = 1 } }";
        let limit = "{ modify = { stat = { limit = \"chosen\" }, by = 1 } }";
        let cases = [
            (
                format!("choice = \"limit\"\neffects = [{skill}]"),
                "the `chosen` skill needs a `skill` choice",
            ),
            (
                format!("effects = [{limit}]"),
                "the `chosen` limit needs a `limit` choice",
            ),
            (
                "effects = [{ dice = { pool = { matrix-action = \"chosen\" }, by = 1 } }]".into(),
                "a power cannot use the `chosen` group or Matrix action",
            ),
            (
                "effects = [{ grant = { quality = \"ambidextrous\" } }]".into(),
                "a power cannot `grant` or `choose`",
            ),
            (
                "effects = [{ modify = { stat = \"armor\", by = [1, 2] } }]".into(),
                "a value per rating needs `ratings`",
            ),
        ];
        for (fields, message) in cases {
            let mut files = data();
            append(
                &mut files,
                "adept-powers.toml",
                &format!("[[adept-power]]\nid = \"nah\"\ncost = 1\n{fields}\n"),
            );
            append(
                &mut files,
                "lang/en/adept-powers.toml",
                "[nah]\nname = \"Nah\"\nsource = { book = \"sr5\" }\n",
            );
            assert_error(files, "adept-powers.toml", Some("nah"), message);
        }
    }

    #[test]
    fn per_level_only_on_powers() {
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(
            &mut files,
            "qualities.toml",
            "effects = [{ modify = { stat = \"armor\", by = { per-level = 1 } } }]\n",
        );
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "a value per level is for adept powers",
        );
    }

    #[test]
    fn matrix_action_with_unknown_skill() {
        let mut files = data();
        append(
            &mut files,
            "matrix-actions.toml",
            "[[matrix-action]]\nid = \"nah\"\n\
             test = { skill = \"nope\", attribute = \"logic\", limit = \"attack\" }\n",
        );
        append(
            &mut files,
            "lang/en/matrix-actions.toml",
            "[nah]\nname = \"Nah\"\nsource = { book = \"sr5\" }\n",
        );
        assert_error(
            files,
            "matrix-actions.toml",
            Some("nah"),
            "`nope` not found in skills",
        );
    }

    #[test]
    fn missing_text_reports_partial_language() {
        let mut files = data();
        files.remove("lang/de/qualities.toml");
        let rules = Rules::from_files(files).unwrap();
        let missing = rules.missing_text("de");
        assert_eq!(missing.len(), rules.qualities.len());
        assert!(missing.iter().all(|e| e.file == "lang/de/qualities.toml"));
    }

    #[test]
    fn text_falls_back_to_english() {
        let mut files = data();
        files.remove("lang/de/qualities.toml");
        let rules = Rules::from_files(files).unwrap();
        let name = |category, id| rules.text("de", category, id).map(|t| t.name.as_str());
        assert_eq!(name("metatypes", "dwarf"), Some("Zwerg"));
        assert_eq!(name("qualities", "ambidextrous"), Some("Ambidextrous"));
        assert_eq!(name("qualities", "no-such-quality"), None);
    }

    #[test]
    fn invalid_toml() {
        let mut files = data();
        append(&mut files, "skills.toml", "garbage\n");
        assert_error(files, "skills.toml", None, "expected");
    }

    #[test]
    fn unknown_field() {
        let mut files = data();
        append(&mut files, "skill-groups.toml", "name = \"X\"\n");
        assert_error(files, "skill-groups.toml", None, "unknown field");
    }

    #[test]
    fn wrong_top_level_key() {
        let mut files = data();
        files.insert(
            "skill-groups.toml".into(),
            "[[skill-groups]]\nid = \"engineering\"\n".into(),
        );
        assert_error(
            files,
            "skill-groups.toml",
            None,
            "unexpected `[[skill-groups]]`",
        );
    }

    #[test]
    fn missing_file() {
        let mut files = data();
        files.remove("books.toml");
        assert_error(files, "books.toml", None, "missing file");
    }

    #[test]
    fn unknown_file() {
        let mut files = data();
        files.insert("lang/de/gear.toml".into(), String::new());
        assert_error(files, "lang/de/gear.toml", None, "unknown file");
    }

    #[test]
    fn duplicate_id() {
        let mut files = data();
        append(
            &mut files,
            "skill-groups.toml",
            "\n[[skill-group]]\nid = \"engineering\"\n",
        );
        assert_error(
            files,
            "skill-groups.toml",
            Some("engineering"),
            "duplicate id",
        );
    }

    #[test]
    fn book_language_without_lang_dir() {
        let mut files = data();
        let book = "\n[[book]]\nid = \"x\"\ncode = \"X\"\nname = \"X\"\nlanguage = \"fr\"\n";
        append(&mut files, "books.toml", book);
        assert_error(files, "books.toml", Some("x"), "no lang/fr directory");
    }

    #[test]
    fn english_required() {
        let mut files = data();
        files.retain(|file, _| !file.starts_with("lang/en/"));
        assert_error(files, "lang/en", None, "English texts are required");
    }

    #[test]
    fn unknown_skill_group() {
        let mut files = data();
        let text = files["skills.toml"].replace("\"engineering\"", "\"nope\"");
        files.insert("skills.toml".into(), text);
        assert_error(
            files,
            "skills.toml",
            Some("aeronautics-mechanic"),
            "`nope` not found in skill-groups",
        );
    }

    #[test]
    fn skill_requires_unknown_ids() {
        for (from, to, id, category) in [
            (
                "type = \"technomancer\"",
                "type = \"nope\"",
                "compiling",
                "magic-types",
            ),
            (
                "aspect = \"sorcery\"",
                "aspect = \"nope\"",
                "counterspelling",
                "skill-groups",
            ),
            (
                "adept-power = \"astral-perception\"",
                "adept-power = \"nope\"",
                "assensing",
                "adept-powers",
            ),
        ] {
            let mut files = data();
            let text = files["skills.toml"].replacen(from, to, 1);
            files.insert("skills.toml".into(), text);
            let message = format!("`nope` not found in {category}");
            assert_error(files, "skills.toml", Some(id), &message);
        }
    }

    const QUALITY: &str = "\n[[quality]]\nid = \"x\"\nkind = \"positive\"\n";

    #[test]
    fn grant_unknown_quality() {
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(
            &mut files,
            "qualities.toml",
            "effects = [{ grant = { quality = \"nope\" } }]\n",
        );
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "`nope` not found in qualities",
        );
    }

    #[test]
    fn requires_unknown_metatype() {
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(
            &mut files,
            "qualities.toml",
            "requires = { not = { metatype = \"nope\" } }\n",
        );
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "`nope` not found in metatypes",
        );
    }

    #[test]
    fn requires_unknown_quality() {
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(
            &mut files,
            "qualities.toml",
            "requires = { any = [{ quality = \"nope\" }] }\n",
        );
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "`nope` not found in qualities",
        );
    }

    #[test]
    fn chosen_outside_choose() {
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        let effects =
            "effects = [{ modify = { stat = { attribute-max = \"chosen\" }, by = 1 } }]\n";
        append(&mut files, "qualities.toml", effects);
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "`chosen` outside `choose`",
        );
    }

    #[test]
    fn per_rating_amounts() {
        let rules = Rules::from_files(data()).unwrap_or_else(|e| panic!("{e:#?}"));
        assert!(matches!(
            &find(&rules.qualities, "will-to-live").effects[0],
            Effect::Modify { stat: Stat::Overflow, by: Amount::PerRating(by) } if by == &[1, 2, 3]
        ));
        let none = BTreeMap::new();
        assert_eq!(Amount::PerRating(vec![1, 2, 3]).at(Some(2), &none), 2);
        assert_eq!(Amount::PerRating(vec![1, 2, 3]).at(None, &none), 1);

        let by = "effects = [{ modify = { stat = \"reach\", by = [1, 2] } }]\n";
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(&mut files, "qualities.toml", by);
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "a value per rating needs `ratings`",
        );
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(&mut files, "qualities.toml", "ratings = [1, 2, 3]\n");
        append(&mut files, "qualities.toml", by);
        assert_error(files, "qualities.toml", Some("x"), "2 values for 3 ratings");
    }

    #[test]
    fn chosen_skill_only_on_qualities() {
        let rules = Rules::from_files(data()).unwrap_or_else(|e| panic!("{e:#?}"));
        assert!(chooses_skill(&find(&rules.qualities, "aptitude").effects));
        assert!(chooses_skill(
            &find(&rules.qualities, "loss-of-confidence").effects
        ));
        assert!(!chooses_skill(&find(&rules.qualities, "catlike").effects));

        let mut files = data();
        let metatypes = files.get_mut("metatypes.toml").unwrap();
        *metatypes = metatypes.replacen(
            "sprint-per-hit = 2\n",
            "sprint-per-hit = 2\neffects = [{ dice = { pool = { skill = \"chosen\" }, by = 1 } }]\n",
            1,
        );
        assert_error(
            files,
            "metatypes.toml",
            Some("human"),
            "a metatype cannot use the `chosen` skill",
        );

        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(
            &mut files,
            "qualities.toml",
            "effects = [{ modify = { stat = { skill-max = \"juggling\" }, by = 1 } }]\n",
        );
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "`juggling` not found in skills",
        );

        assert!(chooses_group(
            &find(&rules.qualities, "incompetent").effects
        ));
        assert!(!chooses_group(&find(&rules.qualities, "aptitude").effects));
        let mut files = data();
        let metatypes = files.get_mut("metatypes.toml").unwrap();
        *metatypes = metatypes.replacen(
            "sprint-per-hit = 2\n",
            "sprint-per-hit = 2\neffects = [{ unaware = { group = \"chosen\" } }]\n",
            1,
        );
        assert_error(
            files,
            "metatypes.toml",
            Some("human"),
            "a metatype cannot use the `chosen` group",
        );
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(
            &mut files,
            "qualities.toml",
            "effects = [{ forbid-skills = { group = \"juggling\" } }]\n",
        );
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "`juggling` not found in skill-groups",
        );

        assert!(chooses_matrix_action(
            &find(&rules.qualities, "codeslinger").effects
        ));
        let mut files = data();
        let metatypes = files.get_mut("metatypes.toml").unwrap();
        *metatypes = metatypes.replacen(
            "sprint-per-hit = 2\n",
            "sprint-per-hit = 2\neffects = [{ dice = { pool = { matrix-action = \"chosen\" }, by = 1 } }]\n",
            1,
        );
        assert_error(
            files,
            "metatypes.toml",
            Some("human"),
            "a metatype cannot use the `chosen` Matrix action",
        );
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(
            &mut files,
            "qualities.toml",
            "effects = [{ dice = { pool = { matrix-action = \"juggling\" }, by = 1 } }]\n",
        );
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "`juggling` not found in matrix-actions",
        );
    }

    #[test]
    fn per_part_amounts() {
        let rules = Rules::from_files(data()).unwrap_or_else(|e| panic!("{e:#?}"));
        let Effect::Dice { by, .. } = &find(&rules.qualities, "allergy").effects[0] else {
            panic!("not a dice effect");
        };
        let parts = |severity: &str| BTreeMap::from([("severity".to_owned(), severity.to_owned())]);
        assert_eq!(by.at(None, &parts("moderate")), -4);
        assert_eq!(by.at(None, &parts("severe")), 0);
        assert_eq!(by.at(None, &BTreeMap::new()), 0);

        let quality = concat!(
            "karma-parts.size = [{ id = \"small\", karma = 1 }, { id = \"big\", karma = 2 }]\n",
            "karma-parts.colour = [{ id = \"red\", karma = 1 }]\n",
        );
        for (by, message) in [
            (
                "{ size = { huge = 1 } }",
                "karma part `size` has no option `huge`",
            ),
            ("{ weight = { big = 1 } }", "`weight` is not a karma part"),
            (
                "{ size = { big = 1 }, colour = { red = 1 } }",
                "a value per option names exactly one karma part",
            ),
        ] {
            let mut files = data();
            append(&mut files, "qualities.toml", QUALITY);
            append(&mut files, "qualities.toml", quality);
            let effect = format!("effects = [{{ modify = {{ stat = \"reach\", by = {by} }} }}]\n");
            append(&mut files, "qualities.toml", &effect);
            assert_error(files, "qualities.toml", Some("x"), message);
        }
    }

    #[test]
    fn threshold_and_glitch_effects() {
        let rules = Rules::from_files(data()).unwrap_or_else(|e| panic!("{e:#?}"));
        assert!(matches!(
            &find(&rules.qualities, "juryrigger").effects[1],
            Effect::Threshold { pool: PoolTarget::Category(SkillCategory::Technical), by: Amount::Flat(-1), when: Some(w) }
                if w == "juryrigging"
        ));
        assert!(matches!(
            &find(&rules.qualities, "social-stress").effects[0],
            Effect::Glitch { pool: PoolTarget::Skill(SkillRef::Id(s)), by: Amount::Flat(-1), when: None }
                if s == "leadership"
        ));

        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        let effect =
            "effects = [{ glitch = { pool = { skill = \"nope\" }, by = 1, when = \"nah\" } }]\n";
        append(&mut files, "qualities.toml", effect);
        assert_error(
            files.clone(),
            "qualities.toml",
            Some("x"),
            "`nope` not found in skills",
        );
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "`nah` not found in conditions",
        );
    }

    #[test]
    fn dice_effects() {
        let dice = concat!(
            "effects = [\n",
            "    { dice = { pool = { skill = \"sneaking\" }, by = 2, when = \"in-rain\" } },\n",
            "    { dice = { pool = { attribute = \"agility\" }, by = 1 } },\n",
            "    { dice = { pool = { test = \"judge-intentions\" }, by = 1 } },\n",
            "    { dice = { when = \"in-rain\", by = 1 } },\n",
            "]\n",
        );
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(&mut files, "qualities.toml", dice);
        assert_error(
            files.clone(),
            "qualities.toml",
            Some("x"),
            "`in-rain` not found in conditions",
        );

        append(
            &mut files,
            "conditions.toml",
            "[[condition]]\nid = \"in-rain\"\n",
        );
        let text = "[in-rain]\nname = \"In rain\"\nsource = { book = \"sr5\", page = 1 }\n";
        append(&mut files, "lang/en/conditions.toml", text);
        let x = "[x]\nname = \"X\"\nsource = { book = \"sr5\", page = 1 }\n";
        append(&mut files, "lang/en/qualities.toml", x);
        let rules = Rules::from_files(files.clone()).unwrap_or_else(|e| panic!("{e:#?}"));
        assert!(matches!(
            &find(&rules.qualities, "x").effects[0],
            Effect::Dice { pool: Some(PoolTarget::Skill(SkillRef::Id(s))), by: Amount::Flat(2), when: Some(w) }
                if s == "sneaking" && w == "in-rain"
        ));
        assert!(matches!(
            &find(&rules.qualities, "x").effects[1],
            Effect::Dice {
                pool: Some(PoolTarget::Attribute(Attribute::Agility)),
                by: Amount::Flat(1),
                when: None
            }
        ));
        assert!(matches!(
            &find(&rules.qualities, "x").effects[2],
            Effect::Dice {
                pool: Some(PoolTarget::Test(Test::JudgeIntentions)),
                ..
            }
        ));

        append(
            &mut files,
            "qualities.toml",
            "\n[[quality]]\nid = \"y\"\nkind = \"positive\"\neffects = [{ dice = { pool = { skill = \"nope\" }, by = 1 } }]\n",
        );
        assert_error(
            files.clone(),
            "qualities.toml",
            Some("y"),
            "`nope` not found in skills",
        );

        append(
            &mut files,
            "qualities.toml",
            "\n[[quality]]\nid = \"z\"\nkind = \"positive\"\neffects = [{ dice = { by = 1 } }]\n",
        );
        assert_error(
            files,
            "qualities.toml",
            Some("z"),
            "`dice` needs a `pool` or a `when`",
        );
    }

    #[test]
    fn karma_and_ratings() {
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(
            &mut files,
            "qualities.toml",
            "karma = 4\nratings = [4, 8]\n",
        );
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "sets more than one of `karma`, `ratings`, `karma-parts`",
        );
    }

    #[test]
    fn ratings_and_karma_parts() {
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(
            &mut files,
            "qualities.toml",
            "ratings = [4, 8]\nkarma-parts.size = [{ id = \"small\", karma = 2 }]\n",
        );
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "sets more than one of `karma`, `ratings`, `karma-parts`",
        );
    }

    #[test]
    fn empty_karma_part() {
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(&mut files, "qualities.toml", "karma-parts.size = []\n");
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "karma part `size` has no options",
        );
    }

    #[test]
    fn duplicate_karma_part_option() {
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(
            &mut files,
            "qualities.toml",
            "karma-parts.size = [{ id = \"small\", karma = 2 }, { id = \"small\", karma = 3 }]\n",
        );
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "karma part `size` lists `small` twice",
        );
    }

    #[test]
    fn empty_choose() {
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(
            &mut files,
            "qualities.toml",
            "effects = [{ choose = { attribute = [], then = [] } }]\n",
        );
        assert_error(
            files,
            "qualities.toml",
            Some("x"),
            "`choose` lists no attributes",
        );
    }

    #[test]
    fn point_buy_for_unknown_metatype() {
        let mut files = data();
        let text = files[POINT_BUY].replace("troll = 90\n", "troll = 90\nnope = 10\n");
        files.insert(POINT_BUY.into(), text);
        assert_error(
            files,
            POINT_BUY,
            Some("nope"),
            "`nope` not found in metatypes",
        );
    }

    #[test]
    fn point_buy_for_unknown_magic_type() {
        let mut files = data();
        append(&mut files, POINT_BUY, "nope = 10\n");
        assert_error(
            files,
            POINT_BUY,
            Some("nope"),
            "`nope` not found in magic-types",
        );
    }

    #[test]
    fn magic_type_without_point_buy_karma() {
        let mut files = data();
        let text = files[POINT_BUY].replace("adept = 20\n", "");
        files.insert(POINT_BUY.into(), text);
        assert_error(files, POINT_BUY, Some("adept"), "no `magic-type-karma`");
    }

    #[test]
    fn magic_type_with_other_attribute() {
        let mut files = data();
        let text = files["magic-types.toml"].replace("\"resonance\"", "\"logic\"");
        files.insert("magic-types.toml".into(), text);
        assert_error(
            files,
            "magic-types.toml",
            Some("technomancer"),
            "not magic or resonance",
        );
    }

    #[test]
    fn magic_type_with_unknown_aspect() {
        let mut files = data();
        let text = files["magic-types.toml"].replace("\"enchanting\"", "\"nope\"");
        files.insert("magic-types.toml".into(), text);
        assert_error(
            files,
            "magic-types.toml",
            Some("aspected-magician"),
            "`nope` not found in skill-groups",
        );
    }

    #[test]
    fn metatype_without_point_buy_karma() {
        let mut files = data();
        let text = files[POINT_BUY].replace("troll = 90\n", "");
        files.insert(POINT_BUY.into(), text);
        assert_error(files, POINT_BUY, Some("troll"), "no `metatype-karma`");
    }

    #[test]
    fn priority_missing_letter() {
        let mut files = data();
        let text = files[PRIORITY].split("[E]").next().unwrap().to_owned();
        files.insert(PRIORITY.into(), text);
        assert_error(files, PRIORITY, None, "no `E`");
    }

    #[test]
    fn priority_for_unknown_metatype() {
        let mut files = data();
        let text = files[PRIORITY].replace("{ human = 1 }", "{ human = 1, nope = 0 }");
        files.insert(PRIORITY.into(), text);
        assert_error(
            files,
            PRIORITY,
            Some("nope"),
            "`nope` not found in metatypes",
        );
    }

    #[test]
    fn metatype_at_no_priority() {
        let mut files = data();
        let text = files[PRIORITY].replace(", troll = 5 }", " }");
        let text = text.replace(", troll = 0 }", " }");
        files.insert(PRIORITY.into(), text);
        assert_error(files, PRIORITY, Some("troll"), "at no priority");
    }

    #[test]
    fn priority_for_unknown_magic_type() {
        let mut files = data();
        append(&mut files, PRIORITY, "\n[E.magic.nope]\nrating = 1\n");
        assert_error(
            files,
            PRIORITY,
            Some("nope"),
            "`nope` not found in magic-types",
        );
    }

    #[test]
    fn priority_free_skills_from_unknown_group() {
        let mut files = data();
        let text = files[PRIORITY].replacen("\"tasking\"", "\"nope\"", 1);
        files.insert(PRIORITY.into(), text);
        assert_error(
            files,
            PRIORITY,
            Some("technomancer"),
            "`nope` not found in skill-groups",
        );
    }

    #[test]
    fn priority_free_skills_with_both_filters() {
        let mut files = data();
        let text = files[PRIORITY].replacen(
            "category = \"magical\"",
            "category = \"magical\", groups = [\"sorcery\"]",
            1,
        );
        files.insert(PRIORITY.into(), text);
        assert_error(
            files,
            PRIORITY,
            Some("magician"),
            "both `category` and `groups`",
        );
    }

    #[test]
    fn magic_type_at_no_priority() {
        let mut files = data();
        let text = files[PRIORITY].replace(".magic.adept]", ".magic.unused]");
        files.insert(PRIORITY.into(), text);
        assert_error(files, PRIORITY, Some("adept"), "at no priority");
    }

    #[test]
    fn missing_level() {
        let mut files = data();
        let text = files[CREATION]
            .split("[level.prime]")
            .next()
            .unwrap()
            .to_owned();
        files.insert(CREATION.into(), text);
        assert_error(files, CREATION, None, "no `level.prime`");
    }

    #[test]
    fn text_for_unknown_id() {
        let mut files = data();
        append(
            &mut files,
            "lang/de/skills.toml",
            "\n[nope]\nname = \"X\"\nsource = { book = \"grw\" }\n",
        );
        assert_error(
            files,
            "lang/de/skills.toml",
            Some("nope"),
            "`nope` not found in skills",
        );
    }

    #[test]
    fn text_with_unknown_book() {
        let mut files = data();
        let text = files["lang/de/skill-groups.toml"].replace("\"grw\"", "\"xyz\"");
        files.insert("lang/de/skill-groups.toml".into(), text);
        assert_error(
            files,
            "lang/de/skill-groups.toml",
            Some("engineering"),
            "unknown book `xyz`",
        );
    }

    #[test]
    fn text_with_book_in_other_language() {
        let mut files = data();
        let text = files["lang/de/skill-groups.toml"].replace("\"grw\"", "\"sr5\"");
        files.insert("lang/de/skill-groups.toml".into(), text);
        assert_error(
            files,
            "lang/de/skill-groups.toml",
            Some("engineering"),
            "book `sr5` is in `en`",
        );
    }

    #[test]
    fn unknown_specialization() {
        let mut files = data();
        let text = files["lang/de/skills.toml"].replace(
            "[aeronautics-mechanic.specializations]\n",
            "[aeronautics-mechanic.specializations]\nnope = \"X\"\n",
        );
        files.insert("lang/de/skills.toml".into(), text);
        assert_error(
            files,
            "lang/de/skills.toml",
            Some("aeronautics-mechanic"),
            "unknown specialization `nope`",
        );
    }

    #[test]
    fn english_incomplete() {
        let mut files = data();
        let text = files["lang/en/skills.toml"].replace("lta = \"LTA (blimp)\"\n", "");
        files.insert("lang/en/skills.toml".into(), text);
        assert_error(
            files,
            "lang/en/skills.toml",
            Some("aeronautics-mechanic"),
            "missing specialization `lta`",
        );

        let mut files = data();
        files.remove("lang/en/qualities.toml");
        assert_error(
            files,
            "lang/en/qualities.toml",
            Some("lucky"),
            "missing text",
        );
    }
}
