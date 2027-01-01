use super::*;

/// The edits of buying, changing and removing gear.
pub fn make(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    match edit {
        Edit::SetGearKarma { karma } => {
            within("the Karma", *karma, 0..=c.gear_karma_max(rules))?;
            c.gear_karma = *karma;
        }
        Edit::BuyGear { pick, into, .. } => buy_gear(rules, c, pick, into)?,
        Edit::SetFocusPower { place, power, .. } => {
            let gear = gear_at(c, place)?.gear(rules);
            if !gear.is_some_and(holds_power) {
                return Err("the item holds no power".into());
            }
            known(rules, Category::AdeptPowers, &power.id)?;
            is_listed(power.unknown_detail(rules))?;
            gear::edit_at(c, place, |p| gear::set_power(rules, p, power.clone()));
        }
        Edit::SetGearRating { place, rating, .. } => {
            let pick = gear_at(c, place)?;
            if pick.factory {
                return Err("its rating is the one it is sold with".into());
            }
            let gear = pick.gear(rules);
            if gear.is_some_and(holds_power) {
                return Err("its Force follows from its power, use set-focus-power".into());
            }
            let [min, max] = gear
                .and_then(|g| g.ratings)
                .ok_or("the item has no rating")?;
            within("the rating", *rating, min..=max)?;
            gear::edit_at(c, place, |p| gear::set_rating(rules, p, *rating));
        }
        Edit::SetGearQuantity {
            place, quantity, ..
        } => {
            set_quantity(rules, c, place, *quantity)?;
        }
        Edit::SetGearPrice { place, price } => set_price(rules, c, place, *price)?,
        Edit::SetGrade { place, grade, .. } => {
            gear_at(c, place)?;
            checked(rules, c, |c| gear::edit_at(c, place, |p| p.grade = *grade))?;
        }
        Edit::SetGearPurpose { .. } => set_purpose(rules, c, edit)?,
        Edit::CustomizeLimb {
            place,
            strength,
            agility,
            side,
            ..
        } => {
            let gear = gear_at(c, place)?.gear(rules);
            let limb = gear.and_then(|g| g.limb);
            let limb = limb.ok_or("the item is no cyberlimb")?;
            if let Some(side) = *side {
                if !limb.place.is_sided() {
                    return Err("only arms and legs have a side".into());
                }
                if !c.sides(rules, limb.place).contains(&side) {
                    let place = limb.place.name();
                    return Err(format!("the character has no {} {place}", side.name()));
                }
                gear::set_side(rules, c, place[0], side);
            }
            for (attribute, value) in [
                (Attribute::Strength, strength),
                (Attribute::Agility, agility),
            ] {
                if let Some(value) = *value {
                    let range = gear::limb_range(rules, c, attribute);
                    within(&format!("{attribute:?}"), value, range)?;
                    gear::edit_at(c, place, |p| gear::customize_limb(p, attribute, value));
                }
            }
        }
        Edit::NameGear { place, detail } => {
            let pick = gear_at(c, place)?;
            let exotic = pick.gear(rules).and_then(|g| g.exotic_skill(rules));
            if let Some(skill) = exotic {
                if !c
                    .skill_details(rules, skill)
                    .contains(&Some(detail.clone()))
                {
                    return Err(format!("the character has no `{}` for that", skill.id));
                }
            } else if !pick.names_detail(rules) {
                return Err("the item takes no detail".into());
            }
            if detail.stored().trim().is_empty() {
                return Err("the detail is empty".into());
            }
            gear::edit_at(c, place, |p| p.detail = Some(detail.clone()));
            is_listed(gear_at(c, place)?.unknown_detail(rules))?;
        }
        Edit::ModifyWeapon {
            place,
            modifications,
        } => {
            gear_at(c, place)?;
            let stopped = gear::modifications_stopped_by(rules, c, place, modifications);
            if let Some(why) = stopped.filter(|_| !modifications.is_empty()) {
                return Err(why);
            }
            gear::set_modifications(c, place, modifications.clone());
        }
        Edit::RemoveGear { place, .. } => {
            if gear_at(c, place)?.factory {
                return Err("it is sold with what it is in, or comes with a quality".into());
            }
            gear::remove(c, place);
        }
        _ => unreachable!("only called for the edits of buying, changing and removing gear"),
    }
    Ok(())
}

