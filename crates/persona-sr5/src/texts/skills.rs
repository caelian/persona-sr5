use persona_sr5_core::character::{Character, DicePool, KnowledgePick, Picked};
use persona_sr5_core::names::{attribute_name, picked_name, skill_label};
use persona_sr5_core::rules::{Attribute, Category, Rules, Skill, SkillId};

/// A skill the character can roll, untrained ones included.
pub(crate) struct SkillPool<'a> {
    pub(crate) skill: &'a Skill,
    pub(crate) detail: Option<Picked>,
    pub(crate) name: String,
    pub(crate) pool: DicePool<'a>,
    pub(crate) trained: bool,
}

pub(crate) fn skill_pools<'a>(
    rules: &'a Rules,
    character: &'a Character,
) -> impl Iterator<Item = SkillPool<'a>> {
    rules.skills.iter().flat_map(move |skill| {
        let details = character.skill_details(rules, skill).into_iter();
        details.filter_map(move |detail| {
            let pool = character.dice_pool(rules, &skill.id, detail.as_ref())?;
            Some(SkillPool {
                skill,
                name: skill_label(rules, &skill.id, detail.as_ref()),
                pool,
                trained: is_trained(rules, character, &skill.id, detail.as_ref()),
                detail,
            })
        })
    })
}

/// Whether the skill is learned or comes from an activesoft.
pub(crate) fn is_trained(
    rules: &Rules,
    character: &Character,
    id: &SkillId,
    detail: Option<&Picked>,
) -> bool {
    let pool = || character.dice_pool(rules, id, detail);
    character.skill_rating(rules, id, detail) > 0 || pool().is_some_and(|p| p.skillsoft().is_some())
}

/// The linked attribute's usual abbreviation, e.g. AGI.
pub(crate) fn abbreviation(attribute: Attribute) -> String {
    match attribute {
        // Not the start of "Stärke".
        Attribute::Strength => "STR".to_owned(),
        other => {
            let name = attribute_name(other).chars();
            name.take(3).collect::<String>().to_uppercase()
        }
    }
}

/// The skill's name, in the language in use if it is a listed one.
pub(crate) fn skill_name(rules: &Rules, k: &KnowledgePick) -> String {
    picked_name(rules, Category::KnowledgeSkills, &k.name)
}
