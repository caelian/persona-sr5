use persona_sr5_core::character::{Initiation, MYSTIC_ADEPT, Magic, MagicalGroup};
use persona_sr5_core::rules::{Drake, Technique};

use super::*;

pub fn of(c: &mut Character) -> Result<&mut Magic, String> {
    c.magic
        .as_mut()
        .ok_or("the character has no magic type".into())
}

pub fn add_free_skill(rules: &Rules, c: &mut Character, id: &str) -> Result<(), String> {
    known(rules, "skills", id)?;
    if !c.free_skill_allowed(rules, id) {
        return Err(format!("`{id}` can't be a free skill, or not one more"));
    }
    let choice = c.magic_option(rules).and_then(|o| o.free_skills.as_ref());
    let free = choice.map_or(0, |choice| choice.rating);
    let rating = free.max(c.skill_rating(rules, id, None));
    edit::add_free_skill(c, id.to_owned(), rating, free);
    Ok(())
}

pub fn learn<T: Clone + PartialEq>(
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

pub fn learn_ritual(rules: &Rules, c: &mut Character, pick: &RitualPick) -> Result<(), String> {
    let id = &pick.id;
    let ritual = rules.rituals.iter().find(|r| r.id == *id);
    let ritual = ritual.ok_or_else(|| format!("no `{id}` in rituals"))?;
    if !c.may_learn_ritual(rules, ritual) {
        return Err(format!("the character can't learn `{id}`"));
    }
    learn(rules, c, |m| &mut m.rituals, pick)
}

/// An enchantment or an enhancement.
pub fn learn_technique(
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

pub fn forget<T: PartialEq>(
    c: &mut Character,
    list: fn(&mut Magic) -> &mut Vec<T>,
    pick: &T,
) -> Result<(), String> {
    let learned = list(of(c)?);
    let place = learned.iter().position(|p| p == pick);
    learned.remove(place.ok_or("the character has none like that")?);
    Ok(())
}

pub fn edit_sprites(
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

pub fn set_swapped_spells(rules: &Rules, c: &mut Character, spells: u8) -> Result<(), String> {
    let free = c.magic_option(rules).map_or(0, |o| o.spells);
    let free = u8::try_from(free).unwrap_or(u8::MAX);
    within("the swapped spells", spells, 0..=free)?;
    of(c)?.swapped_spells = spells;
    Ok(())
}

pub fn set_power_points(rules: &Rules, c: &mut Character, points: u8) -> Result<(), String> {
    if points > 0 && of(c)?.kind != MYSTIC_ADEPT {
        return Err("only a mystic adept buys Power Points".into());
    }
    within("the points", points, c.bought_points_range(rules))?;
    of(c)?.power_points = Some(points).filter(|n| *n > 0);
    Ok(())
}

pub fn initiate(rules: &Rules, c: &mut Character, initiation: Initiation) -> Result<(), String> {
    if let Some(problem) = c.initiation_problem(rules) {
        return Err(problem.into());
    }
    let is_echo = initiation.category() == "echoes";
    check_discount(c, initiation.group && !is_echo)?;
    let id = &initiation.metamagic;
    let metamagic = initiation.metamagic(rules);
    let metamagic = metamagic.ok_or_else(|| format!("no `{id}` in metamagics or echoes"))?;
    if !c.may_learn_metamagic(rules, metamagic) {
        return Err(format!("the character can't learn `{id}`, or not again"));
    }
    checked(rules, c, |c| edit::initiate(c, initiation))
}

/// Refuses the discount for a group to who never was in one.
pub fn check_discount(c: &Character, group: bool) -> Result<(), String> {
    match group && !c.had_magical_group() {
        true => Err("no magical group to initiate with; `join-group` first".into()),
        false => Ok(()),
    }
}

pub fn join_group(rules: &Rules, c: &mut Character, group: &MagicalGroup) -> Result<(), String> {
    if let Some(problem) = c.magical_group_problem(rules, &group.name, None) {
        return Err(problem.into());
    }
    edit::check_dues(rules, c, group)?;
    edit::join_group(c, group.clone());
    Ok(())
}

pub fn join_society(rules: &Rules, c: &mut Character, id: &str) -> Result<(), String> {
    let society = rules.magical_societies.iter().find(|s| s.id == id);
    let society = society.ok_or_else(|| format!("no `{id}` in magical-societies"))?;
    if !edit::allowed(rules, c, "magical-societies", id) {
        return Err(format!("the character's books don't allow `{id}`"));
    }
    join_group(rules, c, &MagicalGroup::of_society(rules, society))
}

/// The grades to change or take back, if there are any.
pub fn initiation_range(rules: &Rules, c: &Character) -> Result<RangeInclusive<u8>, String> {
    let range = edit::initiation_range(rules, c);
    if range.is_empty() {
        return Err(
            "no grade of initiation or submersion, or only those from creation, which stay".into(),
        );
    }
    Ok(range)
}

pub fn set_power(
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

pub fn edit_mentor(
    rules: &Rules,
    c: &mut Character,
    change: impl FnOnce(&mut QualityPick),
) -> Result<(), String> {
    let quality = mentor_quality(rules, c).ok_or("the character has no mentor")?;
    checked(rules, c, |c| edit::edit_pick(c, &quality, change))
}

pub fn edit_drake(
    rules: &Rules,
    c: &mut Character,
    change: impl FnOnce(&mut QualityPick, &Drake),
) -> Result<(), String> {
    let (pick, drake) = c.drake(rules).ok_or("the character is no drake")?;
    let quality = pick.id.clone();
    checked(rules, c, |c| {
        edit::edit_pick(c, &quality, |pick| change(pick, drake))
    })
}
