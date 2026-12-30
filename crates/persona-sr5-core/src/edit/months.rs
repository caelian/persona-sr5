use super::*;

/// What the character doesn't pay when a month passes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct Unpaid {
    pub rent: Vec<MissedRent>,
    /// Absent when symbiotes are fed or need nothing.
    pub food: Option<Unfed>,
    /// The places of magical groups in `groups` that get no dues. With the stricture of that name
    /// it is broken.
    pub dues: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct MissedRent {
    /// Its place in `lifestyle`.
    pub lifestyle: usize,
    /// What the player rolled with 1D6. Above the number of months missed in a row, this one
    /// included, the rent is only owed. Else the primary lifestyle drops a level and any other
    /// is lost.
    pub roll: u8,
    /// The nuyen of the rent owed that the gamemaster leaves the character to pay back once the
    /// roll has failed.
    #[serde(default)]
    pub debt: u32,
}

/// What the gamemaster decides about symbiotes without their food.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Unfed {
    Survive,
    Die,
}

/// What is due when a month passes, in nuyen; the numbers before are places in the lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bills {
    pub rent: Vec<(usize, u32)>,
    pub food: u32,
    pub dues: Vec<(usize, u32)>,
}

impl LifestylePick {
    /// Whether another month without rent costs the home at this roll (Core p.370 / GRW p.374).
    pub fn is_lost_at(&self, roll: u8) -> bool {
        roll <= self.missed.saturating_add(1)
    }
}

/// Whether the home is only paid for a month it is used, though then in full (Run Faster p.216,
/// SL p.221); its months paid in advance wait until then.
pub fn asks_if_used(rules: &Rules, pick: &LifestylePick) -> bool {
    !pick.permanent && pick.lifestyle(rules).is_some_and(|l| l.unused_is_free)
}

/// The bills of the month to come: not for homes paid in advance or for good. `used` are the
/// places of those that [ask for it](asks_if_used) and were.
pub fn bills(rules: &Rules, c: &Character, used: &[usize]) -> Bills {
    let homes = c.lifestyles.iter().zip(c.lifestyle_costs(rules));
    let rent = homes.enumerate().filter_map(|(i, (pick, cost))| {
        let due = match asks_if_used(rules, pick) {
            true => used.contains(&i) && pick.months == 0,
            false => !pick.permanent && pick.months <= 1,
        };
        (due && cost.month > 0).then_some((i, cost.month))
    });
    let food = c.upkeep(rules).iter().map(|(_, cost)| cost).sum();
    let groups = c.magical_groups().iter().enumerate();
    let dues = groups.map(|(i, group)| (i, group.dues_a_month()));
    Bills {
        rent: rent.collect(),
        food,
        dues: dues.filter(|(_, dues)| *dues > 0).collect(),
    }
}

/// A month passes in play: all bills are paid but for the `unpaid` ones, and each is logged.
/// `used` as for [`bills`]. Changes nothing when that is not possible.
pub fn pass_month(
    rules: &Rules,
    c: &mut Character,
    used: &[usize],
    unpaid: &Unpaid,
) -> Result<(), String> {
    if c.career.is_none() {
        return Err(tr!("the character's career has not started").into());
    }
    let asks = |i: usize| c.lifestyles.get(i).is_some_and(|p| asks_if_used(rules, p));
    if let Some(place) = used.iter().find(|i| !asks(**i)) {
        return Err(tr!("lifestyle {place}: costs the same used or not", place));
    }
    let bills = bills(rules, c, used);
    check_unpaid(c, &bills, unpaid)?;

    c.change_in_play(rules, InPlay::Given, |c| {
        for (i, pick) in c.lifestyles.iter_mut().enumerate() {
            let paid = match asks_if_used(rules, pick) {
                true => used.contains(&i) && pick.months > 0,
                false => !pick.permanent && pick.months > 1,
            };
            if paid {
                pick.months -= 1;
                pick.missed = 0;
            }
        }
    });
    let mut logged = Vec::new();
    let mut lost = Vec::new();
    for (i, rent) in bills.rent {
        let pick = &mut c.lifestyles[i];
        let bill = Bill::Rent {
            id: pick.id.clone(),
            name: pick.name.clone(),
        };
        let missed = unpaid.rent.iter().find(|m| m.lifestyle == i);
        logged.push((bill, missed.is_none().then_some(rent)));
        match missed {
            // Older rent stays owed (ruling, user 2026-12-30).
            None => pick.missed = 0,
            Some(missed) if pick.is_lost_at(missed.roll) => lost.push(*missed),
            Some(_) => {
                pick.missed += 1;
                pick.owed = pick.owed.saturating_add(rent);
            }
        }
    }
    if bills.food > 0 {
        logged.push((Bill::Food, unpaid.food.is_none().then_some(bills.food)));
    }
    if unpaid.food == Some(Unfed::Die) {
        for pick in &mut c.gear {
            pick.dead |= pick.gear(rules).is_some_and(Gear::needs_upkeep);
        }
    }
    for (i, dues) in bills.dues {
        let Some(group) = c.magic.as_mut().and_then(|m| m.groups.get_mut(i)) else {
            continue;
        };
        let paid = !unpaid.dues.contains(&i);
        if !paid && let Some(broken) = group.strictures.get_mut(&Stricture::Dues) {
            *broken = true;
        }
        let group = group.name.clone();
        logged.push((Bill::Dues { group }, paid.then_some(dues)));
    }
    if let Some(career) = &mut c.career {
        for (bill, paid) in logged {
            career.log_bill(bill, paid);
        }
        for missed in &lost {
            career.debt = career.debt.saturating_add(missed.debt);
        }
    }
    // From the last one on, so that the places before stay as they are.
    for missed in lost.iter().rev() {
        c.change_in_play(rules, InPlay::Given, |c| {
            lose_home(rules, c, missed.lifestyle)
        });
    }
    Ok(())
}

