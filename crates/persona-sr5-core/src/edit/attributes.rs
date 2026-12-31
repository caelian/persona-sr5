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
mod tests {
    use super::*;

    #[test]
    fn new_ranks_take_free_points() {
        let (rules, mut c) = rules_and_human();
        c.attributes = NATURAL.map(|a| (a, 1)).into();
        let body = Attribute::Body;
        let points = |c: &Character, a| c.attribute_points.get(&a).copied().unwrap_or(0);
        // Point-buy has none.
        rate_attribute(&rules, &mut c, body, 1, 3);
        assert_eq!(points(&c, body), 0);
        // E gives 12 attribute points, D gives a human 3 special ones.
        c.creation = Creation::Priority {
            level: None,
            priorities: Priorities {
                metatype: Priority::D,
                attributes: Priority::E,
                magic: Priority::A,
                skills: Priority::B,
                resources: Priority::C,
            },
        };
        // Ranks already paid with Karma stay that way.
        rate_attribute(&rules, &mut c, body, 1, 4);
        assert_eq!(points(&c, body), 1);
        c.attribute_points.insert(Attribute::Agility, 9);
        rate_attribute(&rules, &mut c, Attribute::Logic, 1, 6);
        assert_eq!(points(&c, Attribute::Logic), 2);
        rate_attribute(&rules, &mut c, Attribute::Edge, 2, 6);
        assert_eq!(points(&c, Attribute::Edge), 3);
        // Karma ranks go first.
        rate_attribute(&rules, &mut c, Attribute::Logic, 1, 3);
        assert_eq!(points(&c, Attribute::Logic), 2);
        // A broken file's points don't overflow.
        c.attribute_points.insert(Attribute::Edge, u8::MAX);
        c.spend_points(&rules, "special attribute points", 1, |c| {
            *c.attribute_points.get_mut(&Attribute::Edge).unwrap() += 1
        });
        assert_eq!(points(&c, Attribute::Edge), u8::MAX);
    }

    #[test]
    fn magic_is_rated_with_its_essence_loss() {
        let (rules, mut c) = rules_and_human();
        c.magic = Some(Magic {
            kind: "magic-type/adept".into(),
            ..Magic::default()
        });
        let magic = Attribute::Magic;
        c.attributes.insert(magic, 1);
        // 2.5 Essence lost: 3 points, of which the start covers 1.
        let implants = "[[gear]]\nid = \"cyber/control-rig\"\nrating = 2\n\
            [[gear]]\nid = \"cyber/cybereyes\"\nrating = 4\n";
        let mut c = Character::from_toml(&(c.to_toml().unwrap() + implants)).unwrap();
        for rating in [3, 1, 0, 2] {
            rate_attribute(&rules, &mut c, magic, 1, rating);
            assert_eq!(c.natural(&rules, magic), rating);
            assert_eq!(c.attributes[&magic], rating + 1);
        }
        // Special points fill the rest of the hole before they add a rank.
        let mut c = c.clone();
        c.creation = Creation::Priority {
            level: None,
            priorities: Priorities {
                metatype: Priority::A,
                attributes: Priority::B,
                magic: Priority::D,
                skills: Priority::C,
                resources: Priority::E,
            },
        };
        let start = c.magic_start(&rules).unwrap().1;
        assert!(start < 3);
        c.attributes.insert(magic, start);
        c.attribute_points.clear();
        rate_attribute(&rules, &mut c, magic, start, 2);
        assert_eq!(c.natural(&rules, magic), 2);
        assert_eq!(c.attribute_points[&magic], 3 - start + 2);
        assert_eq!(c.attribute_karma(&rules, magic), 0);
        rate_attribute(&rules, &mut c, magic, start, 1);
        assert_eq!(c.natural(&rules, magic), 1);
        assert_eq!(c.attribute_points[&magic], 3 - start + 1);
    }

    #[test]
    fn a_new_metatype_moves_the_ratings_with_its_start() {
        let (rules, mut c) = rules_and_human();
        c.attributes = NATURAL.map(|a| (a, 3)).into();
        c.attributes.insert(Attribute::Logic, 6);
        c.attribute_points = [(Attribute::Logic, 5), (Attribute::Body, 2)].into();
        set_metatype(&rules, &mut c, "metatype/troll".into());
        let troll = rules.metatype("metatype/troll").unwrap();
        let range = |a| troll.attributes.get(a).unwrap();
        let logic = range(Attribute::Logic);
        assert!(logic.max < 6);
        assert_eq!(c.attributes[&Attribute::Logic], logic.max);
        assert_eq!(c.attribute_points[&Attribute::Logic], logic.max - logic.min);
        // The two ranks and their points stay.
        let body = range(Attribute::Body).min + 2;
        assert_eq!(c.attributes[&Attribute::Body], body);
        assert_eq!(c.attribute_points[&Attribute::Body], 2);
        // Back to human, only the rank above the troll's maximum is gone.
        let mut human = c.clone();
        set_metatype(&rules, &mut human, "metatype/human".into());
        assert_eq!(human.attributes[&Attribute::Body], 3);
        assert_eq!(human.attributes[&Attribute::Logic], 5);

        // Exceptional Attribute raises the maximum by one.
        c.attributes.insert(Attribute::Logic, 6);
        c.qualities.push(QualityPick {
            id: "quality/exceptional-attribute".into(),
            attribute: Some(Attribute::Logic),
            ..Default::default()
        });
        set_metatype(&rules, &mut c, "metatype/troll".into());
        assert_eq!(c.attributes[&Attribute::Logic], logic.max + 1);
    }
}
