use std::collections::BTreeMap;
use std::num::NonZeroU8;
use std::ops::RangeInclusive;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Category, Effect, FireMode, Limit, QualityId, Requirement, SkillId, SkillSet, Weapon};
use crate::character::{GearPick, KnowledgeKind, RuleChoices};
use crate::tr;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    /// The code in lower case, with `-<language>` when another edition has it.
    pub id: String,
    /// The abbreviation the books print; editions may share it ("SR5, S. 194").
    pub code: String,
    pub name: String,
    pub language: String,
    /// The original edition this book translates; picks name the original.
    #[serde(rename = "translation-of")]
    pub translation_of: Option<String>,
}

/// The book every character may use; `[rules] books` adds others.
pub const CORE_BOOK: &str = "book/sr5";
/// The book with the Sum to Ten and point-buy creation methods.
pub const RUN_FASTER: &str = "book/rf";
/// The book with lifestyle points for a team and entertainments without points.
pub const HARD_TARGETS: &str = "book/ht";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metatype {
    pub id: String,
    /// The metatype a metavariant belongs to and counts as.
    #[serde(rename = "variant-of")]
    pub variant_of: Option<String>,
    /// Karma it costs on top of its priority letter.
    #[serde(default, rename = "priority-karma")]
    pub priority_karma: u16,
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

/// A spirit type, SR5 p.303-304, GRW p.302-303.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spirit {
    pub id: String,
    /// Always uses Possession, never Materialization (FA p.52 necro spirits).
    #[serde(default)]
    pub possession: bool,
    /// Absent for those whose values the data does not have yet.
    pub stats: Option<SpiritStats>,
}

/// A sense that the power Enhanced Senses improves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Sense {
    Hearing,
    LowLightVision,
    ThermographicVision,
    Smell,
}

/// What Enhanced Senses covers.
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Senses {
    All(Vec<Sense>),
    /// Chosen when it is summoned.
    One(Vec<Sense>),
}

/// What a spirit has at any Force.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct SpiritStats {
    /// Added to the Force.
    pub attributes: BTreeMap<Attribute, i8>,
    /// Added to Force x 2.
    pub initiative: i8,
    /// Have the Force as their rating.
    pub skills: Vec<SkillId>,
    pub powers: Vec<String>,
    /// Of these it has one for every 3 points of Force.
    pub optional: Vec<String>,
    /// With `ENHANCED_SENSES`.
    pub senses: Option<Senses>,
    /// With `SKILL_POWER`: it gives a skill of one of these categories.
    #[serde(default)]
    pub skill_of: Vec<SkillCategory>,
    /// The powers of which the texts say more, without "critter-power/".
    #[serde(default)]
    pub details: Vec<String>,
}

pub const ENHANCED_SENSES: &str = "critter-power/enhanced-senses";
pub const SKILL_POWER: &str = "critter-power/skill";

/// A power of critters and spirits, Core p.394-401, GRW p.395-402.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CritterPower {
    pub id: String,
}

/// A knowledge skill or language to choose from; characters can have their own besides.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeSkill {
    pub id: String,
    pub kind: KnowledgeKind,
    /// Usual ones, any other is allowed too.
    #[serde(default)]
    pub specializations: Vec<String>,
    /// The open specialization of other skills, such as "corporation", that this skill's
    /// are the usual answers to.
    pub answers: Option<String>,
}

/// A type of elemental damage, Core p.170-171, GRW p.173-175; more in SG p.105.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Element {
    pub id: String,
    /// For toxic adepts (SG p.170); not checked yet, as no pick says who is one.
    #[serde(default)]
    pub toxic: bool,
}

/// A drake's dracoform, HS p.162-163, CK p.158-159.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DrakeType {
    pub id: String,
    /// Added in dracoform, past the metatype maximum too.
    pub attributes: BTreeMap<Attribute, u8>,
    /// The powers it has from the start.
    pub powers: Vec<String>,
}

/// A power of the dracoform, HS p.163-165, CK p.159-161.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct DrakePower {
    pub id: String,
    /// The cost of buying it in play; absent for those only a drake type gives.
    pub karma: Option<u16>,
    /// Bought up to Magic times instead of once.
    #[serde(default)]
    pub per_magic: bool,
    /// The drake types that may buy it; empty = all.
    #[serde(default)]
    pub types: Vec<String>,
    /// Apply in dracoform, once per purchase.
    #[serde(default)]
    pub effects: Vec<Effect>,
    pub attack: Option<DrakeAttack>,
    pub movement: Option<Movement>,
    /// Lifts the limit on how long the dracoform lasts.
    #[serde(default)]
    pub unlimited_shift: bool,
}