fn check_unpaid(c: &Character, bills: &Bills, unpaid: &Unpaid) -> Result<(), String> {
    for (n, missed) in unpaid.rent.iter().enumerate() {
        let due = bills.rent.iter().find(|(i, _)| *i == missed.lifestyle);
        let twice = unpaid.rent[..n]
            .iter()
            .any(|m| m.lifestyle == missed.lifestyle);
        let Some((i, rent)) = due.filter(|_| !twice) else {
            let place = missed.lifestyle;
            return Err(tr!("lifestyle {place}: no rent is due", place));
        };
        if !(1..=6).contains(&missed.roll) {
            return Err(tr!("needs a roll of 1 to 6").into());
        }
        let pick = &c.lifestyles[*i];
        let most = match pick.is_lost_at(missed.roll) {
            true => pick.owed.saturating_add(*rent),
            false => 0,
        };
        if missed.debt > most {
            return Err(tr!("at most {most} nuyen can stay owed", most));
        }
    }
    if unpaid.food.is_some() && bills.food == 0 {
        return Err(tr!("nothing needs food").into());
    }
    let due = |place: &&usize| bills.dues.iter().any(|(i, _)| i == *place);
    if let Some(place) = unpaid.dues.iter().find(|place| !due(place)) {
        return Err(tr!("magical group {place}: no dues are due", place));
    }
    Ok(())
}

/// The primary lifestyle becomes the next lower of the usual ones, whose first rent is due next
/// month (ruling, user 2026-12-30); any other home is gone.
fn lose_home(rules: &Rules, c: &mut Character, at: usize) {
    if at > 0 {
        c.lifestyles.remove(at);
        return;
    }
    let pick = &mut c.lifestyles[at];
    (pick.missed, pick.owed) = (0, 0);
    let tier = pick.lifestyle(rules).map_or(0, |l| l.tier);
    let mut usual = rules.lifestyles.iter().filter(|l| !l.special);
    if let Some(lower) = usual.find(|l| l.tier + 1 == tier) {
        set_lifestyle(rules, c, at, lower.id.clone());
    }
}

/// Nuyen owed for the home, or without one, to a creditor.
pub fn owed(c: &Character, home: Option<usize>) -> u32 {
    match home {
        Some(i) => c.lifestyles.get(i).map_or(0, |pick| pick.owed),
        None => c.career.as_ref().map_or(0, |career| career.debt),
    }
}

