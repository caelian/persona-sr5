use super::*;
use crate::rules::{GearCategory, LifestyleCategory, Weapon};

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Character {
    pub name: String,
    /// What others see, in the player's own words.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub looks: BTreeMap<Appearance, String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// The life so far.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub background: String,
    pub metatype: String,
    pub creation: Creation,
    #[serde(default, skip_serializing_if = "RuleChoices::is_empty")]
    pub rules: RuleChoices,
    /// The pick from the "Magic or Resonance" column, technomancers included;
    /// absent for a mundane character.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magic: Option<Magic>,
    /// Final natural ratings.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<Attribute, u8>,
    /// Ranks above the metatype minimum bought with attribute (or special attribute) points.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attribute_points: BTreeMap<Attribute, u8>,
    /// Group ratings bought with skill group points, or with Karma in point-buy, where
    /// [`Character::settle_groups`] tells what is a group.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub skill_groups: BTreeMap<String, u8>,
    #[serde(default, rename = "skill", skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<SkillPick>,
    /// Karma turned into nuyen.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub gear_karma: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub knowledge: Vec<KnowledgePick>,
    #[serde(default, rename = "contact", skip_serializing_if = "Vec::is_empty")]
    pub contacts: Vec<Contact>,
    #[serde(default, rename = "quality", skip_serializing_if = "Vec::is_empty")]
    pub qualities: Vec<QualityPick>,
    /// Paid for with nuyen; the first is the primary one.
    #[serde(default, rename = "lifestyle", skip_serializing_if = "Vec::is_empty")]
    pub lifestyles: Vec<LifestylePick>,
    /// Bought with nuyen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gear: Vec<GearPick>,
    /// The rates of currencies for which no book has one.
    #[serde(default, rename = "currency", skip_serializing_if = "Vec::is_empty")]
    pub currencies: Vec<OwnRate>,
    /// Attacks with the other one alone are at a penalty.
    #[serde(default = "right", skip_serializing_if = "is_right")]
    pub main_hand: Side,
    /// Present once creation is over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub career: Option<Career>,
    /// Agents only learn that there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub portrait: Option<Portrait>,
    /// Only set by [`Character::dracoform`]: the dracoform's effects apply.
    #[serde(skip)]
    pub shifted: bool,
}

/// Books, rule options and starting creation method shared by the characters that
/// follow the profile.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    /// Original book ids allowed besides Core.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub books: Vec<String>,
    /// What new characters start with, see [`RuleChoices::starting_method`].
    #[serde(default)]
    pub method: CreationMethod,
    /// Option id -> choice id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub choices: BTreeMap<String, String>,
}

/// The rules a character plays by: its profile's, extended and overridden by its own;
/// empty for the usual ones.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct RuleChoices {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rulesets: Vec<String>,
    /// Option id -> choice id; overrides the rulesets and the profile.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub choices: BTreeMap<String, String>,
    /// Original book ids allowed besides Core and the profile's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub books: Vec<String>,
    /// Books of the profile this character does without.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub without_books: Vec<String>,
    /// The followed profile as last seen, so the file plays the same where it is missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<Profile>,
}

impl RuleChoices {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn profile_books(&self) -> &[String] {
        self.profile.as_ref().map_or(&[], |p| &p.books)
    }

    /// The original books allowed besides Core.
    pub(crate) fn allowed_books(&self) -> impl Iterator<Item = &String> {
        let inherited = self.profile_books().iter();
        self.books
            .iter()
            .chain(inherited.filter(|b| !self.without_books.contains(b)))
    }

    pub fn allows(&self, book: &str) -> bool {
        self.allowed_books().any(|b| b == book)
    }

    /// Allows the book or not, stored only where it differs from the profile.
    pub fn allow_book(&mut self, book: &str, on: bool) {
        self.books.retain(|b| b != book);
        self.without_books.retain(|b| b != book);
        if self.allows(book) != on {
            let list = if on {
                &mut self.books
            } else {
                &mut self.without_books
            };
            list.push(book.to_owned());
        }
    }

