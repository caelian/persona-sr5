use super::*;

pub fn set_quantity(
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

pub fn set_price(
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

pub fn set_purpose(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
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
