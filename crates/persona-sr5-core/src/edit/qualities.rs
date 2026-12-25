use super::*;

/// Whether the pick can't be listed beside the others; `i` is its own place.
pub fn clashes(c: &Character, i: Option<usize>, pick: &QualityPick, repeatable: bool) -> bool {
    let mut others = c.qualities.iter().enumerate();
    others.any(|(j, other)| Some(j) != i && other.clashes(pick, repeatable))
}

/// Changes the pick at `i`, unless that makes it the same as another.
pub fn edit_at(
    c: &mut Character,
    i: usize,
    repeatable: bool,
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
        c.qualities.remove(i);
    }
}

pub fn add(c: &mut Character, pick: QualityPick, repeatable: bool) {
    if !clashes(c, None, &pick, repeatable) {
        c.qualities.push(pick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