    /// Core has the Priority system only; RF p.62-64 adds the others (ruling, user).
    pub fn allows_method(&self, method: CreationMethod) -> bool {
        method == CreationMethod::Priority || self.allows(RUN_FASTER)
    }

    /// The profile's method for new characters; Priority while its books don't have that.
    pub fn starting_method(&self) -> CreationMethod {
        let method = self.profile.as_ref().map(|p| p.method);
        method
            .filter(|&m| self.allows_method(m))
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum CreationMethod {
    #[default]
    Priority,
    SumToTen,
    PointBuy,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(tag = "method", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Creation {
    PointBuy {
        /// Rejected by `creation_report`; kept for a house-rules overlay.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level: Option<Level>,
    },
    Priority {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level: Option<Level>,
        priorities: Priorities,
    },
    SumToTen {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level: Option<Level>,
        priorities: Priorities,
    },
}

impl Creation {
    pub fn method(&self) -> CreationMethod {
        match self {
            Self::PointBuy { .. } => CreationMethod::PointBuy,
            Self::Priority { .. } => CreationMethod::Priority,
            Self::SumToTen { .. } => CreationMethod::SumToTen,
        }
    }

    /// `None` for point-buy, which has no play levels.
    pub fn level(&self) -> Option<Level> {
        match self {
            Self::PointBuy { .. } => None,
            Self::Priority { level, .. } | Self::SumToTen { level, .. } => {
                Some(level.unwrap_or(Level::Standard))
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Magic {
    #[serde(rename = "type")]
    pub kind: String,
    /// The skill group an aspected magician uses; at Priority also the free
    /// skill group, at the option's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aspect: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tradition: Option<String>,
    /// Skill ids the Priority option gives at its rating; each needs one
    /// `[[skill]]` entry, whose rating may go higher.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub free_skills: Vec<SkillId>,
    /// Power Points a mystic adept buys with Karma.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_points: Option<u8>,
    #[serde(default, rename = "spell", skip_serializing_if = "Vec::is_empty")]
    pub spells: Vec<Formula>,
    /// Free spells given up for Karma that only mastery qualities can use
    /// (FA p.31 / VK p.33).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub swapped_spells: u8,
    /// Alchemical versions, learned apart from the spells (Core p.305 / GRW p.304).
    #[serde(default, rename = "preparation", skip_serializing_if = "Vec::is_empty")]
    pub preparations: Vec<Formula>,
    #[serde(default, rename = "ritual", skip_serializing_if = "Vec::is_empty")]
    pub rituals: Vec<RitualPick>,
    #[serde(default, rename = "power", skip_serializing_if = "Vec::is_empty")]
    pub powers: Vec<PowerPick>,
    /// Ids of those learned beyond the grades of initiation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enchantments: Vec<String>,
    /// Ids of the enhancements of adept powers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enhancements: Vec<String>,
    /// One per grade of initiation or submersion, the first grade first.
    #[serde(default, rename = "initiation", skip_serializing_if = "Vec::is_empty")]
    pub initiations: Vec<Initiation>,
    /// Those the character is bonded to.
    #[serde(default, rename = "group", skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<MagicalGroup>,
    #[serde(
        default,
        rename = "complex-form",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub complex_forms: Vec<ComplexFormPick>,
    #[serde(default, rename = "sprite", skip_serializing_if = "Vec::is_empty")]
    pub sprites: Vec<SpritePick>,
}

/// A learned spell; `attribute` or `detail` names the version for spells
/// that have one.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Formula {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute: Option<Attribute>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// A learned ritual; `detail` names the version for rituals that have one.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RitualPick {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// What a grade of initiation or submersion gave, and what made it cheaper.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Initiation {
    /// Or an echo.
    pub metamagic: String,
    /// Initiated with a magical group, or submerged with a submersion group.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub group: bool,
    /// Or a submersion task.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ordeal: bool,
    /// Learned at a school, for nuyen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub schooling: bool,
}

/// A magical group one is bonded to by the ritual Group Bond (SG p.129, SG-DE p.149).
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct MagicalGroup {
    pub name: String,
    /// A month, or a year.
    #[serde(default, skip_serializing_if = "career::is_zero_u32")]
    pub dues: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dues_per_year: bool,
    /// Of the dues; absent for nuyen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<Picked>,
    /// The individual strictures of its oath; `true` for one that is broken and not atoned for.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub strictures: BTreeMap<Stricture, bool>,
    /// What the group agreed on: each broken stricture brings all of them.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub penalties: BTreeSet<Penalty>,
}

/// For breaking a stricture, until atoned for (SG p.131, SG-DE p.152). Only the loss of Magic or
/// an attribute changes the character; the others are kept as notes.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Penalty {
    Branding,
    Burn,
    CrippleBody,
    CrippleAgility,
    CrippleReaction,
    CrippleStrength,
    MagicLoss,
    PainOfDeath,
}

impl Penalty {
    pub const ALL: [Penalty; 8] = [
        Penalty::Branding,
        Penalty::Burn,
        Penalty::CrippleBody,
        Penalty::CrippleAgility,
        Penalty::CrippleReaction,
        Penalty::CrippleStrength,
        Penalty::MagicLoss,
        Penalty::PainOfDeath,
    ];

    /// What it takes a point of.
    pub fn lowers(self) -> Option<Attribute> {
        match self {
            Penalty::CrippleBody => Some(Attribute::Body),
            Penalty::CrippleAgility => Some(Attribute::Agility),
            Penalty::CrippleReaction => Some(Attribute::Reaction),
            Penalty::CrippleStrength => Some(Attribute::Strength),
            Penalty::MagicLoss => Some(Attribute::Magic),
            Penalty::Branding | Penalty::Burn | Penalty::PainOfDeath => None,
        }
    }
}

/// What a magical group can demand of each member (SG p.130, SG-DE p.151).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Stricture {
    Attendance,
    Belief,
    Deed,
    Dues,
    ExclusiveMembership,
    ExclusiveRitual,
    Fraternity,
    Geasa,
    Obedience,
    Secrecy,
    Service,
}

impl Stricture {
    pub const ALL: [Stricture; 11] = [
        Stricture::Attendance,
        Stricture::Belief,
        Stricture::Deed,
        Stricture::Dues,
        Stricture::ExclusiveMembership,
        Stricture::ExclusiveRitual,
        Stricture::Fraternity,
        Stricture::Geasa,
        Stricture::Obedience,
        Stricture::Secrecy,
        Stricture::Service,
    ];
}

/// A learned complex form; `matrix-attribute` names the version for forms
/// learned per Matrix attribute.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct ComplexFormPick {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matrix_attribute: Option<MatrixAttribute>,
}

/// A registered sprite; its Level is the Resonance.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpritePick {
    pub id: String,
    /// The tasks it owes, at least one.
    pub tasks: u8,
}

impl SpritePick {
    pub fn sprite<'a>(&self, rules: &'a Rules) -> Option<&'a Sprite> {
        rules.sprites.iter().find(|s| s.id == self.id)
    }
}

/// An adept power; the choice field matches the power's `choice`, `detail`
/// also names an exotic skill.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct PowerPick {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute: Option<Attribute>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill: Option<SkillId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<Limit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Picked>,
    /// Free from the mentor's adept advantage or the tradition: costs no Power Points, stacks
    /// with bought levels (ruling Q8).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mentor: bool,
    /// One level costs half through the character's Way (SG p.176).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub way: bool,
}

