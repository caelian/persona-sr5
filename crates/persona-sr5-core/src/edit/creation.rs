use super::*;

/// One of the five priority columns.
pub type PriorityField = fn(&mut Priorities) -> &mut Priority;

pub fn creation_parts(creation: &mut Creation) -> (&mut Option<Level>, Option<&mut Priorities>) {
    match creation {
        Creation::PointBuy { level } => (level, None),
        Creation::Priority { level, priorities } | Creation::SumToTen { level, priorities } => {
            (level, Some(priorities))
        }
    }
}

/// A mundane human at the metatype minimums, by the profile's creation method; `None`
/// when the rules have no human.
pub fn new_character(rules: &Rules, profile: Option<Profile>) -> Option<Character> {
    let human = rules.metatype("metatype/human")?;
    let attributes = NATURAL
        .into_iter()
        .filter_map(|a| Some((a, human.attributes.get(a)?.min)))
        .collect();
    let mut character = Character {
        name: "New character".into(),
        looks: BTreeMap::new(),
        description: String::new(),
        background: String::new(),
        portrait: None,
        metatype: human.id.clone(),
        creation: Creation::Priority {
            level: None,
            priorities: Priorities {
                metatype: Priority::D,
                attributes: Priority::A,
                magic: Priority::E,
                skills: Priority::B,
                resources: Priority::C,
            },
        },
        rules: RuleChoices {
            profile,
            ..RuleChoices::default()
        },
        magic: None,
        career: None,
        attributes,
        attribute_points: BTreeMap::new(),
        skill_groups: BTreeMap::new(),
        skills: Vec::new(),
        knowledge: Vec::new(),
        contacts: Vec::new(),
        gear_karma: 0,
        gear: Vec::new(),
        lifestyles: Vec::new(),
        currencies: Vec::new(),
        main_hand: Side::Right,
        qualities: Vec::new(),
        shifted: false,
    };
    let method = character.rules.starting_method();
    set_method(rules, &mut character, method);
    Some(character)
}

/// An Ambidextrous for that hand is for the old one from then on.
pub fn set_main_hand(rules: &Rules, c: &mut Character, hand: Side) {
    let old = c.first_main_hand(rules);
    for pick in c.qualities.iter_mut().filter(|p| p.hand == Some(hand)) {
        pick.hand = Some(old);
    }
    c.main_hand = hand;
}

/// Priority and Sum to Ten keep level and letters between each other; leaving
/// point-buy picks the letters that cover the most Karma. Point-buy has no points,
/// so entering it drops attribute, skill and specialization points; ratings stay and
/// are paid in Karma, as groups where that is cheapest.
pub fn set_method(rules: &Rules, c: &mut Character, method: CreationMethod) {
    let (Creation::Priority { level, priorities } | Creation::SumToTen { level, priorities }) =
        c.creation
    else {
        if method != CreationMethod::PointBuy {
            c.convert_from_point_buy(rules, method == CreationMethod::SumToTen);
        }
        return;
    };
    refit(rules, c, |c| {
        c.creation = match method {
            CreationMethod::Priority => Creation::Priority { level, priorities },
            CreationMethod::SumToTen => Creation::SumToTen { level, priorities },
            CreationMethod::PointBuy => {
                c.split_groups(rules);
                c.attribute_points.clear();
                for pick in &mut c.skills {
                    pick.points = 0;
                    pick.specialization_points = 0;
                }
                if let Some(m) = &mut c.magic {
                    m.free_skills.clear();
                }
                Creation::PointBuy { level: None }
            }
        }
    });
    if method == CreationMethod::PointBuy {
        c.settle_groups(rules);
        c.pay_gear_with_karma(rules);
    }
}

/// The five letters in the order of the books' table.
pub const PRIORITY_FIELDS: [PriorityField; 5] = [
    |p| &mut p.metatype,
    |p| &mut p.attributes,
    |p| &mut p.magic,
    |p| &mut p.skills,
    |p| &mut p.resources,
];

/// The place in `PRIORITY_FIELDS` of the column that has the letter.
pub fn column_with(mut priorities: Priorities, letter: Priority) -> Option<usize> {
    PRIORITY_FIELDS
        .iter()
        .position(|letter_of| *letter_of(&mut priorities) == letter)
}

/// The Priority method uses each letter once, so the column that had the letter takes
/// the old one. A new magic letter brings a new magic option, whose free skills are
/// chosen anew.
pub fn set_priority(rules: &Rules, c: &mut Character, field: PriorityField, letter: Priority) {
    if matches!(c.creation, Creation::PointBuy { .. }) {
        return;
    }
    let swaps = matches!(c.creation, Creation::Priority { .. });
    refit(rules, c, |c| {
        let (_, Some(p)) = creation_parts(&mut c.creation) else {
            return;
        };
        let magic = p.magic;
        let old = *field(p);
        if swaps && let Some(other) = column_with(*p, letter) {
            *PRIORITY_FIELDS[other](p) = old;
        }
        *field(p) = letter;
        if p.magic != magic
            && let Some(m) = &mut c.magic
        {
            m.free_skills.clear();
        }
    });
}

#[cfg(test)]
mod tests;
