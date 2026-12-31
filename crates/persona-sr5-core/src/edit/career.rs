use super::*;

/// Ends creation: from here on edits write the career's log. Only for a character without
/// errors, else those are the answer; warnings are legal and don't stop it (user 2026-12-27).
pub fn start_career(rules: &Rules, c: &mut Character) -> Result<(), Vec<Problem>> {
    let errors = c.problems(rules).errors;
    if !errors.is_empty() {
        return Err(errors);
    }
    if c.career.is_none() {
        // Looks, texts and the portrait belong to the character of today alone.
        c.career = Some(Career::new(Character {
            looks: BTreeMap::new(),
            description: String::new(),
            background: String::new(),
            portrait: None,
            ..c.clone()
        }));
        c.mark_as_burnout(rules);
    }
    Ok(())
}

/// Back to the character as creation left them; what the career brought is gone, but not the
/// name, looks, texts, portrait and the rules played by.
pub fn end_career(c: &mut Character) {
    if let Some(career) = c.career.take() {
        *c = Character {
            name: std::mem::take(&mut c.name),
            looks: std::mem::take(&mut c.looks),
            description: std::mem::take(&mut c.description),
            background: std::mem::take(&mut c.background),
            portrait: c.portrait.take(),
            rules: std::mem::take(&mut c.rules),
            ..*career.created
        };
    }
}

/// Sets what the dice for the starting nuyen added up to; 0 takes the roll back.
pub fn set_starting_roll(c: &mut Character, roll: u8) {
    if let Some(career) = &mut c.career {
        career.starting_roll = roll;
    }
}

/// Takes a reward or loss off the log; what was bought goes with what it bought.
pub fn remove_reward(rules: &Rules, c: &mut Character, entry: usize) {
    if let Some(career) = &mut c.career
        && career.log.get(entry).is_some_and(|e| e.advance.is_none())
    {
        career.log.remove(entry);
        c.relive(rules);
    }
}

/// Logs Essence lost by other means than an implant, such as Essence Drain (Core p.396, GRW
/// p.396): at most all that is left. Magic or Resonance go with it.
pub fn lose_essence(
    rules: &Rules,
    c: &mut Character,
    essence: Essence,
    note: String,
) -> Result<(), String> {
    let left = c.essence(rules);
    if essence <= Essence::default() || essence > left {
        return Err(tr!("Essence lost: more than 0, at most {left}", left));
    }
    let loss = Entry {
        note,
        drained: essence,
        ..Entry::default()
    };
    add_reward(c, loss);
    c.relive(rules);
    Ok(())
}

/// Logs Karma, nuyen and reputation that came in, or below zero, were lost.
pub fn add_reward(c: &mut Character, reward: Entry) {
    if let Some(career) = &mut c.career {
        career.log.push(Entry {
            advance: None,
            ..reward
        });
    }
}

/// Gives up Street Cred for good to remove a point of Notoriety, while there is enough of both.
pub fn clear_name(rules: &Rules, c: &mut Character) {
    if c.can_clear_name(rules) {
        let given_up = Entry {
            street_cred: -CLEARING_COST,
            notoriety: -1,
            ..Entry::default()
        };
        add_reward(c, given_up);
    }
}