fn buy_gear(
    rules: &Rules,
    c: &mut Character,
    pick: &GearPick,
    into: &gear::Place,
) -> Result<(), String> {
    let gear = pick.gear(rules);
    let gear = gear.ok_or_else(|| format!("no `{}` in gear", pick.id))?;
    is_listed(pick.unknown_detail(rules))?;
    if pick.side.is_none() && gear.limb.is_some_and(|l| l.place.is_sided()) {
        return Err(format!("gear `{}` needs a side", pick.id));
    }
    if pick.class.is_none() && !gear.classes.is_empty() {
        return Err(format!("gear `{}` needs a class", pick.id));
    }
    let host = gear::pick_at(&c.gear, into).and_then(|p| p.gear(rules));
    let missing = match gear.choice {
        _ if pick.model.is_none() && gear::asks_model(gear, host) => Some("a `model`"),
        Some(GearChoice::SpellCategory) if pick.spells.is_none() => Some("`spells`"),
        Some(GearChoice::Spirit) if pick.spirit.is_none() => Some("a `spirit`"),
        Some(GearChoice::Power) if pick.power.is_none() => Some("a `power`"),
        _ => None,
    };
    if let Some(missing) = missing {
        return Err(format!("gear `{}` needs {missing}", pick.id));
    }
    let mut pick = pick.clone();
    if let Some(host) = gear::pick_at(&c.gear, into)
        && pick.model.is_none()
    {
        pick.model = gear::new_part(rules, gear, host).model;
    }
    if let Some(model) = &pick.model {
        let model = rules.gear.iter().find(|g| g.id == *model);
        if !model.is_some_and(|m| gear.allows_model(m)) {
            return Err(format!("gear `{}` is not made for that `model`", pick.id));
        }
    }
    if let Some(power) = pick.power.clone().filter(|_| holds_power(gear)) {
        known(rules, Category::AdeptPowers, &power.id)?;
        gear::set_power(rules, &mut pick, power);
    }
    let misfit = if into.is_empty() {
        gear::barred(rules, c, &pick)
    } else {
        gear_at(c, into)?;
        gear::misfit(rules, c, into, gear, pick.rating)
    };
    if let Some(misfit) = misfit {
        return Err(format!("gear `{}`: {misfit}", pick.id));
    }
    gear::buy(rules, c, into, pick);
    Ok(())
}

fn holds_power(gear: &Gear) -> bool {
    gear.choice == Some(GearChoice::Power)
}

fn set_quantity(
    rules: &Rules,
    c: &mut Character,
    place: &gear::Place,
    quantity: u8,
) -> Result<(), String> {
    let pick = gear_at(c, place)?;
    if quantity > 1 && !gear::takes_quantity(rules, pick, host_of(c, place)) {
        return Err("the item can only be a single one".into());
    }
    checked(rules, c, |c| {
        gear::edit_at(c, place, |p| p.quantity = quantity)
    })
}

fn set_price(
    rules: &Rules,
    c: &mut Character,
    place: &gear::Place,
    price: u32,
) -> Result<(), String> {
    let pick = gear_at(c, place)?;
    let gear = pick.gear(rules);
    let range = gear.and_then(|g| Some(g.cost_at(pick.rating)..=g.max_cost?));
    let range = range.ok_or("the price of the item is fixed")?;
    if !range.contains(&price) {
        let (min, max) = range.into_inner();
        return Err(format!("the price must be from {min} to {max}"));
    }
    gear::set_price(rules, c, place, price);
    Ok(())
}

fn set_purpose(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    let Edit::SetGearPurpose {
        place,
        class,
        spells,
        spirit,
        model,
    } = edit
    else {
        unreachable!("only called for its own edit")
    };
    let pick = gear_at(c, place)?;
    let host = host_of(c, place).and_then(|h| h.gear(rules));
    let asks = pick.gear(rules).is_some_and(|g| gear::asks_model(g, host));
    if model.is_some() && (pick.factory || !asks) {
        return Err("the item takes no model there".into());
    }
    checked(rules, c, |c| {
        gear::edit_at(c, place, |p| {
            p.class = class.or(p.class);
            p.spells = spells.or(p.spells);
            p.spirit = spirit.clone().or(p.spirit.take());
            p.model = model.clone().or(p.model.take());
        })
    })
}
