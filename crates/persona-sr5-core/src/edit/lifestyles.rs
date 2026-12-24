use super::*;

/// Makes the lifestyle at `at` another one, which may take no options.
pub fn set_lifestyle(rules: &Rules, c: &mut Character, at: usize, id: String) {
    let Some(pick) = c.lifestyles.get_mut(at) else {
        return;
    };
    pick.id = id;
    if pick.lifestyle(rules).is_some_and(|l| l.no_options) {
        pick.options.clear();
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
        c.lifestyles = ["low", "middle", "high"]
            .map(|id| LifestylePick::new(id.into()))
            .into();
        c.lifestyles[1].options = vec!["cramped".into()];
        let before = c.clone();
        set_lifestyle(&rules, &mut c, 1, "squatter".into());
        assert!(losses(&rules, &before, &c).is_empty());
        set_lifestyle(&rules, &mut c, 1, "street".into());
        assert_eq!(losses(&rules, &before, &c), ["Cramped"]);
        // Taking one off by hand loses nothing else.
        let mut without = before.clone();
        without.lifestyles[1].options.clear();
        assert!(losses(&rules, &before, &without).is_empty());

        set_primary_lifestyle(&mut c, 2);
        let ids: Vec<_> = c.lifestyles.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["high", "low", "street"]);
    }
}
