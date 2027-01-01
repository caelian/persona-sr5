use super::*;

/// The edits of the career, its rewards and its money.
pub fn make(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    match edit {
        Edit::StartCareer {} => {
            if c.career.is_some() {
                return Err("the career has started already".into());
            }
            edit::start_career(rules, c).map_err(|errors| {
                let errors: Vec<_> = errors.into_iter().map(|p| p.text).collect();
                format!("the character still has errors: {}", errors.join("; "))
            })?;
        }
        Edit::EndCareer {} => {
            career_of(c)?;
            edit::end_career(c);
        }
        Edit::SetStartingRoll { roll } => {
            let dice = career_of(c)?.starting_dice(rules);
            let dice = dice.ok_or("no lifestyle was chosen at creation")?;
            if *roll > 0 {
                within("the roll", *roll, dice.rolls())?;
            }
            edit::set_starting_roll(c, *roll);
        }
        Edit::AddReward {
            note,
            karma,
            nuyen,
            other_currency,
            street_cred,
            notoriety,
            public_awareness,
        } => {
            career_of(c)?;
            let other = other_currency.as_ref().filter(|sum| sum.amount != 0);
            let money = other.map(|sum| edit::reward_money(rules, c, sum));
            let nothing = Entry {
                note: note.clone(),
                ..Entry::default()
            };
            let reward = Entry {
                karma: *karma,
                nuyen: *nuyen,
                money: money.transpose()?,
                street_cred: *street_cred,
                notoriety: *notoriety,
                public_awareness: *public_awareness,
                ..nothing.clone()
            };
            if reward == nothing {
                return Err("a reward has Karma, money or points of reputation".into());
            }
            edit::add_reward(c, reward);
        }
        Edit::ClearName {} => {
            career_of(c)?;
            if !c.can_clear_name(rules) {
                return Err("needs 2 Street Cred and Notoriety that is not from Bad Rep".into());
            }
            edit::clear_name(rules, c);
        }
        Edit::PassMonth {
            used,
            rolls,
            unpaid,
            withheld,
            fund_roll,
        } => {
            let month = edit::Month {
                used: used.clone(),
                rolls: rolls.clone(),
                unpaid: unpaid.clone(),
                withheld: withheld.clone(),
                fund_roll: *fund_roll,
            };
            edit::pass_month(rules, c, &month)?
        }
        Edit::PayDebt { lifestyle, nuyen } => {
            if let Some(place) = lifestyle {
                at(&c.lifestyles, *place, "lifestyle")?;
            }
            edit::pay_debt(c, *lifestyle, *nuyen)?;
        }
        Edit::SetRate {
            currency,
            per_nuyen,
        } => edit::set_rate(rules, c, currency.clone(), (*per_nuyen).into())?,
        Edit::Exchange {
            currency,
            given,
            fee,
        } => edit::exchange(rules, c, currency, *given, *fee)?,
        Edit::PayIn {
            entry,
            currency,
            fee,
        } => {
            let entries = career_of(c)?.log.len();
            let entry = entry.unwrap_or(entries.saturating_sub(1));
            edit::pay_in(rules, c, entry, currency.as_ref(), *fee)?;
        }
        Edit::RemoveReward { entry } => {
            if at(&career_of(c)?.log, *entry, "log entry")?
                .advance
                .is_some()
            {
                return Err("that was bought: take back what it bought instead".into());
            }
            edit::remove_reward(rules, c, *entry);
        }
        Edit::LoseEssence { note, essence } => {
            career_of(c)?;
            edit::lose_essence(rules, c, *essence, note.clone())?;
        }
        _ => unreachable!("only called for the edits of the career, its rewards and its money"),
    }
    Ok(())
}
