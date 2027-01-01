use persona_sr5_core::character::{
    CategoryLevel, EntertainmentPick, LifestylePick, PERMANENT_MONTHS, lifestyle_option,
};

use super::*;

/// The edits of lifestyles.
pub fn make(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    match edit {
        Edit::AddLifestyle { id } => {
            checked(rules, c, |c| {
                c.lifestyles.push(LifestylePick::new(id.clone()))
            })?;
        }
        Edit::SetLifestyle { lifestyle, .. } => set(rules, c, *lifestyle, edit)?,
        Edit::SetPrimaryLifestyle { lifestyle } => {
            home(c, *lifestyle)?;
            edit::set_primary_lifestyle(c, *lifestyle);
        }
        Edit::RemoveLifestyle { lifestyle, .. } => {
            home(c, *lifestyle)?;
            c.lifestyles.remove(*lifestyle);
        }
        Edit::RaiseLifestyle {
            lifestyle,
            category,
            levels,
        } => {
            let pick = home(c, *lifestyle)?;
            let raised = pick.raised.get(category).copied().unwrap_or(0);
            let CategoryLevel { level, max } = pick.level(rules, *category);
            let room = u8::try_from(i16::from(raised) + max - level).unwrap_or(0);
            within("the levels", *levels, 0..=room)?;
            checked(rules, c, |c| {
                edit::set_raised(&mut c.lifestyles[*lifestyle], *category, *levels)
            })?;
        }
        Edit::AddLifestyleOption {
            lifestyle,
            entertainment: asset,
            id,
        } => {
            let pick = home(c, *lifestyle)?;
            let on = asset.map(|n| entertainment(pick, n)).transpose()?;
            let option = lifestyle_option(rules, id);
            let option = option.ok_or_else(|| format!("no `{id}` in lifestyle-options"))?;
            if let Some(problem) = c.option_problem(rules, pick, on, option) {
                return Err(format!("lifestyle option `{id}` {problem}"));
            }
            checked(rules, c, |c| {
                options(&mut c.lifestyles[*lifestyle], *asset).push(id.clone())
            })?;
        }
        Edit::RemoveLifestyleOption {
            lifestyle,
            entertainment: asset,
            id,
            ..
        } => {
            let pick = home(c, *lifestyle)?;
            asset.map(|n| entertainment(pick, n)).transpose()?;
            let options = options(&mut c.lifestyles[*lifestyle], *asset);
            let place = options.iter().position(|o| o == id);
            options.remove(place.ok_or_else(|| format!("it has no lifestyle option `{id}`"))?);
        }
        Edit::AddEntertainment {
            lifestyle,
            id,
            detail,
        } => {
            let pick = home(c, *lifestyle)?;
            let listed = rules.entertainments.iter().find(|e| e.id == *id);
            let listed = listed.ok_or_else(|| format!("no `{id}` in entertainments"))?;
            if let Some(problem) = c.entertainment_problem(rules, pick, listed) {
                return Err(format!("entertainment `{id}` {problem}"));
            }
            let detail = detail.clone().unwrap_or_default();
            if listed.named == detail.trim().is_empty() {
                let takes = if listed.named { "needs a" } else { "takes no" };
                return Err(format!("entertainment `{id}` {takes} `detail`"));
            }
            let new = EntertainmentPick {
                detail,
                ..edit::new_entertainment(rules, c, pick, listed)
            };
            checked(rules, c, |c| {
                c.lifestyles[*lifestyle].entertainments.push(new)
            })?;
        }
        Edit::SetEntertainment {
            lifestyle,
            entertainment: place,
            points,
            without_points,
        } => {
            let pick = home(c, *lifestyle)?;
            let mut new = entertainment(pick, *place)?.clone();
            let listed = new.entertainment(rules).ok_or("it is not in the rules")?;
            if let Some(points) = *points {
                let max = listed.max_points.unwrap_or(listed.points);
                within("the points", points, listed.points..=max)?;
                new.points = Some(points).filter(|n| *n > listed.points);
            }
            if let Some(without) = *without_points {
                if without && !c.buys_without_points(rules, pick, listed) {
                    return Err("it can't be bought without points there".into());
                }
                new.without_points = without;
            }
            c.lifestyles[*lifestyle].entertainments[*place] = new;
        }
        Edit::RemoveEntertainment {
            lifestyle,
            entertainment: place,
            ..
        } => {
            entertainment(home(c, *lifestyle)?, *place)?;
            c.lifestyles[*lifestyle].entertainments.remove(*place);
        }
        _ => unreachable!("only called for the edits of lifestyles"),
    }
    Ok(())
}

fn home(c: &Character, place: usize) -> Result<&LifestylePick, String> {
    at(&c.lifestyles, place, "lifestyle")
}

fn entertainment(pick: &LifestylePick, place: usize) -> Result<&EntertainmentPick, String> {
    at(&pick.entertainments, place, "entertainment")
}

/// The options of the home, or of the asset at a place in it.
fn options(pick: &mut LifestylePick, asset: Option<usize>) -> &mut Vec<String> {
    match asset {
        Some(n) => &mut pick.entertainments[n].options,
        None => &mut pick.options,
    }
}

fn set(rules: &Rules, c: &mut Character, place: usize, edit: &Edit) -> Result<(), String> {
    let Edit::SetLifestyle {
        id,
        name,
        months,
        permanent,
        people,
        rolled,
        ..
    } = edit
    else {
        unreachable!("only called for its own edit")
    };
    home(c, place)?;
    if let Some(id) = id {
        known(rules, Category::Lifestyles, id)?;
        checked(rules, c, |c| {
            edit::set_lifestyle(rules, c, place, id.clone())
        })?;
    }
    if months.is_some_and(|n| n >= PERMANENT_MONTHS) {
        return Err(format!("{PERMANENT_MONTHS} months make it `permanent`"));
    }
    let listed = home(c, place)?.lifestyle(rules);
    if rolled.is_some() && !listed.is_some_and(|l| l.rolls_points) {
        return Err("the lifestyle rolls no points".into());
    }
    checked(rules, c, |c| {
        let pick = &mut c.lifestyles[place];
        pick.name = name.clone().unwrap_or(std::mem::take(&mut pick.name));
        pick.months = months.unwrap_or(pick.months);
        pick.permanent = permanent.unwrap_or(pick.permanent);
        pick.people = people.unwrap_or(pick.people);
        pick.rolled = rolled.unwrap_or(pick.rolled);
    })
}