impl DrakePower {
    /// Why a drake of this type can't buy the power.
    pub fn purchase_problem(&self, kind: &DrakeType) -> Option<String> {
        let id = &self.id;
        if kind.powers.contains(id) {
            Some(tr!("the drake type has `{id}` already", id))
        } else if self.karma.is_none() || !self.types.is_empty() && !self.types.contains(&kind.id) {
            Some(tr!("`{id}` is not for this drake type", id))
        } else {
            None
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum DrakeAttack {
    /// Strength + `damage`, Physical.
    Natural {
        damage: u8,
        ap: i8,
        #[serde(default)]
        reach: u8,
    },
    /// Magic x 2 Physical, AP -Magic, with the pick's element (Core p.396, GRW p.396).
    Elemental,
}

/// Agility multipliers and meters per Sprint hit (Core p.393, GRW p.394).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Movement {
    pub walk: u8,
    pub run: u8,
    pub sprint: u8,
}

/// SR5 p.279-280, GRW p.277-278; more in SG p.41-53 and FA p.61-94.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tradition {
    pub id: String,
    /// The Drain Resistance pool.
    pub drain: [Attribute; 2],
    /// None when its followers cannot summon (FA p.86 Pariah).
    pub spirits: Option<TraditionSpirits>,
    /// Its spirits get Possession instead of Materialization (SG p.40).
    #[serde(default)]
    pub possession: bool,
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// Qualities its followers may pick for no Karma once they meet the
    /// requirements (VK p.60); negative ones give none.
    #[serde(default, rename = "free-qualities")]
    pub free_qualities: Vec<QualityId>,
    /// One mastery quality of up to this Karma is free.
    #[serde(rename = "free-mastery")]
    pub free_mastery: Option<u16>,
    /// Free powers for adepts.
    #[serde(default)]
    pub adept: Vec<MentorPower>,
    /// Has rules effects the data does not express yet.
    #[serde(default)]
    pub unmodelled: bool,
}

/// Stands for every spirit type: in a tradition's list those without `possession` (FA p.78
/// Draconic), in `spirit-services` all (HS p.41 Boar).
pub const ANY_SPIRIT: &str = "any";

/// The spirit types for each spell category; several = chosen per summoning.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TraditionSpirits {
    #[serde(deserialize_with = "one_or_more")]
    pub combat: Vec<String>,
    #[serde(deserialize_with = "one_or_more")]
    pub detection: Vec<String>,
    #[serde(deserialize_with = "one_or_more")]
    pub health: Vec<String>,
    #[serde(deserialize_with = "one_or_more")]
    pub illusion: Vec<String>,
    #[serde(deserialize_with = "one_or_more")]
    pub manipulation: Vec<String>,
}

impl TraditionSpirits {
    /// Of all categories, as listed.
    pub(crate) fn types(&self) -> impl Iterator<Item = &String> {
        self.by_category().into_iter().flat_map(|(_, ids)| ids)
    }

    pub(crate) fn by_category(&self) -> [(SpellCategory, &[String]); 5] {
        [
            (SpellCategory::Combat, &self.combat),
            (SpellCategory::Detection, &self.detection),
            (SpellCategory::Health, &self.health),
            (SpellCategory::Illusion, &self.illusion),
            (SpellCategory::Manipulation, &self.manipulation),
        ]
    }

    pub(crate) fn include(&self, spirit: &Spirit) -> bool {
        self.types().any(|id| spirit.is_meant_by(id))
    }
}

impl Spirit {
    /// Whether an id in the list of a tradition stands for it.
    pub(crate) fn is_meant_by(&self, id: &str) -> bool {
        id == self.id || id == ANY_SPIRIT && !self.possession
    }
}

fn one() -> u8 {
    1
}

/// A single id or a list of ids.
fn one_or_more<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Ids {
        One(String),
        More(Vec<String>),
    }
    Ok(match Ids::deserialize(d)? {
        Ids::One(id) => vec![id],
        Ids::More(ids) => ids,
    })
}

impl Quality {
    /// Whether a pick with these `parts` has to name something as its `detail`.
    pub fn takes_detail(&self, parts: &BTreeMap<String, String>) -> bool {
        self.detail || self.chosen_options(parts).any(|o| o.detail)
    }

    /// The options `parts` names.
    pub fn chosen_options<'a>(
        &'a self,
        parts: &'a BTreeMap<String, String>,
    ) -> impl Iterator<Item = &'a PartOption> {
        parts.iter().filter_map(|(part, chosen)| {
            let mut options = self.karma_parts.get(part)?.iter();
            options.find(|o| o.id == *chosen)
        })
    }

    /// Whether `parts` names one option for each karma part.
    pub(crate) fn parts_valid(&self, parts: &BTreeMap<String, String>) -> bool {
        parts.len() == self.karma_parts.len()
            && parts.iter().all(|(part, chosen)| {
                self.karma_parts
                    .get(part)
                    .is_some_and(|options| options.iter().any(|o| o.id == *chosen))
            })
    }
}

/// The mentor spirits a quality may name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MentorKind {
    Any,
    Animal,
}

/// Marks a mastery quality (FA p.30-31, VK p.32-33).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mastery {
    /// Followers need 2 less in every skill the quality requires.
    #[serde(default)]
    pub traditions: Vec<String>,
    /// The Karma for aspected magicians, where it differs.
    #[serde(rename = "aspected-karma")]
    pub aspected_karma: Option<u16>,
    /// Karma off each spell learned; not off preparations and rituals.
    #[serde(default, rename = "spell-discount")]
    pub spell_discount: u16,
}

