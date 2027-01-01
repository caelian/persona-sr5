use super::*;

/// The edits of initiation, submersion and magical groups.
pub fn make(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    match edit {
        Edit::Initiate {
            metamagic,
            group,
            ordeal,
            schooling,
        } => {
            let initiation = Initiation {
                metamagic: metamagic.clone(),
                group: *group,
                ordeal: *ordeal,
                schooling: *schooling,
            };
            initiate(rules, c, initiation)?;
        }
        Edit::Submerge { echo, group, task } => {
            let initiation = Initiation {
                metamagic: echo.clone(),
                group: *group,
                ordeal: *task,
                ..Initiation::default()
            };
            initiate(rules, c, initiation)?;
        }
        Edit::SetInitiation {
            grade,
            group,
            ordeal,
            schooling,
        } => {
            within("the grade", *grade, initiation_range(rules, c)?)?;
            let is_echo = c.submerges(rules);
            check_discount(c, *group == Some(true) && !is_echo)?;
            checked(rules, c, |c| {
                edit::set_initiation(c, *grade, |i| {
                    i.group = group.unwrap_or(i.group);
                    i.ordeal = ordeal.unwrap_or(i.ordeal);
                    i.schooling = schooling.unwrap_or(i.schooling);
                });
            })?;
        }
        Edit::JoinGroup { group } => join_group(rules, c, group)?,
        Edit::JoinSociety { id } => join_society(rules, c, id)?,
        Edit::SetGroup {
            group: place,
            name,
            dues,
            currency,
            dues_per_year,
            strictures,
            penalties,
        } => {
            let old = at(&magic::of(c)?.groups, *place, "magical group")?.clone();
            let group = MagicalGroup {
                name: name.as_ref().unwrap_or(&old.name).clone(),
                dues: dues.unwrap_or(old.dues),
                dues_per_year: dues_per_year.unwrap_or(old.dues_per_year),
                currency: match dues {
                    Some(_) => currency.clone(),
                    None => currency.clone().or(old.currency),
                },
                strictures: strictures.as_ref().unwrap_or(&old.strictures).clone(),
                penalties: penalties.as_ref().unwrap_or(&old.penalties).clone(),
            };
            if let Some(problem) = c.magical_group_problem(rules, &group.name, Some(*place)) {
                return Err(problem.into());
            }
            edit::check_dues(rules, c, &group)?;
            edit::set_group(c, *place, |g| *g = group);
        }
        Edit::LeaveGroup { group, .. } => {
            at(&magic::of(c)?.groups, *group, "magical group")?;
            edit::leave_group(c, *group);
        }
        Edit::TakeBackInitiation {} => {
            initiation_range(rules, c)?;
            edit::take_back_initiation(c);
        }
        _ => unreachable!("only called for the edits of initiation, submersion and magical groups"),
    }
    Ok(())
}

fn initiate(rules: &Rules, c: &mut Character, initiation: Initiation) -> Result<(), String> {
    if let Some(problem) = c.initiation_problem(rules) {
        return Err(problem.into());
    }
    let is_echo = initiation.category() == Category::Echoes;
    check_discount(c, initiation.group && !is_echo)?;
    let id = &initiation.metamagic;
    let metamagic = initiation.metamagic(rules);
    let metamagic = metamagic.ok_or_else(|| format!("no `{id}` in metamagics or echoes"))?;
    if !c.may_learn_metamagic(rules, metamagic) {
        return Err(format!("the character can't learn `{id}`, or not again"));
    }
    checked(rules, c, |c| edit::initiate(c, initiation))
}

/// Refuses the discount for a group to who never was in one.
fn check_discount(c: &Character, group: bool) -> Result<(), String> {
    match group && !c.had_magical_group() {
        true => Err("no magical group to initiate with; `join-group` first".into()),
        false => Ok(()),
    }
}

fn join_group(rules: &Rules, c: &mut Character, group: &MagicalGroup) -> Result<(), String> {
    if let Some(problem) = c.magical_group_problem(rules, &group.name, None) {
        return Err(problem.into());
    }
    edit::check_dues(rules, c, group)?;
    edit::join_group(c, group.clone());
    Ok(())
}

fn join_society(rules: &Rules, c: &mut Character, id: &str) -> Result<(), String> {
    let society = rules.magical_societies.iter().find(|s| s.id == id);
    let society = society.ok_or_else(|| format!("no `{id}` in magical-societies"))?;
    if !edit::allowed(rules, c, Category::MagicalSocieties, id) {
        return Err(format!("the character's books don't allow `{id}`"));
    }
    join_group(rules, c, &MagicalGroup::of_society(rules, society))
}

/// The grades to change or take back, if there are any.
fn initiation_range(rules: &Rules, c: &Character) -> Result<RangeInclusive<u8>, String> {
    let range = edit::initiation_range(rules, c);
    if range.is_empty() {
        return Err(
            "no grade of initiation or submersion, or only those from creation, which stay".into(),
        );
    }
    Ok(range)
}
