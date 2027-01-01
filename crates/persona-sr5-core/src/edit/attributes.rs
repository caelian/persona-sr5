use super::*;

/// The rating an attribute starts from: the metatype's minimum, or the magic type's
/// start; `None` for one the character doesn't have.
pub fn attribute_start(rules: &Rules, c: &Character, attribute: Attribute) -> Option<u8> {
    if matches!(attribute, Attribute::Magic | Attribute::Resonance) {
        let (own, start) = c.magic_start(rules)?;
        return (own == attribute).then_some(start);
    }
    let metatype = rules.metatype(&c.metatype)?;
    Some(metatype.attributes.get(attribute)?.min)
}

/// The natural ratings an attribute can have, from `min`, its start, less what Essence
/// loss and magical groups took. In play it only gives back what the career's log bought.
pub fn attribute_range(
    rules: &Rules,
    c: &Character,
    attribute: Attribute,
    min: u8,
) -> RangeInclusive<u8> {
    let special = matches!(attribute, Attribute::Magic | Attribute::Resonance);
    let loss = if special { c.essence_loss(rules) } else { 0 };
    let max = c.attribute_max(rules, attribute).unwrap_or(min);
    let min = min.saturating_sub(loss.saturating_add(c.lost_to_groups(attribute)));
    let rating = c.natural(rules, attribute).max(min);
    let bought = |rating| Advance::Attribute { attribute, rating };
    c.career
        .as_ref()
        .map_or(min, |career| career.least(rating, bought))..=max
}

/// Sets a natural rating; new ranks take points while there are any, and first fill what
/// Essence loss eats beyond the start.
pub fn rate_attribute(rules: &Rules, c: &mut Character, attribute: Attribute, min: u8, rating: u8) {
    c.attributes.entry(attribute).or_insert(min);
    let pool = if NATURAL[..8].contains(&attribute) {
        "attribute points"
    } else {
        "special attribute points"
    };
    while c.natural(rules, attribute) < rating {
        *c.attributes.entry(attribute).or_default() += 1;
        c.spend_points(rules, pool, 1, |c| {
            *c.attribute_points.entry(attribute).or_default() += 1
        });
    }
    if c.natural(rules, attribute) > rating {
        let bought = rating + c.rating_loss(rules, attribute);
        set_attribute(c, attribute, min, bought);
    }
}

/// Sets how many ranks points pay for; the rating stays.
pub fn set_attribute_points(rules: &Rules, c: &mut Character, attribute: Attribute, points: u8) {
    let rating = c.natural(rules, attribute);
    set_or_remove(&mut c.attribute_points, attribute, points);
    c.set_natural(rules, attribute, rating);
}

/// Lowering a rating clamps its points; nothing else is adjusted.
fn set_attribute(character: &mut Character, attribute: Attribute, min: u8, rating: u8) {
    character.attributes.insert(attribute, rating);
    let points = character
        .attribute_points
        .get(&attribute)
        .copied()
        .unwrap_or(0);
    set_or_remove(
        &mut character.attribute_points,
        attribute,
        points.min(rating.saturating_sub(min)),
    );
}

/// The ranks of a natural attribute above the metatype's start.
pub(super) fn attribute_ranks(rules: &Rules, character: &Character, attribute: Attribute) -> u8 {
    let metatype = rules.metatype(&character.metatype);
    let range = metatype.and_then(|m| m.attributes.get(attribute));
    let rating = character.attributes.get(&attribute).copied().unwrap_or(0);
    range.map_or(0, |range| rating.saturating_sub(range.min))
}

/// The natural ratings start from the new metatype's minimums and keep their ranks, up
/// to its maximums.
pub fn set_metatype(rules: &Rules, character: &mut Character, id: String) {
    let Some(metatype) = rules.metatype(&id) else {
        return;
    };
    let ranks = NATURAL.map(|a| (a, attribute_ranks(rules, character, a)));
    character.metatype = id;
    for (attribute, ranks) in ranks {
        let Some(range) = metatype.attributes.get(attribute) else {
            continue;
        };
        if !character.attributes.contains_key(&attribute) {
            continue;
        }
        let max = character
            .attribute_max(rules, attribute)
            .unwrap_or(range.max);
        let rating = range.min.saturating_add(ranks).min(max);
        set_attribute(character, attribute, range.min, rating);
    }
}

#[cfg(test)]
mod tests;