/// Marks the Drake quality (HS p.163, CK p.159): the pick names a drake type, part
/// of the Karma may be owed, and it does not count against the positive cap.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drake {
    /// The Magic of a drake without a magic type.
    pub magic: u8,
    /// The element of the Elemental Attack; another costs `element_karma`.
    pub element: String,
    #[serde(rename = "element-karma")]
    pub element_karma: u16,
}

/// An adept's Way (SG p.176, SG-DE p.206): the powers whose cost it may halve.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Way {
    #[serde(default)]
    pub powers: Vec<WayPower>,
    /// Every power but these, instead of `powers`.
    #[serde(default)]
    pub except: Vec<String>,
    /// Standard implants cost the Essence of alphaware (SG p.177, SG-DE p.207).
    #[serde(default)]
    pub standard_as_alphaware: bool,
    /// Who came from another Way keeps the metamagics learned on it (SG p.177, SG-DE p.208).
    #[serde(default)]
    pub keeps_metamagics: bool,
    /// Taken for so many points of Magic lost to implants, in play instead of Karma (SG p.177,
    /// SG-DE p.208; at creation too: ruling, user 2026-12-31).
    #[serde(default)]
    pub magic_lost: Option<u8>,
    /// Lost once Magic was raised by so many points since, whatever was lost in between (SG
    /// p.177, SG-DE p.208; ruling, user 2026-12-31).
    #[serde(default)]
    pub magic_regained: Option<u8>,
    /// One discount may go to a power from another Way's `powers`.
    #[serde(default)]
    pub other_way: bool,
    /// Foci that cost 2 Karma less to bond.
    #[serde(default)]
    pub foci: Vec<String>,
    /// The same for a qi focus with Improved Ability for one of these skills.
    #[serde(default)]
    pub qi_foci: Vec<SkillSet>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WayPower {
    pub id: String,
    /// Narrows a `skill` choice to these.
    #[serde(default)]
    pub skills: Vec<SkillSet>,
    /// Narrows a `limit` choice to these.
    #[serde(default)]
    pub limits: Vec<Limit>,
}

/// A mentor spirit, SR5 p.320-324, GRW p.319-323; more in SG p.199-200, SG-DE
/// p.231-234 and FA p.94-101.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct MentorSpirit {
    pub id: String,
    /// Based on a real-world animal, for the Beast's Way.
    #[serde(default)]
    pub animal: bool,
    /// Who may follow it.
    pub requires: Option<Requirement>,
    /// The skills a `chosen` skill in `all` may be.
    #[serde(default)]
    pub skill_choice: Vec<SkillSet>,
    #[serde(default)]
    pub all: Vec<Effect>,
    #[serde(default)]
    pub magician: Vec<Effect>,
    /// Alternatives of the advantage of every follower by id, one of them the pick's
    /// `advantage`; not beside a `magician_choice`.
    #[serde(default)]
    pub all_choice: BTreeMap<String, Vec<Effect>>,
    /// Alternatives of the magician advantage by id, one of them the pick's
    /// `advantage`.
    #[serde(default)]
    pub magician_choice: BTreeMap<String, Vec<Effect>>,
    /// The free powers of the adept advantage.
    #[serde(default)]
    pub adept: Vec<MentorPower>,
    pub test: Option<MentorTest>,
    #[serde(default)]
    pub disadvantage: Vec<Effect>,
    /// Has rules the data does not express yet.
    #[serde(default)]
    pub unmodelled: bool,
}

impl MentorSpirit {
    /// The alternatives the pick's `advantage` names one of, if there are any.
    pub fn alternatives(&self, magician: bool) -> Option<&BTreeMap<String, Vec<Effect>>> {
        let magicians = magician.then_some(&self.magician_choice);
        let mut offered = [Some(&self.all_choice), magicians].into_iter().flatten();
        offered.find(|choices| !choices.is_empty())
    }
}

/// A free power of a mentor's adept advantage or a tradition, taken as a `mentor`
/// power pick.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MentorPower {
    /// The powers it may be (Raven: one of two).
    pub power: Vec<String>,
    /// Free levels, 1 if not given.
    pub level: Option<u8>,
    /// Instead of `level`: the Power Points the picks of these powers share, for
    /// levels or purchases that may be split.
    pub points: Option<f64>,
    /// Narrows a `skill` choice to these.
    #[serde(default)]
    pub skills: Vec<SkillSet>,
    pub attribute: Option<Attribute>,
}

/// The disadvantage's `Test::Mentor`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MentorTest {
    /// Charisma + Willpower if not given.
    #[serde(default = "mentor_test_attributes")]
    pub attributes: [Attribute; 2],
    pub threshold: Option<u8>,
    /// Condition ids.
    pub when: Vec<String>,
}