impl PowerPick {
    pub fn power<'a>(&self, rules: &'a Rules) -> Option<&'a AdeptPower> {
        rules.adept_powers.iter().find(|p| p.id == self.id)
    }

    /// Whether both pick the same power and choice, at any level and cost.
    pub fn same_choice(&self, other: &PowerPick) -> bool {
        PowerPick {
            level: other.level,
            mentor: other.mentor,
            way: other.way,
            ..self.clone()
        } == *other
    }

    /// Whether both can't be listed together: the same choice, unless a free
    /// mentor pick and a bought one of a power bought `per_level` (ruling Q8).
    pub fn clashes(&self, other: &PowerPick, per_level: bool) -> bool {
        self.same_choice(other) && (self.mentor == other.mentor || !per_level)
    }
}

/// Play level; absent means standard.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Street,
    Standard,
    Prime,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Priorities {
    pub metatype: Priority,
    pub attributes: Priority,
    pub magic: Priority,
    pub skills: Priority,
    pub resources: Priority,
}

impl Priorities {
    pub(super) fn letters(&self) -> [Priority; 5] {
        [
            self.metatype,
            self.attributes,
            self.magic,
            self.skills,
            self.resources,
        ]
    }

    /// What the letters cost under Sum to Ten.
    pub fn sum_to_ten(&self, rules: &Rules) -> u8 {
        let costs = self.letters().map(|l| rules.priority[&l].sum_to_ten_cost);
        costs.iter().sum()
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
pub enum Priority {
    A,
    B,
    C,
    D,
    E,
}

/// A skill's total rating; ranks not from `points` are bought with Karma.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct SkillPick {
    pub id: SkillId,
    /// What a "(specific)" skill applies to, e.g. the exotic weapon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Picked>,
    pub rating: u8,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub points: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub specializations: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom_specializations: Vec<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub specialization_points: u8,
}

#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct KnowledgePick {
    /// The id of a listed skill, or what the player calls their own.
    pub name: Picked,
    pub kind: KnowledgeKind,
    /// Absent for a native language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub points: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub native: bool,
    /// Can't be learned without reading, which costs an illiterate character more.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub needs_reading: bool,
    /// Ids of those listed for the skill, or for the one that `answers` an open one of it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub specializations: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom_specializations: Vec<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub specialization_points: u8,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum KnowledgeKind {
    #[default]
    Street,
    Academic,
    Professional,
    Interest,
    Language,
}

