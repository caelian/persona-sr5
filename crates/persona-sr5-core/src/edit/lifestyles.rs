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
mod tests {
    use super::*;

    #[test]
    fn a_street_lifestyle_drops_the_options_and_says_so() {
        let (rules, mut c) = rules_and_human();
        c.lifestyles = ["lifestyle/low", "lifestyle/middle", "lifestyle/high"]
            .map(|id| LifestylePick::new(id.into()))
            .into();
        c.lifestyles[1].options = vec!["lifestyle-option/cramped".into()];
        let before = c.clone();
        set_lifestyle(&rules, &mut c, 1, "lifestyle/squatter".into());
        assert!(losses(&rules, &before, &c).is_empty());
        set_lifestyle(&rules, &mut c, 1, "lifestyle/street".into());
        assert_eq!(losses(&rules, &before, &c), ["Cramped"]);
        // Taking one off by hand loses nothing else.
        let mut without = before.clone();
        without.lifestyles[1].options.clear();
        assert!(losses(&rules, &before, &without).is_empty());

        set_primary_lifestyle(&mut c, 2);
        let ids: Vec<_> = c.lifestyles.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["lifestyle/high", "lifestyle/low", "lifestyle/street"]);
    }

    #[test]
    fn another_lifestyle_drops_what_it_cannot_have() {
        let (rules, mut c) = rules_and_human();
        c.rules.allow_book("book/rf", true);
        let mut home = LifestylePick::new("lifestyle/traveler".into());
        home.options = vec![
            "lifestyle-option/thrifty".into(),
            "lifestyle-option/hotel-california".into(),
        ];
        set_raised(&mut home, LifestyleCategory::Security, 2);
        let picks = ["entertainment/gym", "entertainment/railway-pass"];
        home.entertainments = picks.map(|id| EntertainmentPick::new(id.into())).into();
        home.entertainments[0].options = vec!["lifestyle-option/one-good-thing".into()];
        c.lifestyles = vec![home];
        let before = c.clone();
        set_lifestyle(&rules, &mut c, 0, "lifestyle/bolt-hole".into());
        let lost = ["Thrifty", "One Good Thing About This Place", "Railway Pass"];
        assert_eq!(losses(&rules, &before, &c), lost);
        assert_eq!(c.lifestyles[0].raised[&LifestyleCategory::Security], 2);
        c.lifestyles[0].months = 0;
        // At most level 3 there, and it has to be paid.
        set_lifestyle(&rules, &mut c, 0, "lifestyle/low".into());
        assert_eq!(c.lifestyles[0].raised[&LifestyleCategory::Security], 1);
        assert_eq!(c.lifestyles[0].months, 1);
        let mut low = before.clone();
        low.lifestyles[0].id = "lifestyle/low".into();
        let mut trimmed = low.clone();
        trimmed.lifestyles[0].id = "lifestyle/middle".into();
        trimmed.lifestyles[0].raised.clear();
        assert_eq!(losses(&rules, &low, &trimmed), ["2 levels of Security"]);
    }
}