fn mentor_test_attributes() -> [Attribute; 2] {
    [Attribute::Charisma, Attribute::Willpower]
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
    pub id: SkillId,
    pub category: SkillCategory,
    pub attribute: Attribute,
    pub limit: SkillLimit,
    pub group: Option<String>,
    pub defaultable: bool,
    /// Taken once per weapon or vehicle; each pick names it in `detail`.
    #[serde(default)]
    pub specific: bool,
    #[serde(default)]
    pub specializations: Vec<String>,
    #[serde(default, rename = "specialization-required")]
    pub specialization_required: bool,
    /// Who may take the skill at all; absent = everyone.
    pub requires: Option<Requirement>,
}

/// What limits the hits of a skill's test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkillLimit {
    /// The higher one of Mental and Social (Core p.278, GRW p.276).
    Astral,
    /// Of the spell, spirit or focus.
    Force,
    /// Of the sprite.
    Level,
    /// A Matrix attribute, by the action.
    Matrix,
    /// Of the weapon.
    Accuracy,
    /// Of the vehicle.
    Handling,
    #[serde(untagged)]
    Own(Limit),
}

/// Whether a quality may be picked more than once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Repeatable {
    #[default]
    Never,
    /// With other karma parts each time.
    PerPart,
    /// With another `detail` each time.
    PerDetail,
    /// With another `hand` each time, so only with more than two arms.
    PerHand,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quality {
    pub id: QualityId,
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
    /// The most Karma all picks of a repeatable quality may add up to.
    #[serde(rename = "karma-max")]
    pub karma_max: Option<u16>,
    /// The same at creation, if that is less.
    #[serde(rename = "creation-karma-max")]
    pub creation_karma_max: Option<u16>,
    /// What a `grant` can name as the `detail`.
    #[serde(default)]
    pub details: Vec<String>,
    #[serde(default)]
    pub effects: Vec<Effect>,
    pub requires: Option<Requirement>,
    #[serde(default)]
    pub repeatable: Repeatable,
    /// The pick's `detail` names something the data does not type, e.g. the allergen;
    /// the choice text `detail` says what.
    #[serde(default)]
    pub detail: bool,
    /// The `detail` is an element; another can be typed.
    #[serde(default, rename = "detail-element")]
    pub detail_element: bool,
    pub choices: Option<Choices>,
    /// The lowest rating the chosen skill may have.
    #[serde(rename = "skill-min")]
    pub skill_min: Option<u8>,
    /// The pick names a mentor spirit.
    pub mentor: Option<MentorKind>,
    pub way: Option<Way>,
    /// Can't be gained in play.
    #[serde(default, rename = "creation-only")]
    pub creation_only: bool,
    pub mastery: Option<Mastery>,
    pub drake: Option<Drake>,
    /// What comes with it for free and goes with it again, each item and part marked `factory`.
    #[serde(default)]
    pub gear: Vec<GearPick>,
    /// The attack with a natural weapon.
    pub weapon: Option<Weapon>,
    /// Has rules effects that `effects` does not (fully) express yet.
    #[serde(default)]
    pub unmodelled: bool,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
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
    /// Only with this option the pick's `detail` names something; see `Quality::detail`.
    #[serde(default)]
    pub detail: bool,
    /// The book it comes from, if not that of the quality.
    pub book: Option<String>,
    pub requires: Option<Requirement>,
}

impl PartOption {
    pub fn allowed(&self, books: &RuleChoices) -> bool {
        self.book.as_ref().is_none_or(|book| books.allows(book))
    }
}

/// What a quality lets choose besides, at no cost; the choice text `choice` says what it is.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choices {
    pub of: ChoiceOf,
    #[serde(default)]
    pub count: ChoiceCount,
    /// The same may be chosen again.
    #[serde(default)]
    pub again: bool,
    /// Only mystic adepts choose.
    #[serde(default, rename = "mystic-adepts")]
    pub mystic_adepts: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChoiceOf {
    /// Types of spirits the character couldn't summon before, of those `ANY_SPIRIT` means.
    Spirits,
    Options(Vec<ChoiceOption>),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChoiceOption {
    pub id: String,
    pub requires: Option<Requirement>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChoiceCount {
    Fixed(u8),
    PerLevel,
    /// One for so many full ranks in the skill.
    PerRanks {
        skill: SkillId,
        ranks: NonZeroU8,
    },
}

impl Default for ChoiceCount {
    fn default() -> Self {
        Self::Fixed(1)
    }
}

/// What a contact is, such as a fixer.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContactRole {
    pub id: String,
}

/// A whole organization as a contact (RF p.176-177 / SL-DE p.180-181).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Organization {
    pub id: String,
    /// The bonus dice it gives on legwork and networking.
    pub connection: u8,
    /// The books leave the bonus open: `connection` is only where it starts.
    #[serde(default)]
    pub connection_open: bool,
    #[serde(default = "one")]
    pub loyalty: u8,
    /// Counts as spent on positive qualities; 0 for one that comes with a quality.
    pub karma: u8,
    pub requires: Option<Requirement>,
}

/// A situation a conditional dice bonus applies in; its wording is in the texts.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub id: String,
    /// Its wording says only when, not for which tests.
    #[serde(default, rename = "tests-open")]
    pub tests_open: bool,
}

