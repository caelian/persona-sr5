use persona_sr5_core::character::{MYSTIC_ADEPT, Magic};
use persona_sr5_core::rules::Technique;

use super::*;

/// The edits of magic and Resonance.
pub fn make(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    match edit {
        Edit::SetMagicType { id } => {
            if let Some(id) = id {
                known(rules, Category::MagicTypes, id)?;
            }
            edit::set_magic_type(rules, c, id.clone());
        }
        Edit::SetAspect { id } => {
            let kind = c.magic.as_ref().map(|m| &m.kind);
            let kind = rules.magic_types.iter().find(|t| Some(&t.id) == kind);
            if !kind.is_some_and(|t| t.aspects.contains(id)) {
                return Err(format!("the magic type has no aspect `{id}`"));
            }
            edit::set_aspect(rules, c, id.clone());
        }
        Edit::SetTradition { id } => {
            if let Some(id) = id {
                known(rules, Category::Traditions, id)?;
            }
            of(c)?;
            edit::set_tradition(rules, c, id.clone());
        }
        Edit::AddFreeSkill { id } => add_free_skill(rules, c, id)?,
        Edit::RemoveFreeSkill { id } => forget(c, |m| &mut m.free_skills, id)?,
        Edit::LearnSpell { pick } => learn(rules, c, |m| &mut m.spells, pick)?,
        Edit::ForgetSpell { pick } => forget(c, |m| &mut m.spells, pick)?,
        Edit::LearnPreparation { pick } => learn(rules, c, |m| &mut m.preparations, pick)?,
        Edit::ForgetPreparation { pick } => forget(c, |m| &mut m.preparations, pick)?,
        Edit::LearnRitual { pick } => learn_ritual(rules, c, pick)?,
        Edit::ForgetRitual { pick } => forget(c, |m| &mut m.rituals, pick)?,
        Edit::LearnEnchantment { id } => {
            learn_technique(rules, c, &rules.enchantments, |m| &mut m.enchantments, id)?
        }
        Edit::ForgetEnchantment { id } => forget(c, |m| &mut m.enchantments, id)?,
        Edit::LearnEnhancement { id } => {
            learn_technique(rules, c, &rules.enhancements, |m| &mut m.enhancements, id)?
        }
        Edit::ForgetEnhancement { id } => forget(c, |m| &mut m.enhancements, id)?,
        Edit::LearnComplexForm { pick } => learn(rules, c, |m| &mut m.complex_forms, pick)?,
        Edit::ForgetComplexForm { pick } => forget(c, |m| &mut m.complex_forms, pick)?,
        Edit::RegisterSprite { pick } => {
            edit_sprites(rules, c, |sprites| sprites.push(pick.clone()))?;
        }
        Edit::SetSpriteTasks { sprite, tasks } => {
            at(&of(c)?.sprites, *sprite, "sprite")?;
            edit_sprites(rules, c, |sprites| sprites[*sprite].tasks = *tasks)?;
        }
        Edit::RemoveSprite { sprite } => {
            let sprites = &mut of(c)?.sprites;
            at(sprites, *sprite, "sprite")?;
            sprites.remove(*sprite);
        }
        Edit::SetSwappedSpells { spells } => set_swapped_spells(rules, c, *spells)?,
        Edit::SetPowerPoints { points } => set_power_points(rules, c, *points)?,
        Edit::AddPower { pick } => {
            of(c)?;
            let power = pick.power(rules);
            let power = power.ok_or_else(|| format!("no `{}` in adept-powers", pick.id))?;
            is_listed(pick.unknown_detail(rules))?;
            let per_level = power.per_level.is_some();
            let listed = c.magic.iter().flat_map(|m| &m.powers).count();
            edit::add_power(rules, c, pick.clone(), per_level);
            if c.magic.iter().flat_map(|m| &m.powers).count() == listed {
                return Err(format!("power `{}` is listed already", pick.id));
            }
        }
        Edit::SetPower { power, level, way } => set_power(rules, c, *power, *level, *way)?,
        Edit::RemovePower { power } => {
            let powers = &mut of(c)?.powers;
            at(powers, *power, "power")?;
            powers.remove(*power);
        }
        _ => unreachable!("only called for the edits of magic and Resonance"),
    }
    Ok(())
}

pub fn of(c: &mut Character) -> Result<&mut Magic, String> {
    c.magic
        .as_mut()
        .ok_or("the character has no magic type".into())
}