impl KnowledgeKind {
    /// In the order they are listed: languages before all other knowledge.
    pub const ALL: [Self; 5] = [
        Self::Language,
        Self::Street,
        Self::Academic,
        Self::Professional,
        Self::Interest,
    ];

    /// The attribute its skills are linked to: Core p.148, p.150 / GRW p.75, p.149-150.
    pub fn attribute(self) -> Attribute {
        match self {
            KnowledgeKind::Academic | KnowledgeKind::Professional => Attribute::Logic,
            KnowledgeKind::Street | KnowledgeKind::Interest | KnowledgeKind::Language => {
                Attribute::Intuition
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Contact {
    /// What they are, an id of `contact-roles`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<Picked>,
    /// What they are called.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Of an organization its Connection bonus.
    pub connection: u8,
    pub loyalty: u8,
    /// What they mostly do for the character.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<ContactService>,
    /// One of the character's family.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub family: bool,
    /// The character has something on them: Loyalty is the leverage.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub blackmail: bool,
    /// A whole organization instead of a person, an id of `organizations`; it has no role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub organization: Option<Picked>,
    /// What an organization that isn't listed costs.
    #[serde(
        default,
        rename = "organization-karma",
        skip_serializing_if = "Option::is_none"
    )]
    pub organization_karma: Option<u8>,
    /// How they like to be paid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment: Option<ContactPayment>,
    /// The chips (RF p.176 / SL-DE p.180) they owe the character, below zero those the character
    /// owes them. What the career log has of it adds up to this.
    #[serde(default, skip_serializing_if = "is_zero_i16")]
    pub chips: i16,
    /// The player's own; the career log goes without them.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
}

/// What a contact can do for the character (RF p.173 / SL-DE p.177).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ContactService {
    Legwork,
    Networking,
    Swag,
    ShadowService,
    PersonalFavor,
    Support,
}

impl ContactService {
    pub(crate) const ALL: [Self; 6] = [
        Self::Legwork,
        Self::Networking,
        Self::Swag,
        Self::ShadowService,
        Self::PersonalFavor,
        Self::Support,
    ];

    /// The only ones an organization has to offer (RF p.177 / SL-DE p.181).
    pub(crate) const OF_ORGANIZATIONS: [Self; 2] = [Self::Legwork, Self::Networking];