/// Core p.237, GRW p.234.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixAction {
    pub id: String,
    /// Absent for actions without a test.
    pub test: Option<MatrixTest>,
}

/// The skill with Resonance.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResonanceTest {
    pub skill: SkillId,
    /// Absent where it is the Level of the complex form or sprite.
    pub limit: Option<Limit>,
}

/// Core p.250-251, GRW p.248-250.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResonanceAction {
    pub id: String,
    /// Absent for actions without a test.
    pub test: Option<ResonanceTest>,
}

/// Core p.283, GRW p.281.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Spell {
    pub id: String,
    pub category: SpellCategory,
    #[serde(rename = "type")]
    pub kind: SpellType,
    pub range: SpellRange,
    /// Only spells that do damage have it.
    pub damage: Option<SpellDamage>,
    /// Added to the Damage Value and AP the Force gives an indirect spell.
    #[serde(default)]
    pub dv_modifier: i8,
    #[serde(default)]
    pub ap_modifier: i8,
    #[serde(default)]
    pub ignores_armor: bool,
    pub duration: SpellDuration,
    /// Added to the Force; the Drain is 2 at least.
    pub drain: i8,
    /// As printed, in lower case.
    #[serde(default)]
    pub keywords: Vec<String>,
    /// Set when each version is learned as its own spell.
    pub version: Option<SpellVersion>,
    /// Who may learn the spell; absent = everyone.
    pub requires: Option<Requirement>,
}

