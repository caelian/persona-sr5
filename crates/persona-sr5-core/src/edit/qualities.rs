use super::*;

/// Whether the pick can't be listed beside the others; `i` is its own place.
pub fn clashes(
    c: &Character,
    i: Option<usize>,
    pick: &QualityPick,
    repeatable: Repeatable,
) -> bool {
    let mut others = c.qualities.iter().enumerate();
    others.any(|(j, other)| Some(j) != i && other.clashes(pick, repeatable))
}

/// Changes the pick at `i`, unless that makes it the same as another.
pub fn edit_at(
    c: &mut Character,
    i: usize,
    repeatable: Repeatable,
    change: impl FnOnce(&mut QualityPick),
) {
    let Some(mut pick) = c.qualities.get(i).cloned() else {
        return;
    };
    change(&mut pick);
    if !clashes(c, Some(i), &pick, repeatable) {
        c.qualities[i] = pick;
    }
}

/// The pick at another rating, without the choices of the levels it loses.
pub fn at_rating(rules: &Rules, pick: &QualityPick, rating: u8) -> QualityPick {
    let mut pick = pick.clone();
    let quality = rules.qualities.iter().find(|q| q.id == pick.id);
    let choices = quality.and_then(|q| q.choices.as_ref());
    if choices.is_some_and(|c| matches!(c.count, ChoiceCount::PerLevel)) {
        pick.choices.truncate(rating.into());
    }
    pick.rating = Some(rating);
    pick
}

/// Removes the pick at `i` and what the Magic or Creation tab drops along with it.
pub fn remove(rules: &Rules, c: &mut Character, i: usize) {
    let Some(pick) = c.qualities.get(i) else {
        return;
    };
    if is_way(rules, pick) {
        set_way(rules, c, None);
    } else if pick.id == MENTOR_SPIRIT {
        set_mentor(rules, c, MENTOR_SPIRIT, None);
    } else if is_dracomorphosis(rules, &pick.id) {
        set_dracomorphosis(rules, c, None);
    } else {
        for given in gear_with(rules, pick) {
            if let Some(i) = c.gear.iter().position(|p| p.is_given(given)) {
                c.gear.remove(i);
            }
        }
        c.qualities.remove(i);
    }
}

/// Adds the pick, with the gear that comes with it.
pub fn add(rules: &Rules, c: &mut Character, pick: QualityPick, repeatable: Repeatable) {
    if !clashes(c, None, &pick, repeatable) {
        c.gear.extend(gear_with(rules, &pick).iter().cloned());
        c.qualities.push(pick);
    }
}

fn gear_with<'a>(rules: &'a Rules, pick: &QualityPick) -> &'a [GearPick] {
    let quality = rules.qualities.iter().find(|q| q.id == pick.id);
    quality.map_or(&[], |q| &q.gear)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_level_loses_its_choice() {
        let (rules, _) = rules_and_human();
        let pick = QualityPick {
            id: "quality/illusionist".into(),
            rating: Some(2),
            choices: vec!["mana".into(), "physical".into()],
            ..Default::default()
        };
        assert_eq!(at_rating(&rules, &pick, 1).choices, ["mana"]);
        assert_eq!(at_rating(&rules, &pick, 3).choices, pick.choices);
    }

    #[test]
    fn remove_cleans_up() {
        let (rules, mut c) = rules_and_human();
        set_magic_type(&rules, &mut c, Some(ADEPT.into()));
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("mentor/shark".into()));
        c.magic.as_mut().unwrap().powers = vec![PowerPick {
            id: "adept-power/killing-hands".into(),
            mentor: true,
            ..Default::default()
        }];
        remove(&rules, &mut c, 0);
        assert!(c.qualities.is_empty());
        assert!(c.magic.unwrap().powers.is_empty());
    }
}
