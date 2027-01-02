//! Rules data as authored in `data/`. Names and book references live in the
//! per-language files under `data/lang/<language>/`, keyed by entry id.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, Weak};

use crate::character::Priority;

mod catalogue;
mod category;
mod creation;
mod currency;
mod data;
mod data_files;
mod effect;
mod gear;
mod ids;
mod load;
mod options;
mod toxins;
mod vehicles;

pub use catalogue::*;
pub use category::*;
pub use creation::*;
pub use currency::*;
pub use data::*;
pub use data_files::*;
pub use effect::*;
pub use gear::*;
pub use ids::*;
pub use load::*;
pub use options::*;
pub use toxins::*;
pub use vehicles::*;

/// All rules data from one data directory, checked for consistency.
#[derive(Debug)]
pub struct Rules {
    pub books: Vec<Book>,
    pub metatypes: Vec<Metatype>,
    pub magic_types: Vec<MagicType>,
    pub skill_groups: Vec<SkillGroup>,
    pub skills: Catalogue<Skill>,
    pub knowledge_skills: Vec<KnowledgeSkill>,
    pub qualities: Catalogue<Quality>,
    pub contact_roles: Vec<ContactRole>,
    pub organizations: Vec<Organization>,
    pub conditions: Vec<Condition>,
    pub matrix_actions: Vec<MatrixAction>,
    pub resonance_actions: Vec<ResonanceAction>,
    pub spells: Catalogue<Spell>,
    pub rituals: Vec<Ritual>,
    pub metamagics: Vec<Metamagic>,
    pub echoes: Vec<Metamagic>,
    pub enchantments: Vec<Technique>,
    pub enhancements: Vec<Technique>,
    pub magical_societies: Vec<MagicalSociety>,
    pub currencies: Vec<Currency>,
    pub spell_rules: Vec<SpellRule>,
    pub rule_cards: Vec<RuleCard>,
    pub complex_forms: Vec<ComplexForm>,
    pub sprites: Vec<Sprite>,
    pub sprite_powers: Vec<SpritePower>,
    pub adept_powers: Catalogue<AdeptPower>,
    pub critter_powers: Vec<CritterPower>,
    pub spirits: Vec<Spirit>,
    pub elements: Vec<Element>,
    pub drake_types: Vec<DrakeType>,
    pub drake_powers: Vec<DrakePower>,
    pub traditions: Vec<Tradition>,
    pub mentor_spirits: Vec<MentorSpirit>,
    pub gear_features: Vec<GearFeature>,
    pub gear: Catalogue<Gear>,
    pub addictions: Vec<Addictive>,
    pub lifestyles: Vec<Lifestyle>,
    pub lifestyle_options: Vec<LifestyleOption>,
    pub entertainments: Vec<Entertainment>,
    pub point_buy: PointBuy,
    pub creation: CreationRules,
    pub priority: BTreeMap<Priority, PriorityRow>,
    pub options: Vec<RuleOption>,
    pub rulesets: Vec<Ruleset>,
    /// Language -> category -> entry id -> text.
    pub texts: BTreeMap<String, BTreeMap<Category, BTreeMap<String, Text>>>,
    /// The data files as read, before any option applies.
    files: Arc<BTreeMap<String, String>>,
    /// The data files the options changed.
    patched: BTreeMap<String, String>,
    /// The copies in use with choices applied, see [`Rules::playing`].
    copies: Mutex<BTreeMap<BTreeMap<String, String>, Weak<Rules>>>,
}

#[cfg(test)]
pub(crate) use tests::shipped_rules;

#[cfg(test)]
mod tests;