impl Spell {
    /// Does Force + net hits with AP -Force; a direct one its net hits, which nothing resists
    /// (Core p.283, GRW p.286).
    pub fn is_indirect(&self) -> bool {
        self.keywords.iter().any(|k| k == "indirect")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum SpellCategory {
    Combat,
    Detection,
    Health,
    Illusion,
    Manipulation,
}

impl SpellCategory {
    pub const ALL: [SpellCategory; 5] = [
        SpellCategory::Combat,
        SpellCategory::Detection,
        SpellCategory::Health,
        SpellCategory::Illusion,
        SpellCategory::Manipulation,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpellType {
    Physical,
    Mana,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpellRange {
    Touch,
    LineOfSight,
    LineOfSightArea,
    #[serde(rename = "self")]
    Caster,
    #[serde(rename = "self-area")]
    CasterArea,
    /// In the spell's description.
    Special,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpellDamage {
    Physical,
    Stun,
    /// In the spell's description.
    Special,
}

/// Of a spell or complex form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpellDuration {
    Instant,
    Sustained,
    Permanent,
    /// In the description.
    Special,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpellVersion {
    /// One per Physical or Mental attribute.
    Attribute,
    /// One per named target, e.g. a life form.
    Detail,
    /// One per spirit type; the `detail` holds its id.
    Spirit,
}

/// Core p.297, GRW p.296.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ritual {
    pub id: String,
    /// As printed, in lower case.
    #[serde(default)]
    pub keywords: Vec<String>,
    /// Set when each version is learned as its own ritual; `attribute` doesn't fit.
    pub version: Option<SpellVersion>,
    /// Who may learn the ritual; absent = everyone.
    pub requires: Option<Requirement>,
}

/// Learned with a grade of initiation, or an echo learned with one of submersion;
/// Core p.258, p.325, GRW p.256, p.324.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Metamagic {
    pub id: String,
    /// Who may learn it; absent = every initiate.
    pub requires: Option<Requirement>,
    /// How many grades can give it.
    #[serde(default = "one")]
    pub times: u8,
    /// Whether it is a Power Point instead.
    #[serde(default)]
    pub power_point: bool,
    /// The ritual it is instead, the first of an art (SG p.139, SG-DE p.163).
    pub ritual: Option<String>,
    /// A type of spirit one can summon besides the tradition's (FA p.44, VK p.46).
    pub spirit: Option<String>,
    /// Added to the Drain of spells cast with Spellcasting (FA p.44, VK p.45).
    #[serde(default)]
    pub drain: i8,
    /// The item whose benefits an echo gives, its Rating being how many grades gave it.
    pub gear: Option<String>,
    /// A value per level is per initiate grade.
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// Set while the data misses what it does.
    #[serde(default)]
    pub unmodelled: bool,
}

/// An enchantment or an enhancement of an adept power; initiates learn them for Karma alone
/// (SG p.139, SG-DE p.163).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Technique {
    pub id: String,
    pub requires: Requirement,
    /// A value per level is per initiate grade.
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// Set while the data misses what it does.
    #[serde(default)]
    pub unmodelled: bool,
}

/// A printed magical group (SG p.57-76, SG-DE p.59-81).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct MagicalSociety {
    pub id: String,
    /// A month, or a year. None when the books name no amount; the notes tell.
    #[serde(default)]
    pub dues: u32,
    #[serde(default)]
    pub dues_per_year: bool,
    /// Of the dues; none for nuyen.
    pub currency: Option<String>,
}

/// What a keyword, category, type or range means for the spells that have all it names, or for
/// the rituals with the keyword.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellRule {
    pub id: String,
    #[serde(default)]
    pub ritual: bool,
    pub category: Option<SpellCategory>,
    #[serde(rename = "type")]
    pub kind: Option<SpellType>,
    /// Any of them; empty = all.
    #[serde(default)]
    pub ranges: Vec<SpellRange>,
    pub keyword: Option<String>,
}

/// Rules in a few words, for the play sheet. The rows are the `choices` of the text, each a title
/// and what it says, parted by the first ": "; values of the character stand there in braces.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleCard {
    pub id: String,
    pub section: CardSection,
    pub rows: Vec<CardRow>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CardSection {
    HowToRoll,
    EdgeAndHealing,
    /// Climbing, and what social tests are rolled against.
    UsingSkills,
    ActionPhase,
    Actions,
    AttackConditions,
    AttackModifiers,
    BodyParts,
    BodyEffects,
    /// Forces and Drain of spells.
    Casting,
    AstralSpace,
    /// Beside the values of the spirits.
    Conjuring,
    SpiritServices,
    /// Fading, threading and the living persona.
    Resonance,
    /// Beside the values of the sprites.
    Compiling,
    SpriteTasks,
    /// The ways to be online, what is illegal, and how devices defend.
    Matrix,
    /// Noise, finding icons, and hosts.
    MatrixSurroundings,
    /// Vehicles, drones and foci.
    Gear,
    /// Reputation, fake SINs and contacts.
    Profile,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardRow {
    pub id: String,
    /// Only for characters of whom all of this is true.
    #[serde(default, rename = "if")]
    pub needs: Vec<CardFact>,
    pub unless: Option<CardFact>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CardFact {
    Any(Vec<CardFact>),
    /// The character's rules allow the book.
    Book(String),
    /// Has the skill with a rating, or from a skillsoft.
    Trained(SkillId),
    /// Has a weapon of the skill that no vehicle carries.
    Wields(SkillId),
    /// Has a weapon with the mode that no vehicle carries.
    Fires(FireMode),
    /// On a vehicle or drone.
    MountedWeapon,
    /// Has the attribute, whatever it is.
    Magic,
    Resonance,
    Spells,
    /// Can have a persona in the Matrix.
    Persona,
    Aid(Aid),
    #[serde(untagged)]
    Requires(Requirement),
}

/// What makes up for the conditions of an attack (Core p.175, GRW p.176).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Aid {
    LowLight,
    Thermographic,
    FlareCompensation,
    Ultrasound,
    Magnification,
    Smartlink,
}

impl SpellRule {
    pub fn applies_to(&self, spell: &Spell) -> bool {
        !self.ritual
            && self.category.is_none_or(|c| c == spell.category)
            && self.kind.is_none_or(|k| k == spell.kind)
            && (self.ranges.is_empty() || self.ranges.contains(&spell.range))
            && self.fits_keywords(&spell.keywords)
    }

    pub fn applies_to_ritual(&self, ritual: &Ritual) -> bool {
        self.ritual && self.fits_keywords(&ritual.keywords)
    }

    /// Whether the rule is about the keyword, so that its name is the keyword's. A type or range
    /// may say the same as the keyword.
    pub fn explains(&self, keyword: &str) -> bool {
        self.keyword.as_deref() == Some(keyword) || self.id == format!("spell-rule/{keyword}")
    }

    fn fits_keywords(&self, keywords: &[String]) -> bool {
        self.keyword.as_ref().is_none_or(|k| keywords.contains(k))
    }
}

/// Core p.252, GRW p.250.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct ComplexForm {
    pub id: String,
    pub target: FormTarget,
    pub duration: SpellDuration,
    /// Added to the Level; the Fading is 2 at least.
    pub fading: i8,
    /// One form per Matrix attribute, each learned on its own.
    #[serde(default)]
    pub per_matrix_attribute: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FormTarget {
    Persona,
    Device,
    File,
    Sprite,
    #[serde(rename = "self")]
    Technomancer,
}

/// Core p.258-259, GRW p.255-256.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sprite {
    pub id: String,
    /// Added to the Level.
    pub attributes: BTreeMap<MatrixAttribute, i8>,
    /// Added to Level x 2.
    pub initiative: u8,
    /// Have the Level as their rating.
    pub skills: Vec<SkillId>,
    pub powers: Vec<String>,
}

/// The skill with the Level.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpriteTest {
    pub skill: SkillId,
    pub limit: MatrixAttribute,
}

/// Core p.256-257, GRW p.254.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpritePower {
    pub id: String,
    /// Absent for powers without a test.
    pub test: Option<SpriteTest>,
}