    pub fn name(self) -> &'static str {
        match self {
            Self::Legwork => tr!("Legwork"),
            Self::Networking => tr!("Networking"),
            Self::Swag => tr!("Swag"),
            Self::ShadowService => tr!("Shadow service"),
            Self::PersonalFavor => tr!("Personal favor"),
            Self::Support => tr!("Support"),
        }
    }
}

/// What a contact takes for help (RF p.179 / SL-DE p.184).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ContactPayment {
    Credstick,
    HardCurrency,
    CorporateScrip,
    ForeignCurrency,
    DrekJobs,
    ShadowrunnerJob,
    FreeLabor,
    WorkItems,
    EasyToSellItems,
    HobbyItems,
}

impl ContactPayment {
    pub const ALL: [Self; 10] = [
        Self::Credstick,
        Self::HardCurrency,
        Self::CorporateScrip,
        Self::ForeignCurrency,
        Self::DrekJobs,
        Self::ShadowrunnerJob,
        Self::FreeLabor,
        Self::WorkItems,
        Self::EasyToSellItems,
        Self::HobbyItems,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Credstick => tr!("Cash: credstick"),
            Self::HardCurrency => tr!("Cash: hard currency"),
            Self::CorporateScrip => tr!("Cash: corporate scrip"),
            Self::ForeignCurrency => tr!("Cash: foreign currency"),
            Self::DrekJobs => tr!("Service: drek jobs"),
            Self::ShadowrunnerJob => tr!("Service: shadowrunner job"),
            Self::FreeLabor => tr!("Service: free labor"),
            Self::WorkItems => tr!("Barter: items for their work"),
            Self::EasyToSellItems => tr!("Barter: easy to sell"),
            Self::HobbyItems => tr!("Barter: for hobby or vice"),
        }
    }
}

/// A lifestyle, paid for in advance.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LifestylePick {
    pub id: String,
    /// What the player calls the home.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Not used for a permanent one.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub months: u8,
    /// Months in a row whose rent was not paid.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub missed: u8,
    /// Nuyen of rent still to be paid for earlier months.
    #[serde(default, skip_serializing_if = "career::is_zero_u32")]
    pub owed: u32,
    /// Bought for good.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub permanent: bool,
    /// Everyone who lives there, the character included; they split the cost.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub people: u8,
    /// Ids of lifestyle options for the whole home.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// The 1D6 lifestyle points rolled this month, for a lifestyle that rolls them.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub rolled: u8,
    /// How many levels hunting and things that broke change Comforts & Necessities by this month.
    #[serde(default, skip_serializing_if = "is_zero_i8")]
    pub comforts_change: i8,
    /// Levels bought with a lifestyle point each (Run Faster p.216).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub raised: BTreeMap<LifestyleCategory, u8>,
    #[serde(
        default,
        rename = "entertainment",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub entertainments: Vec<EntertainmentPick>,
}

/// An asset, service or outing of a home (Run Faster p.219).
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EntertainmentPick {
    pub id: String,
    /// Which bar, club, city, item or sport.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
    /// The lifestyle points spent on it, for one that takes more than its fewest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<u8>,
    /// Paid in nuyen instead of lifestyle points (Hard Targets p.140); `points` still says how
    /// much of it there is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub without_points: bool,
    /// Ids of lifestyle options for this asset alone; some can be there more than once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
}

impl EntertainmentPick {
    pub fn new(id: String) -> Self {
        EntertainmentPick {
            id,
            detail: String::new(),
            points: None,
            without_points: false,
            options: Vec::new(),
        }
    }
}

impl LifestylePick {
    /// One month of it, for the character alone.
    pub fn new(id: String) -> Self {
        LifestylePick {
            id,
            name: String::new(),
            months: 1,
            missed: 0,
            owed: 0,
            permanent: false,
            people: 1,
            options: Vec::new(),
            rolled: 1,
            comforts_change: 0,
            raised: BTreeMap::new(),
            entertainments: Vec::new(),
        }
    }
}

