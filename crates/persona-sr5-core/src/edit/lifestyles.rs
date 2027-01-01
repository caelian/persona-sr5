use super::*;

/// Makes the lifestyle at `at` another one, without what that can't have.
pub fn set_lifestyle(rules: &Rules, c: &mut Character, at: usize, id: String) {
    let Some(old) = c.lifestyles.get(at).cloned() else {
        return;
    };
    c.lifestyles[at].id = id;
    c.lifestyles[at].comforts_change = 0;
    let after = c.clone();
    // What was wrong before is not the new lifestyle's doing.
    let misfit =
        |problem: &dyn Fn(&LifestylePick) -> bool| problem(&after.lifestyles[at]) && !problem(&old);
    let fits = |on: Option<&EntertainmentPick>, id: &String| {
        lifestyle_option(rules, id)
            .is_none_or(|o| !misfit(&|p| after.option_problem(rules, p, on, o).is_some()))
    };
    let pick = &mut c.lifestyles[at];
    if pick.lifestyle(rules).is_some_and(|l| !l.unused_is_free) {
        pick.months = pick.months.max(1);
    }
    pick.options.retain(|id| fits(None, id));
    pick.entertainments.retain(|e| {
        let e = e.entertainment(rules);
        e.is_none_or(|e| !misfit(&|p| after.entertainment_problem(rules, p, e).is_some()))
    });
    for e in &mut pick.entertainments {
        let on = e.clone();
        e.options.retain(|id| fits(Some(&on), id));
    }
    for category in LifestyleCategory::ALL {
        let CategoryLevel { level, max } = pick.level(rules, category);
        let raised = pick.raised.get(&category).copied().unwrap_or(0);
        let over = u8::try_from(level - max).unwrap_or(0);
        set_raised(pick, category, raised.saturating_sub(over));
    }
}

/// The entertainment as it is added to the home: out of points, nuyen buy it.
pub fn new_entertainment(
    rules: &Rules,
    c: &Character,
    pick: &LifestylePick,
    entertainment: &Entertainment,
) -> EntertainmentPick {
    let mut new = EntertainmentPick::new(entertainment.id.clone());
    let LifestylePoints { spent, available } = c.lifestyle_points(rules, pick);
    let fits = spent + u32::from(pick.points_for(rules, &new)) <= available;
    new.without_points = !fits && c.buys_without_points(rules, pick, entertainment);
    new
}

/// Raises the category by this many levels.
pub fn set_raised(pick: &mut LifestylePick, category: LifestyleCategory, levels: u8) {
    if levels == 0 {
        pick.raised.remove(&category);
    } else {
        pick.raised.insert(category, levels);
    }
}

/// Makes the lifestyle at `at` the primary one.
pub fn set_primary_lifestyle(c: &mut Character, at: usize) {
    if let Some(upto) = c.lifestyles.get_mut(..=at) {
        upto.rotate_right(1);
    }
}

#[cfg(test)]
mod tests;