fn add_free_skill(rules: &Rules, c: &mut Character, id: &SkillId) -> Result<(), String> {
    known(rules, Category::Skills, id)?;
    if !c.free_skill_allowed(rules, id) {
        return Err(format!("`{id}` can't be a free skill, or not one more"));
    }
    let choice = c.magic_option(rules).and_then(|o| o.free_skills.as_ref());
    let free = choice.map_or(0, |choice| choice.rating);
    let rating = free.max(c.skill_rating(rules, id, None));
    edit::add_free_skill(c, id.clone(), rating, free);
    Ok(())
}

fn learn<T: Clone + PartialEq>(
    rules: &Rules,
    c: &mut Character,
    list: fn(&mut Magic) -> &mut Vec<T>,
    pick: &T,
) -> Result<(), String> {
    if list(of(c)?).contains(pick) {
        return Err("the character has learned that already".into());
    }
    checked(rules, c, |c| edit::learn(c, list, pick.clone()))
}

fn learn_ritual(rules: &Rules, c: &mut Character, pick: &RitualPick) -> Result<(), String> {
    let id = &pick.id;
    let ritual = rules.rituals.iter().find(|r| r.id == *id);
    let ritual = ritual.ok_or_else(|| format!("no `{id}` in rituals"))?;
    if !c.may_learn_ritual(rules, ritual) {
        return Err(format!("the character can't learn `{id}`"));
    }
    learn(rules, c, |m| &mut m.rituals, pick)
}

/// An enchantment or an enhancement.
fn learn_technique(
    rules: &Rules,
    c: &mut Character,
    all: &[Technique],
    list: fn(&mut Magic) -> &mut Vec<String>,
    id: &String,
) -> Result<(), String> {
    let technique = all.iter().find(|t| t.id == *id);
    let technique = technique.ok_or_else(|| format!("no `{id}` in the rules"))?;
    if !c.meets_requires(rules, Some(&technique.requires)) {
        return Err(format!("the character can't learn `{id}`"));
    }
    learn(rules, c, list, id)
}

fn forget<T: PartialEq>(
    c: &mut Character,
    list: fn(&mut Magic) -> &mut Vec<T>,
    pick: &T,
) -> Result<(), String> {
    let learned = list(of(c)?);
    let place = learned.iter().position(|p| p == pick);
    learned.remove(place.ok_or("the character has none like that")?);
    Ok(())
}

fn edit_sprites(
    rules: &Rules,
    c: &mut Character,
    change: impl FnOnce(&mut Vec<SpritePick>),
) -> Result<(), String> {
    of(c)?;
    checked(rules, c, |c| {
        if let Some(m) = &mut c.magic {
            change(&mut m.sprites);
        }
    })
}

fn set_swapped_spells(rules: &Rules, c: &mut Character, spells: u8) -> Result<(), String> {
    let free = c.magic_option(rules).map_or(0, |o| o.spells);
    let free = u8::try_from(free).unwrap_or(u8::MAX);
    within("the swapped spells", spells, 0..=free)?;
    of(c)?.swapped_spells = spells;
    Ok(())
}

fn set_power_points(rules: &Rules, c: &mut Character, points: u8) -> Result<(), String> {
    if points > 0 && of(c)?.kind != MYSTIC_ADEPT {
        return Err("only a mystic adept buys Power Points".into());
    }
    within("the points", points, c.bought_points_range(rules))?;
    of(c)?.power_points = Some(points).filter(|n| *n > 0);
    Ok(())
}

fn set_power(
    rules: &Rules,
    c: &mut Character,
    place: usize,
    level: Option<u8>,
    way: Option<bool>,
) -> Result<(), String> {
    let powers = &of(c)?.powers;
    let mut pick = at(powers, place, "power")?.clone();
    let others = powers.iter().enumerate().filter(|(i, _)| *i != place);
    let discounted = others.filter(|(_, p)| p.way).count();
    if let Some(level) = level {
        if pick.mentor {
            return Err("its level comes from the mentor or tradition".into());
        }
        if pick.level.is_none() {
            return Err("the power has no levels".into());
        }
        within("the level", level, 1..=c.power_level_max(rules, &pick))?;
        pick.level = Some(level);
    }
    if let Some(way) = way {
        if way && discounted >= c.way_discount_max(rules) {
            return Err("the Way halves the cost of no more powers".into());
        }
        pick.way = way;
    }
    checked(rules, c, |c| {
        if let Some(m) = &mut c.magic {
            m.powers[place] = pick;
        }
    })
}