/// An item bought, with the parts bought for it.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GearPick {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    /// Packs, for what is sold in packs.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub quantity: u8,
    /// The skill a tool kit or a reflex recorder is for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill: Option<SkillId>,
    /// The class of weapon that ammunition is for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<GearCategory>,
    /// E.g. the name on a fake SIN, or the weapon of an exotic skill. Of an exotic weapon the
    /// detail of the skill it is used with; absent = the skill called like the weapon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Picked>,
    /// The spells a focus is made for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spells: Option<SpellCategory>,
    /// The type of spirit a focus is made for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spirit: Option<String>,
    /// The item an autosoft is made for: the vehicle, or for Targeting the weapon. Left out in a
    /// smart firing platform, where it is always the weapon that is on it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// What a qi focus gives; its Force is 4 times the Power Points that would cost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power: Option<PowerPick>,
    /// Of a focus: Karma was spent to use it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bonded: bool,
    /// What was paid, for an item of any price; absent = its lowest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<u32>,
    /// A cyberlimb's Strength before enhancements, customized above the usual 3.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strength: Option<u8>,
    /// A cyberlimb's Agility before enhancements, customized above the usual 3.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agility: Option<u8>,
    /// Which arm or leg a cyberlimb replaces; the `second-` ones are arms only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<Side>,
    /// What a weapon is held in, or the arm an implanted one is in; absent = as usual, like
    /// what takes arms the character lacks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hand: Option<Grip>,
    /// What a weapon fires, at most one for each kind of ammunition it takes; does nothing
    /// while the character has none of it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loaded: Vec<Loaded>,
    /// Of the one weapon the Special Modifications quality is for; one can be there repeatedly.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifications: Vec<WeaponModification>,
    /// Of an implant and all its parts.
    #[serde(default, skip_serializing_if = "is_standard")]
    pub grade: Grade,
    /// Of an implant in play: it came while the character was on the Burnout's Way, so a standard
    /// one costs the Essence of alphaware, for good.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub burnout: bool,
    /// Not worn, or an implant, focus or soft that is switched off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stowed: bool,
    /// Of a fake SIN: it was checked and found out (Core p.364 / GRW p.367).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub burned: bool,
    /// Of symbiotes: they starved. They do nothing any more, but their Essence stays gone.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dead: bool,
    /// Of a drug, what a dose of it does to the character; absent = none is taken. Of several
    /// entries of a drug only the first one counts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taken: Option<DrugPhase>,
    /// Its WiFi is switched off, and with it what needs WiFi.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub offline: bool,
    /// A slave of the commlink or cyberdeck, a vehicle of the rigger console if there is one,
    /// whose autosofts and programs it uses while it runs none of its own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub slaved: bool,
    /// Of several rigger consoles: the one in use; absent = the best one. Of several chosen ones
    /// the best counts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chosen: bool,
    /// The device the persona runs on; absent = the best one, or a technomancer's living persona.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub persona: bool,
    /// Of a cyberdeck: what the values of its attribute array are for, highest first; absent =
    /// Attack, Sleaze, Data Processing, Firewall.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrangement: Option<[MatrixAttribute; 4]>,
    /// Of a cyberdeck: the attribute an Overclocker has raised; counts only with that quality.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overclocked: Option<MatrixAttribute>,
    /// It costs nothing and stays: a weapon mount or an autosoft sold with what it is in, or an
    /// item that comes with a quality. They are added along with that.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub factory: bool,
    /// E.g. the licences on a fake SIN.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub with: Vec<GearPick>,
}

/// Ammunition in a weapon, as it was bought.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Loaded {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<GearCategory>,
    /// The substance in it. Without any of these left, the same with another one is used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dose: Option<String>,
}

impl Loaded {
    pub fn with(rules: &Rules, ammo: &GearPick) -> Loaded {
        Loaded {
            id: ammo.id.clone(),
            class: ammo.class,
            dose: ammo.dose(rules).map(|p| p.id.clone()),
        }
    }