/// Core p.369, GRW p.372; its levels and points Run Faster p.216-218, SL p.220-223.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Lifestyle {
    pub id: String,
    /// Nuyen a month.
    pub cost: u32,
    pub starting_nuyen: StartingNuyen,
    /// The next higher lifestyle.
    pub next: Option<String>,
    /// How high it is among the lifestyles (Hard Targets p.139).
    pub tier: u8,
    pub levels: BTreeMap<LifestyleCategory, LevelRange>,
    /// Lifestyle points.
    pub points: u8,
    /// Has 1D6 more points, rolled every month.
    #[serde(default)]
    pub rolls_points: bool,
    /// Nuyen less rent for each hit of a test on Etiquette every month (Run Faster p.218,
    /// SL p.223).
    #[serde(default)]
    pub hit_saves: u32,
    /// Nuyen a month for each raised level, instead of a share of `cost`.
    pub level_cost: Option<u32>,
    /// The Core options are not for it.
    #[serde(default)]
    pub no_options: bool,
    /// Whether it pays for `Stat::Upkeep` too.
    #[serde(default)]
    pub covers_upkeep: bool,
    /// Beside the others: what is `free_from` it is free with no other lifestyle.
    #[serde(default)]
    pub special: bool,
    /// Costs nothing in a month it isn't used.
    #[serde(default)]
    pub unused_is_free: bool,
    /// Options that are part of it, their effects counted already.
    #[serde(default)]
    pub included: Vec<String>,
    /// The entertainments it can't have.
    #[serde(default)]
    pub without: Vec<EntertainmentKind>,
    /// The entertainments that come with it, for neither nuyen nor points.
    #[serde(default)]
    pub provides: Vec<EntertainmentKind>,
}

/// Run Faster p.218-219, SL p.223-224.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum LifestyleCategory {
    /// Comforts & Necessities.
    Comforts,
    Security,
    Neighborhood,
}

impl LifestyleCategory {
    pub const ALL: [Self; 3] = [Self::Comforts, Self::Security, Self::Neighborhood];

    pub fn name(self) -> &'static str {
        match self {
            Self::Comforts => tr!("Comforts & Necessities"),
            Self::Security => tr!("Security"),
            Self::Neighborhood => tr!("Neighborhood"),
        }
    }
}

/// The level a lifestyle has and the one it can be raised to.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct LevelRange(pub u8, pub u8);

/// Run Faster p.220-222, SL p.225.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EntertainmentKind {
    /// Part of the home or near it, for everyone who lives there.
    Asset,
    Service,
    Outing,
}

/// Run Faster p.219-224, SL p.224-229.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Entertainment {
    pub id: String,
    pub kind: EntertainmentKind,
    /// Lifestyle points, the fewest with `max_points`.
    pub points: u8,
    pub max_points: Option<u8>,
    /// Nuyen a month.
    pub cost: u32,
    /// Nuyen a month for each point after the first, when bought without points.
    #[serde(default)]
    pub further_cost: u32,
    /// The lowest lifestyle that pays for it.
    pub free_from: Option<String>,
    /// Comes with the lifestyles that pay for it, for no points either.
    #[serde(default)]
    pub automatic: bool,
    /// The entry of another book that this one updates.
    pub replaces: Option<String>,
    /// A lifestyle the character has to have, for this home or another.
    pub needs_lifestyle: Option<String>,
    /// More than one in a home.
    #[serde(default)]
    pub repeatable: bool,
    /// Is a certain bar, city, item and the like.
    #[serde(default)]
    pub named: bool,
    /// A garage or workshop, which some options are for.
    #[serde(default)]
    pub workplace: bool,
    /// Allows a test on Survival every month, its points the limit, for better comforts (Hard
    /// Targets p.141, HZ p.136).
    #[serde(default)]
    pub hunting: bool,
    #[serde(default)]
    pub effects: Vec<Effect>,
}

/// What a character starts with on this primary lifestyle: the sum of the `dice` `times` this
/// (Core p.95, GRW p.79).
#[derive(Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartingNuyen {
    pub dice: u8,
    pub times: u32,
}

impl StartingNuyen {
    /// What the dice can add up to.
    pub fn rolls(&self) -> RangeInclusive<u8> {
        self.dice..=self.dice.saturating_mul(6)
    }
}

/// Core p.370, GRW p.374; Run Faster p.224-226, SL p.229-231.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct LifestyleOption {
    pub id: String,
    #[serde(default)]
    pub on: OptionOn,
    /// Of the cost of the lifestyle, or of the asset it is `on`.
    #[serde(default)]
    pub percent: i32,
    /// Nuyen a month.
    #[serde(default)]
    pub cost: i32,
    /// Lifestyle points it gives or takes.
    #[serde(default)]
    pub points: i8,
    /// Added to the levels of the home.
    #[serde(default)]
    pub levels: BTreeMap<LifestyleCategory, i8>,
    /// Added to their maximums.
    #[serde(default)]
    pub maximums: BTreeMap<LifestyleCategory, i8>,
    /// Levels of comforts lost for a month at a hit with 1D6 (Hard Targets p.141, HZ p.137).
    #[serde(default)]
    pub breaks: u8,
    /// The least levels the home has to have.
    #[serde(default)]
    pub needs_levels: BTreeMap<LifestyleCategory, u8>,
    /// How many levels better security takes the neighborhood for.
    #[serde(default)]
    pub response: i8,
    /// Security takes 1D6 hours longer.
    #[serde(default)]
    pub remote: bool,
    /// Entertainments the home can't have, or with `excludes_everywhere` no home.
    #[serde(default)]
    pub excludes: Vec<String>,
    #[serde(default)]
    pub excludes_everywhere: bool,
    /// Options the home can't have beside it.
    #[serde(default)]
    pub excludes_options: Vec<String>,
    /// Like `Lifestyle::provides`.
    #[serde(default)]
    pub provides: Vec<EntertainmentKind>,
    /// The one lifestyle it is for.
    pub only: Option<String>,
    pub requires: Option<Requirement>,
    /// More than one on the same asset.
    #[serde(default)]
    pub repeatable: bool,
    #[serde(default)]
    pub effects: Vec<Effect>,
}

