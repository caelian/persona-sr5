use std::collections::BTreeMap;

use serde::Deserialize;

use super::{LimbPlace, Skill, SkillCategory};
use crate::character::Level;

/// Karma point-buy rates; raising a rating costs new rating x its multiplier.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct PointBuy {
    pub starting_karma: u16,
    /// Most Karma turned into nuyen.
    pub gear_karma_max: u8,
    /// Of the gear bought at creation.
    pub availability_max: u32,
    pub device_rating_max: u8,
    /// Whether initiation is allowed at creation.
    pub initiation: bool,
    pub attribute: u16,
    pub active_skill: u16,
    pub skill_group: u16,
    /// Also language skills.
    pub knowledge_skill: u16,
    pub specialization: u16,
    /// Per spell, preparation or ritual.
    pub spell: u16,
    pub complex_form: u16,
    /// Per task a sprite registered at creation owes.
    pub sprite_task: u16,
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
    /// Of any skill or skill group once creation is over.
    pub skill_max_in_play: u8,
    /// Connection + Loyalty.
    pub contact_karma_max: u16,
    /// Of any contact, in play too.
    pub connection_max: u8,
    pub loyalty_max: u8,
    /// Karma per Power Point a mystic adept buys in play; 0 for none.
    pub power_point_in_play: u16,
    /// What a test with the whole body averages the Strength and Agility of.
    pub whole_body: Vec<LimbPlace>,
    /// Karma for a grade of initiation or submersion: this and `initiation_per_grade` x the grade.
    pub initiation_base: u16,
    pub initiation_per_grade: u16,
    /// Off that for each of a group, an ordeal and schooling, and for a submersion group.
    pub initiation_discount_percent: u8,
    /// Off that for a submersion task.
    pub submersion_task_percent: u8,
    pub initiation_schooling_nuyen: u32,
    /// Karma for the bond to a magical group, and to be free of it again.
    pub group_bond: u16,
    pub group_leave: u16,
    pub karma_carry_over_max: u16,
    /// Of an item of gear.
    pub gear_rating_max: u8,
    pub nuyen_per_karma: u32,
    /// Unspent nuyen kept after creation.
    pub nuyen_carry_over_max: u32,
    /// Free knowledge points per point of Intuition + Logic.
    pub knowledge_points_per_attribute: u16,
    pub native_languages: u8,
    /// Magic and Resonance at creation, before effects.
    pub magic_max: u8,
    /// Spells, preparations and rituals per point of Magic.
    pub spells_per_magic: u8,
    /// Karma for mastery qualities per free spell given up.
    pub spell_swap_karma: u16,
    /// Force of all bonded foci together per point of Magic.
    pub focus_force_per_magic: u8,
    pub focus_force_per_magic_in_play: u8,
    /// Complex forms per point of Resonance, free ones included.
    pub complex_forms_per_resonance: u8,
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
    /// Most Karma turned into nuyen.
    pub gear_karma_max: u8,
    /// Of the gear bought at creation.
    pub availability_max: u32,
    pub device_rating_max: u8,
    /// Whether initiation is allowed at creation.
    pub initiation: bool,
}

/// One row of the Priority Table.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct PriorityRow {
    pub sum_to_ten_cost: u8,
    pub attribute_points: u16,
    pub skill_points: u16,
    pub skill_group_points: u16,
    /// Nuyen per play level.
    pub resources: BTreeMap<Level, u32>,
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
    pub(crate) fn allows(&self, skill: &Skill) -> bool {
        self.category.is_none_or(|k| k == skill.category)
            && (self.groups.is_empty()
                || skill
                    .group
                    .as_ref()
                    .is_some_and(|g| self.groups.contains(g)))
    }
}