    pub fn fits(&self, rules: &Rules, weapon: &Weapon) -> bool {
        let mut gear = rules.gear.iter();
        gear.any(|g| g.id == self.id && weapon.fires(g, self.class))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum DrugPhase {
    InEffect,
    /// It has worn off, which has effects of its own.
    Afterwards,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Appearance {
    Sex,
    Age,
    Height,
    Weight,
    Hair,
    Eyes,
    Skin,
}

impl Appearance {
    pub const ALL: [Appearance; 7] = [
        Appearance::Sex,
        Appearance::Age,
        Appearance::Height,
        Appearance::Weight,
        Appearance::Hair,
        Appearance::Eyes,
        Appearance::Skin,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Appearance::Sex => tr!("Sex"),
            Appearance::Age => tr!("Age"),
            Appearance::Height => tr!("Height"),
            Appearance::Weight => tr!("Weight"),
            Appearance::Hair => tr!("Hair"),
            Appearance::Eyes => tr!("Eyes"),
            Appearance::Skin => tr!("Skin"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Side {
    Left,
    Right,
    /// Of the second pair of arms.
    SecondLeft,
    SecondRight,
}

impl Side {
    pub(crate) const ALL: [Side; 4] =
        [Self::Left, Self::Right, Self::SecondLeft, Self::SecondRight];
    pub(crate) const FIRST: [Side; 2] = [Self::Left, Self::Right];
    pub(crate) const SECOND: [Side; 2] = [Self::SecondLeft, Self::SecondRight];

    pub fn name(self) -> &'static str {
        match self {
            Side::Left => tr!("left"),
            Side::Right => tr!("right"),
            Side::SecondLeft => tr!("second left"),
            Side::SecondRight => tr!("second right"),
        }
    }

    /// The other one of the pair.
    pub(crate) fn other(self) -> Side {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
            Side::SecondLeft => Side::SecondRight,
            Side::SecondRight => Side::SecondLeft,
        }
    }

    /// The same side of the first pair.
    pub(crate) fn first(self) -> Side {
        match self {
            Side::Left | Side::SecondLeft => Side::Left,
            Side::Right | Side::SecondRight => Side::Right,
        }
    }
}

fn right() -> Side {
    Side::Right
}

fn is_right(side: &Side) -> bool {
    *side == Side::Right
}

/// The hands that hold a weapon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Grip {
    Left,
    Right,
    Both,
    /// In a hand of the second pair of arms.
    SecondLeft,
    SecondRight,
    SecondBoth,
}

impl Grip {
    pub(crate) const ALL: [Grip; 6] = [
        Self::Left,
        Self::Right,
        Self::Both,
        Self::SecondLeft,
        Self::SecondRight,
        Self::SecondBoth,
    ];
    /// In one hand.
    pub(crate) const ONE: [Grip; 4] =
        [Self::Left, Self::Right, Self::SecondLeft, Self::SecondRight];
    /// In two hands.
    pub(crate) const TWO: [Grip; 2] = [Self::Both, Self::SecondBoth];

    /// Both hands of the pair with `side`.
    pub(crate) fn both(side: Side) -> Grip {
        if side == side.first() {
            Self::Both
        } else {
            Self::SecondBoth
        }
    }

    pub(crate) fn hands(self) -> &'static [Side] {
        match self {
            Grip::Left => &[Side::Left],
            Grip::Right => &[Side::Right],
            Grip::Both => &Side::FIRST,
            Grip::SecondLeft => &[Side::SecondLeft],
            Grip::SecondRight => &[Side::SecondRight],
            Grip::SecondBoth => &Side::SECOND,
        }
    }
}

impl From<Side> for Grip {
    fn from(side: Side) -> Self {
        match side {
            Side::Left => Self::Left,
            Side::Right => Self::Right,
            Side::SecondLeft => Self::SecondLeft,
            Side::SecondRight => Self::SecondRight,
        }
    }
}

fn is_standard(grade: &Grade) -> bool {
    *grade == Grade::Standard
}

fn one() -> u8 {
    1
}

fn is_one(n: &u8) -> bool {
    *n == 1
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QualityPick {
    pub id: QualityId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    /// Karma part name -> the chosen option id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub parts: BTreeMap<String, String>,
    /// The pick for a `choose` effect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute: Option<Attribute>,
    /// Levels per limit for a `chosen` limit effect, adding up to the rating.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub limits: BTreeMap<Limit, u8>,
    /// The active skill a quality's `chosen` skill effects apply to; `detail` names
    /// the specific skill for exotic ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill: Option<SkillId>,
    /// The `name` of the knowledge or language skill, instead of `skill`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub knowledge: Option<Picked>,
    /// The skill group a quality's `chosen` group effects apply to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// The Matrix action a quality's `chosen` action effects apply to.
    #[serde(
        default,
        rename = "matrix-action",
        skip_serializing_if = "Option::is_none"
    )]
    pub matrix_action: Option<String>,
    /// The spirit type a quality's `chosen` spirit effects apply to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spirit: Option<String>,
    /// The mentor of the Mentor Spirit quality or a Way that brings one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mentor: Option<String>,
    /// The mentor advantage a mystic adept chose (Core p.320, GRW p.320).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<MentorSide>,
    /// Which of the mentor's `all-choice` or `magician-choice` alternatives applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advantage: Option<String>,
    /// The dracoform of the Drake quality.
    #[serde(
        default,
        rename = "drake-type",
        skip_serializing_if = "Option::is_none"
    )]
    pub drake_type: Option<String>,
    /// Karma of the Drake quality still to be paid in play; no dracoform before.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub owed: u8,
    /// Another element for the dracoform's Elemental Attack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<String>,
    /// Optional dracoform powers bought in play, and how often.
    #[serde(
        default,
        rename = "drake-powers",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub drake_powers: BTreeMap<String, u8>,
    /// What the data does not type yet, e.g. an allergen; for an addiction the id of the drug,
    /// BTL or other addictive item, or of an entry in `addictions`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Picked>,
    /// What a mastery lets choose, by the quality's `choices`: ids of its options or of spirits.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
    /// Of Ambidextrous with a second pair of arms: which hand becomes another main hand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hand: Option<Side>,
    /// The kind of an addiction, where what `detail` names has none of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dependency: Option<Dependency>,
}

