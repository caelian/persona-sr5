use super::*;

/// Ends creation: from here on edits write the career's log. Only for a character without
/// errors, else those are the answer; warnings are legal and don't stop it (user 2026-12-27).
pub fn start_career(rules: &Rules, c: &mut Character) -> Result<(), Vec<Problem>> {
    let errors = c.problems(rules).errors;
    if !errors.is_empty() {
        return Err(errors);
    }
    if c.career.is_none() {
        c.career = Some(Career {
            created: Box::new(c.clone()),
            log: Vec::new(),
        });
    }
    Ok(())
}

/// Back to the character as creation left them; what the career brought is gone, but not the
/// name and the rules played by.
pub fn end_career(c: &mut Character) {
    if let Some(career) = c.career.take() {
        *c = Character {
            name: std::mem::take(&mut c.name),
            rules: std::mem::take(&mut c.rules),
            ..*career.created
        };
    }
}

/// Takes a reward or loss off the log; what was bought goes with what it bought.
pub fn remove_reward(c: &mut Character, entry: usize) {
    if let Some(career) = &mut c.career
        && career.log.get(entry).is_some_and(|e| e.advance.is_none())
    {
        career.log.remove(entry);
    }
}

/// Logs Karma and nuyen that came in, or below zero, were lost.
pub fn add_reward(c: &mut Character, note: String, karma: i32, nuyen: i32) {
    if let Some(career) = &mut c.career {
        career.log.push(Entry {
            note,
            karma,
            nuyen,
            ..Entry::default()
        });
    }
}