/// What a lifestyle option is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OptionOn {
    #[default]
    Home,
    /// A garage or workshop.
    Workplace,
    /// An asset of one or two points.
    SmallAsset,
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
    /// A `per-level` power's cap below Magic, e.g. max 3 (SG p.169).
    pub max_level: Option<u8>,
    /// Who may take the power, e.g. a prerequisite power (SG p.169); absent = every adept.
    pub requires: Option<Requirement>,
    pub choice: Option<PowerChoice>,
    /// What a `detail` choice offers by name; anything else can be typed. An effect's
    /// value per option names them under `detail`.
    #[serde(default)]
    pub details: Vec<String>,
    /// For a `skill` choice: the skills it may name, minus `except`.
    #[serde(default)]
    pub skills: Vec<SkillSet>,
    #[serde(default)]
    pub except: Vec<SkillId>,
    /// An `element` choice names toxic elements only (SG p.176).
    #[serde(default)]
    pub toxic_elements: bool,
    /// Raises Reaction or Initiative only as long as no implant in use does.
    #[serde(default)]
    pub sole_boost: bool,
    /// `chosen` refers to the pick's `skill` or `limit`.
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// An attack the adept can make with whatever is at hand.
    pub weapon: Option<Weapon>,
    /// Takes an action or some time to use; others always work.
    #[serde(default)]
    pub activated: bool,
    /// Has rules effects the data does not express yet.
    #[serde(default)]
    pub unmodelled: bool,
}

impl AdeptPower {
    pub fn allows_element(&self, element: &Element) -> bool {
        element.toxic || !self.toxic_elements
    }

    /// The Power Points of the power at `level`, 1 if not given.
    pub fn cost_at(&self, level: Option<u8>) -> Option<f64> {
        let level = level.unwrap_or(1);
        let table = || self.levels.get(usize::from(level).checked_sub(1)?).copied();
        self.cost
            .or(self.per_level.map(|c| c * f64::from(level)))
            .or_else(table)
    }

    /// The highest level the power takes: its level table or `max-level`.
    pub fn level_cap(&self) -> Option<u8> {
        u8::try_from(self.levels.len())
            .ok()
            .filter(|&n| n > 0)
            .or(self.max_level)
    }

    /// What a Way's discount saves: half of one level's cost, nothing on powers of
    /// 0.25 Power Points (SG p.176). Level tables have no cost per level; the only
    /// one, Improved Reflexes, is on no Way's list.
    pub(crate) fn way_saving(&self) -> f64 {
        self.cost
            .or(self.per_level)
            .filter(|&cost| cost > 0.25)
            .map_or(0.0, |cost| cost / 2.0)
    }
}

/// What an adept power is bought for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PowerChoice {
    /// A Physical attribute.
    Attribute,
    Skill,
    Limit,
    Element,
    /// Free text, e.g. a sense.
    Detail,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixTest {
    pub skill: SkillId,
    pub attribute: Attribute,
    pub limit: MatrixAttribute,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum MatrixAttribute {
    Attack,
    Sleaze,
    DataProcessing,
    Firewall,
}

impl MatrixAttribute {
    pub const ALL: [MatrixAttribute; 4] = [
        Self::Attack,
        Self::Sleaze,
        Self::DataProcessing,
        Self::Firewall,
    ];
}

/// Language-specific text for one entry.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub name: String,
    /// None for what only suggests, such as knowledge skills.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    /// Where there is more of it, for those who use that book.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub further: Option<Source>,
    /// Specialization id to display name; active and knowledge skills only.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub specializations: BTreeMap<String, String>,
    /// Choice id to display name; options, mentor spirits, gear, qualities, adept powers and
    /// rule cards only.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub choices: BTreeMap<String, String>,
    /// Rules of the entry that no value shows, one per line.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// Choice id to the rules that hold only for it, one per line.
    #[serde(
        default,
        rename = "choice-notes",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub choice_notes: BTreeMap<String, Vec<String>>,
    /// What a focus does, with `{dice}`, `{force}` and `{of}` for what the pick has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub does: Option<String>,
}

impl Text {
    /// The named parts of an entry in `category` and what they're called.
    pub(super) fn parts(&self, category: Category) -> (&BTreeMap<String, String>, &'static str) {
        match category {
            Category::Options
            | Category::MentorSpirits
            | Category::Gear
            | Category::Qualities
            | Category::AdeptPowers
            | Category::RuleCards
            | Category::Spirits => (&self.choices, "choice"),
            _ => (&self.specializations, "specialization"),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub book: String,
    pub page: Option<u16>,
}