impl QualityPick {
    /// Whether both can't be listed together.
    pub(crate) fn clashes(&self, other: &QualityPick, repeatable: Repeatable) -> bool {
        self.id == other.id
            && match repeatable {
                Repeatable::Never => true,
                Repeatable::PerPart => self.parts == other.parts,
                Repeatable::PerDetail => self.detail == other.detail,
                Repeatable::PerHand => self.hand == other.hand,
            }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum MentorSide {
    Magician,
    Adept,
}

/// An active skill with its exotic detail, or a knowledge or language skill by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillKey<'a> {
    Active(&'a SkillId, Option<&'a Picked>),
    Knowledge(&'a Picked),
}

impl QualityPick {
    /// The skill the pick names, if any.
    pub fn skill_key(&self) -> Option<SkillKey<'_>> {
        match (&self.skill, &self.knowledge) {
            (Some(id), _) => Some(SkillKey::Active(id, self.detail.as_ref())),
            (None, Some(name)) => Some(SkillKey::Knowledge(name)),
            (None, None) => None,
        }
    }
}

impl SkillPick {
    pub(super) fn label(&self) -> String {
        match &self.detail {
            Some(detail) => {
                tr!(
                    "skill `{id}` ({detail})",
                    id = self.id,
                    detail = detail.stored()
                )
            }
            None => tr!("skill `{id}`", id = self.id),
        }
    }
}

fn is_zero_i16(n: &i16) -> bool {
    *n == 0
}

fn is_zero_i8(n: &i8) -> bool {
    *n == 0
}

pub(super) fn is_zero(n: &u8) -> bool {
    *n == 0
}

pub const LETTERS: [Priority; 5] = [
    Priority::A,
    Priority::B,
    Priority::C,
    Priority::D,
    Priority::E,
];

/// The attributes every metatype rates.
pub const NATURAL: [Attribute; 9] = [
    Attribute::Body,
    Attribute::Agility,
    Attribute::Reaction,
    Attribute::Strength,
    Attribute::Willpower,
    Attribute::Logic,
    Attribute::Intuition,
    Attribute::Charisma,
    Attribute::Edge,
];