/// Pays back rent [`owed`], in play. Without any left, no month counts as missed.
pub fn pay_debt(c: &mut Character, home: Option<usize>, nuyen: u32) -> Result<(), String> {
    let most = owed(c, home);
    if !(1..=most).contains(&nuyen) {
        return Err(tr!("{most} nuyen are owed", most));
    }
    let Some(career) = &mut c.career else {
        return Err(tr!("the character's career has not started").into());
    };
    career.log_bill(Bill::Debt, Some(nuyen));
    match home {
        Some(i) => {
            let pick = &mut c.lifestyles[i];
            pick.owed -= nuyen;
            if pick.owed == 0 {
                pick.missed = 0;
            }
        }
        None => career.debt -= nuyen,
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn living(homes: &[&str]) -> (Rules, Character) {
        let (rules, mut c) = rules_and_human();
        let homes = homes.iter().map(|id| LifestylePick::new((*id).into()));
        c.lifestyles = homes.collect();
        c.career = Some(Career::new(c.clone()));
        (rules, c)
    }

    fn missed(lifestyle: usize, roll: u8, debt: u32) -> Unpaid {
        Unpaid {
            rent: vec![MissedRent {
                lifestyle,
                roll,
                debt,
            }],
            ..Unpaid::default()
        }
    }

    fn log(rules: &Rules, c: &Character) -> Vec<String> {
        let log = &c.career.as_ref().unwrap().log;
        log.iter().map(|e| entry_text(rules, e)).collect()
    }

    #[test]
    fn a_month_takes_rent_or_what_was_paid_in_advance() {
        let (rules, mut c) = living(&["lifestyle/low", "lifestyle/middle", "lifestyle/squatter"]);
        c.lifestyles[1].months = 3;
        c.lifestyles[2].permanent = true;
        c.lifestyles
            .push(LifestylePick::new("lifestyle/bolt-hole".into()));
        pass_month(&rules, &mut c, &[], &Unpaid::default()).unwrap();
        assert_eq!(c.lifestyles[1].months, 2);
        assert_eq!(c.lifestyles[3].months, 1);
        assert_eq!(
            log(&rules, &c),
            [
                "Lifestyle Middle: 3 months → 2 months, lost or used up",
                "Rent of Low (-2000 nuyen)"
            ]
        );
        let read = Character::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(read, c);
    }

    #[test]
    fn a_bolt_hole_is_paid_in_months_it_is_used() {
        let (rules, mut c) = living(&["lifestyle/street", "lifestyle/bolt-hole"]);
        let months = |c: &Character| c.lifestyles[1].months;
        pass_month(&rules, &mut c, &[], &Unpaid::default()).unwrap();
        assert_eq!(months(&c), 1);
        // First what was paid in advance, then it is due like any other.
        pass_month(&rules, &mut c, &[1], &Unpaid::default()).unwrap();
        assert_eq!(months(&c), 0);
        assert_eq!(bills(&rules, &c, &[]).rent, []);
        assert_eq!(bills(&rules, &c, &[1]).rent, [(1, 1000)]);
        pass_month(&rules, &mut c, &[1], &Unpaid::default()).unwrap();
        assert_eq!(months(&c), 0);
        assert_eq!(log(&rules, &c)[1..], ["Rent of Bolt Hole (-1000 nuyen)"]);
        pass_month(&rules, &mut c, &[1], &missed(1, 6, 0)).unwrap();
        assert_eq!(c.lifestyles[1].owed, 1000);
        assert!(pass_month(&rules, &mut c, &[0], &Unpaid::default()).is_err());
        assert!(pass_month(&rules, &mut c, &[], &missed(1, 6, 0)).is_err());
    }

    #[test]
    fn missed_rent_is_owed_until_the_dice_fail() {
        let (rules, mut c) = living(&["lifestyle/middle", "lifestyle/low"]);
        // The first month is lost only at a 1.
        pass_month(&rules, &mut c, &[], &missed(0, 2, 0)).unwrap();
        assert_eq!((c.lifestyles[0].missed, c.lifestyles[0].owed), (1, 5000));
        // A month paid resets the count, not what is owed.
        let mut paid = c.clone();
        pass_month(&rules, &mut paid, &[], &Unpaid::default()).unwrap();
        assert_eq!(
            (paid.lifestyles[0].missed, paid.lifestyles[0].owed),
            (0, 5000)
        );

        assert!(pass_month(&rules, &mut c.clone(), &[], &missed(0, 2, 10_001)).is_err());
        assert!(pass_month(&rules, &mut c.clone(), &[], &missed(0, 3, 1)).is_err());
        pass_month(&rules, &mut c, &[], &missed(0, 2, 6000)).unwrap();
        let primary = &c.lifestyles[0];
        assert_eq!(primary.id, "lifestyle/low");
        assert_eq!((primary.missed, primary.owed, primary.months), (0, 0, 1));
        assert_eq!(owed(&c, None), 6000);

        pass_month(&rules, &mut c, &[], &missed(1, 1, 0)).unwrap();
        assert_eq!(c.lifestyles.len(), 1);
        assert_eq!(
            log(&rules, &c),
            [
                "Rent of Middle, not paid",
                "Rent of Low (-2000 nuyen)",
                "Rent of Middle, not paid",
                "Rent of Low (-2000 nuyen)",
                "Lifestyle Middle → Low",
                "Rent of Low (-2000 nuyen)",
                "Rent of Low, not paid",
                "Lifestyle Low: 1 month, lost or used up",
            ]
        );
    }

    #[test]
    fn what_is_not_due_cannot_be_missed() {
        let (rules, mut c) = living(&["lifestyle/street", "lifestyle/low"]);
        let before = c.clone();
        let twice = Unpaid {
            rent: [missed(1, 5, 0).rent, missed(1, 5, 0).rent].concat(),
            ..Unpaid::default()
        };
        let food = Unpaid {
            food: Some(Unfed::Survive),
            ..Unpaid::default()
        };
        let dues = Unpaid {
            dues: vec![0],
            ..Unpaid::default()
        };
        for wrong in [missed(0, 5, 0), missed(7, 5, 0), missed(1, 7, 0)]
            .into_iter()
            .chain([twice, food, dues])
        {
            assert!(
                pass_month(&rules, &mut c, &[], &wrong).is_err(),
                "{wrong:?}"
            );
        }
        assert_eq!(c, before);
        c.career = None;
        assert!(pass_month(&rules, &mut c, &[], &Unpaid::default()).is_err());
    }

    #[test]
    fn debts_are_paid_back() {
        let (rules, mut c) = living(&["lifestyle/low"]);
        pass_month(&rules, &mut c, &[], &missed(0, 6, 0)).unwrap();
        assert!(pay_debt(&mut c, Some(0), 2001).is_err());
        assert!(pay_debt(&mut c, None, 1).is_err());
        pay_debt(&mut c, Some(0), 500).unwrap();
        assert_eq!((c.lifestyles[0].missed, c.lifestyles[0].owed), (1, 1500));
        pay_debt(&mut c, Some(0), 1500).unwrap();
        assert_eq!((c.lifestyles[0].missed, c.lifestyles[0].owed), (0, 0));
        assert_eq!(log(&rules, &c)[2], "Rent owed (-1500 nuyen)");
        // Nothing of it is a trade in the home.
        let entries = log(&rules, &c).len();
        c.change_in_play(&rules, InPlay::Edited, |c| c.lifestyles[0].months = 2);
        assert_eq!(log(&rules, &c).len(), entries + 1);
    }

    #[test]
    fn symbiotes_starve_and_groups_miss_their_dues() {
        let (rules, mut c) = living(&["lifestyle/low"]);
        let symbiotes = rules.gear.iter().find(|g| g.id == "bio/symbiotes").unwrap();
        c.gear = vec![gear::new_pick(symbiotes)];
        c.gear[0].rating = Some(2);
        let group = MagicalGroup {
            name: "Circle".into(),
            dues: 50,
            strictures: [(Stricture::Dues, false)].into(),
            ..MagicalGroup::default()
        };
        c.magic = Some(Magic {
            groups: vec![group],
            ..Default::default()
        });
        let essence = c.implants_essence(&rules);
        pass_month(&rules, &mut c, &[], &Unpaid::default()).unwrap();
        let hungry = |food| Unpaid {
            food: Some(food),
            dues: vec![0],
            ..Unpaid::default()
        };
        pass_month(&rules, &mut c, &[], &hungry(Unfed::Survive)).unwrap();
        assert!(!c.gear[0].dead);
        assert_eq!(c.stricture_drain(), 1);
        pass_month(&rules, &mut c, &[], &hungry(Unfed::Die)).unwrap();
        assert!(c.gear[0].dead);
        assert!(c.upkeep(&rules).is_empty());
        assert_eq!(c.implants_essence(&rules), essence);
        let problems = c.check(&rules);
        assert!(
            problems.iter().all(|p| !p.text.contains("starve")),
            "{problems:?}"
        );
        let log = log(&rules, &c);
        assert_eq!(log[1], "Food of symbiotes (-400 nuyen)");
        assert_eq!(log[2], "Dues of Circle (-50 nuyen)");
        assert_eq!(log[4], "Food of symbiotes, not paid");
        assert_eq!(log[5], "Dues of Circle, not paid");
    }
}
