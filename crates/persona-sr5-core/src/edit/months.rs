use super::*;

/// What the player and the gamemaster say about the month to come.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Month {
    /// The places of the homes that [ask for it](asks_if_used) and are used.
    pub used: Vec<usize>,
    pub rolls: Vec<HomeRolls>,
    pub unpaid: Unpaid,
    /// What doesn't come this month. A trust fund then doesn't pay its lifestyle either.
    pub withheld: Vec<Income>,
    /// The sum of the dice rolled for a trust fund that has some; 0 without.
    pub fund_roll: u8,
}

/// What was rolled for a home, of its [`MonthTests`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct HomeRolls {
    /// Its place in `lifestyle`.
    pub lifestyle: usize,
    /// Only for a lifestyle with `hit-saves` whose rent is due: the hits of Charisma + Etiquette
    /// (Corporate) [Social], each of which lowers the rent.
    #[serde(default)]
    pub business: u8,
    /// Needed for a lifestyle with `rolls-points`: 1D6, its lifestyle points this month.
    #[serde(default)]
    pub points: u8,
    /// Only with an entertainment that has `hunting`: the hits of Survival + Willpower without
    /// Edge, at most its points. Those above the level of Comforts & Necessities raise it this
    /// month, up to its maximum.
    #[serde(default)]
    pub hunting: u8,
    /// If that test was a glitch, which lowers Comforts & Necessities.
    #[serde(default)]
    pub glitch: Option<Glitch>,
    /// Needed for a lifestyle option with `breaks`: the gamemaster's 1D6. A 5 or 6 lowers
    /// Comforts & Necessities by so many levels this month.
    #[serde(default)]
    pub gremlins: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Glitch {
    /// Lowers it by 1.
    Normal,
    /// Lowers it by 2, and has no hits.
    Critical,
}

/// What is rolled for a home when a month begins.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MonthTests {
    /// Nuyen less rent for each hit.
    pub business: Option<u32>,
    /// 1D6 lifestyle points.
    pub points: bool,
    pub hunting: Option<Hunting>,
    /// The levels of comforts lost at a 5 or 6.
    pub gremlins: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hunting {
    pub limit: u8,
    pub threshold: i16,
}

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

/// What comes in and is due when a month passes, in nuyen; the numbers before are places in the
/// lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bills {
    /// With what is withheld left out.
    pub income: Vec<(Income, u32)>,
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

/// Whether the home, used or not, has to be paid for the month: not in advance nor for good.
fn is_due(rules: &Rules, pick: &LifestylePick, used: bool) -> bool {
    match asks_if_used(rules, pick) {
        true => used && pick.months == 0,
        false => !pick.permanent && pick.months <= 1,
    }
}

/// What is rolled for the home, `used` or not, for the month to come.
pub fn month_tests(rules: &Rules, pick: &LifestylePick, used: bool) -> MonthTests {
    let lifestyle = pick.lifestyle(rules);
    let saves = lifestyle.map_or(0, |l| l.hit_saves);
    let mut fun = pick.entertainments.iter();
    let hunting = fun.find_map(|e| {
        let listed = e.entertainment(rules).filter(|e| e.hunting)?;
        Some(Hunting {
            limit: e.points.unwrap_or(listed.points),
            threshold: pick.level(rules, LifestyleCategory::Comforts).level.max(0),
        })
    });
    let options = pick.options.iter();
    let breaks = options.filter_map(|id| lifestyle_option(rules, id).map(|o| o.breaks));
    MonthTests {
        business: (saves > 0 && is_due(rules, pick, used)).then_some(saves),
        points: lifestyle.is_some_and(|l| l.rolls_points),
        hunting,
        gremlins: breaks.max().filter(|n| *n > 0),
    }
}

impl Month {
    /// What was rolled for the home; nothing when it has no entry.
    pub fn rolls_for(&self, home: usize) -> HomeRolls {
        let rolls = self.rolls.iter().find(|r| r.lifestyle == home);
        rolls.copied().unwrap_or_default()
    }

    /// The dice whose sum is rolled for the trust fund.
    pub fn fund_dice(&self, rules: &Rules, c: &Character) -> Option<u8> {
        let (fund, _) = c.trust_fund(rules)?;
        let comes = fund.dice > 0 && !self.withheld.contains(&Income::TrustFund);
        comes.then_some(fund.dice)
    }

    /// The home that the trust fund pays for this month.
    fn paid_home(&self, rules: &Rules, c: &Character) -> Option<usize> {
        let withheld = self.withheld.contains(&Income::TrustFund);
        c.trust_home(rules).filter(|_| !withheld)
    }

    fn check_income(&self, rules: &Rules, c: &Character) -> Result<(), String> {
        let has = |income: &Income| match income {
            Income::Salary => c.salary(rules) > 0,
            Income::TrustFund => c.trust_fund(rules).is_some(),
        };
        if !self.withheld.iter().all(has) {
            return Err(tr!("the character has no such income").into());
        }
        let dice = self.fund_dice(rules, c).unwrap_or(0);
        let (min, max) = (dice, dice.saturating_mul(6));
        match (min..=max).contains(&self.fund_roll) {
            true => Ok(()),
            false if dice == 0 => Err(tr!("nothing is rolled for a trust fund").into()),
            false => Err(tr!(
                "the trust fund needs the sum of {dice}D6, {min} to {max}",
                dice,
                min,
                max
            )),
        }
    }

    fn check_rolls(&self, rules: &Rules, c: &Character) -> Result<(), String> {
        for (n, rolls) in self.rolls.iter().enumerate() {
            let place = rolls.lifestyle;
            let twice = self.rolls[..n].iter().any(|r| r.lifestyle == place);
            if twice || place >= c.lifestyles.len() {
                return Err(tr!("lifestyle {place}: has no such roll", place));
            }
        }
        for (place, pick) in c.lifestyles.iter().enumerate() {
            let tests = month_tests(rules, pick, self.used.contains(&place));
            let rolls = self.rolls_for(place);
            let hunted = rolls.hunting > 0 || rolls.glitch.is_some();
            if rolls.business > 0 && tests.business.is_none()
                || rolls.points > 0 && !tests.points
                || hunted && tests.hunting.is_none()
                || rolls.gremlins > 0 && tests.gremlins.is_none()
            {
                return Err(tr!("lifestyle {place}: has no such roll", place));
            }
            let is_die = |roll: u8| (1..=6).contains(&roll);
            if tests.points && !is_die(rolls.points)
                || tests.gremlins.is_some() && !is_die(rolls.gremlins)
            {
                return Err(tr!("lifestyle {place}: needs a roll of 1 to 6", place));
            }
            let limit = match rolls.glitch {
                Some(Glitch::Critical) => 0,
                _ => tests.hunting.map_or(0, |h| h.limit),
            };
            if rolls.hunting > limit {
                return Err(tr!("lifestyle {place}: at most {limit} hits", place, limit));
            }
        }
        Ok(())
    }
}

/// How many levels the rolls change the comforts by: hunting raises them up to their maximum
/// (ruling, user 2026-12-30), then what went wrong lowers them, not below 0.
fn comforts_change(rules: &Rules, pick: &LifestylePick, rolls: &HomeRolls) -> i8 {
    let CategoryLevel { level, max } = pick.level(rules, LifestyleCategory::Comforts);
    let level = level.max(0);
    let room = (max - level).max(0);
    let raised = (i16::from(rolls.hunting) - level).clamp(0, room);
    let glitch = match rolls.glitch {
        None => 0,
        Some(Glitch::Normal) => 1,
        Some(Glitch::Critical) => 2,
    };
    let broken = match rolls.gremlins {
        5.. => month_tests(rules, pick, false).gremlins.unwrap_or(0),
        _ => 0,
    };
    let now = (level + raised - glitch - i16::from(broken)).max(0);
    i8::try_from(now - level).unwrap_or(0)
}

/// What comes in and is due in the month to come, whatever stays `unpaid`.
pub fn bills(rules: &Rules, c: &Character, month: &Month) -> Bills {
    let homes = c.lifestyles.iter().enumerate();
    let paid = month.paid_home(rules, c);
    let homes =
        homes.filter(|(i, pick)| paid != Some(*i) && is_due(rules, pick, month.used.contains(i)));
    let rent = homes.filter_map(|(i, pick)| {
        let hits = month.rolls_for(i).business;
        let costs = c.costs_of_homes(rules, std::slice::from_ref(pick), hits);
        costs
            .first()
            .filter(|cost| cost.month > 0)
            .map(|cost| (i, cost.month))
    });
    let fund = c.trust_fund(rules).map_or(0, |(fund, _)| {
        fund.nuyen + u32::from(month.fund_roll) * FUND_DICE_NUYEN
    });
    let income = [(Income::Salary, c.salary(rules)), (Income::TrustFund, fund)];
    let comes = |(income, n): &(Income, u32)| *n > 0 && !month.withheld.contains(income);
    let food = c.upkeep(rules).iter().map(|(_, cost)| cost).sum();
    let groups = c.magical_groups().iter().enumerate();
    let dues = groups.map(|(i, group)| (i, c.dues_in_nuyen(rules, group)));
    Bills {
        income: income.into_iter().filter(comes).collect(),
        rent: rent.collect(),
        food,
        dues: dues.filter(|(_, dues)| *dues > 0).collect(),
    }
}

/// A month passes in play: income comes in, all bills are paid but for the `unpaid` ones, and each
/// is logged.
/// Changes nothing when that is not possible.
pub fn pass_month(rules: &Rules, c: &mut Character, month: &Month) -> Result<(), String> {
    let Month { used, unpaid, .. } = month;
    if c.career.is_none() {
        return Err(tr!("the character's career has not started").into());
    }
    let asks = |i: usize| c.lifestyles.get(i).is_some_and(|p| asks_if_used(rules, p));
    if let Some(place) = used.iter().find(|i| !asks(**i)) {
        return Err(tr!("lifestyle {place}: costs the same used or not", place));
    }
    month.check_rolls(rules, c)?;
    month.check_income(rules, c)?;
    let paid_home = month.paid_home(rules, c);
    let bills = bills(rules, c, month);
    check_unpaid(c, &bills, unpaid)?;

    for (i, pick) in c.lifestyles.iter_mut().enumerate() {
        let rolls = month.rolls_for(i);
        pick.comforts_change = comforts_change(rules, pick, &rolls);
        if rolls.points > 0 {
            pick.rolled = rolls.points;
        }
        // Its hits paid all of the rent.
        let billed = bills.rent.iter().any(|(home, _)| *home == i);
        if !billed && is_due(rules, pick, used.contains(&i)) {
            pick.missed = 0;
        }
    }

    c.change_in_play(rules, InPlay::Given, |c| {
        for (i, pick) in c.lifestyles.iter_mut().enumerate() {
            let ahead = match asks_if_used(rules, pick) {
                true => used.contains(&i) && pick.months > 0,
                false => !pick.permanent && pick.months > 1,
            };
            if ahead && paid_home != Some(i) {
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
    let mut dues = Vec::new();
    for (i, nuyen) in bills.dues {
        let money = c.dues_money(rules, i);
        let Some(group) = c.magic.as_mut().and_then(|m| m.groups.get_mut(i)) else {
            continue;
        };
        let paid = !unpaid.dues.contains(&i);
        if !paid && let Some(broken) = group.strictures.get_mut(&Stricture::Dues) {
            *broken = true;
        }
        let group = group.name.clone();
        dues.push((Bill::Dues { group }, paid.then_some(nuyen), money));
    }
    if let Some(career) = &mut c.career {
        for (from, nuyen) in bills.income {
            career.log_income(from, nuyen);
        }
        for (bill, paid) in logged {
            career.log_bill(bill, paid);
        }
        for (bill, paid, money) in dues {
            career.log_bill(bill, paid);
            if paid.is_some() {
                career.pay_dues_in(money);
            }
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

    fn missed(lifestyle: usize, roll: u8, debt: u32) -> Month {
        without(Unpaid {
            rent: vec![MissedRent {
                lifestyle,
                roll,
                debt,
            }],
            ..Unpaid::default()
        })
    }

    fn without(unpaid: Unpaid) -> Month {
        Month {
            unpaid,
            ..Month::default()
        }
    }

    fn using(used: &[usize]) -> Month {
        Month {
            used: used.into(),
            ..Month::default()
        }
    }

    fn rolled(rolls: HomeRolls) -> Month {
        Month {
            rolls: vec![rolls],
            ..Month::default()
        }
    }

    #[test]
    fn hits_lower_the_rent_of_a_business() {
        let (rules, mut c) = living(&["lifestyle/commercial"]);
        let hits = |business| {
            rolled(HomeRolls {
                business,
                ..HomeRolls::default()
            })
        };
        assert_eq!(bills(&rules, &c, &hits(3)).rent, [(0, 5000)]);
        // Before it is split: half of 5,000 and 10% more.
        c.lifestyles[0].people = 2;
        assert_eq!(bills(&rules, &c, &hits(3)).rent, [(0, 2750)]);
        c.lifestyles[0].people = 1;
        c.lifestyles[0].missed = 1;
        pass_month(&rules, &mut c, &hits(9)).unwrap();
        assert_eq!(c.lifestyles[0].missed, 0);
        assert!(log(&rules, &c).is_empty());
        // Paid in advance, there is no rent to lower.
        c.lifestyles[0].months = 2;
        assert!(pass_month(&rules, &mut c, &hits(1)).is_err());
    }

    #[test]
    fn a_traveler_rolls_points_each_month() {
        let (rules, mut c) = living(&["lifestyle/traveler"]);
        let points = |points| {
            rolled(HomeRolls {
                points,
                ..HomeRolls::default()
            })
        };
        assert!(pass_month(&rules, &mut c, &Month::default()).is_err());
        assert!(pass_month(&rules, &mut c, &points(7)).is_err());
        pass_month(&rules, &mut c, &points(5)).unwrap();
        assert_eq!(c.lifestyles[0].rolled, 5);
        assert_eq!(log(&rules, &c), ["Rent of Traveler (-3000 nuyen)"]);
        c.lifestyles[0].id = "lifestyle/low".into();
        assert!(pass_month(&rules, &mut c, &points(5)).is_err());
    }

    #[test]
    fn hunting_and_gremlins_change_the_comforts_for_a_month() {
        let (rules, mut c) = living(&["lifestyle/low"]);
        // Comforts 2, at most 3.
        let home = &mut c.lifestyles[0];
        home.options = vec!["lifestyle-option/household-gremlins-2".into()];
        let mut hunting = EntertainmentPick::new("entertainment/hunting-gathering".into());
        hunting.points = Some(4);
        home.entertainments = vec![hunting];
        let month = |hunting, glitch, gremlins| {
            rolled(HomeRolls {
                hunting,
                glitch,
                gremlins,
                ..HomeRolls::default()
            })
        };
        for (hits, glitch, gremlins, now) in [
            (0, None, 1, 2),
            (2, None, 4, 2),
            (4, None, 4, 3),
            (4, None, 5, 1),
            (3, Some(Glitch::Normal), 1, 2),
            (0, Some(Glitch::Critical), 1, 0),
            (0, Some(Glitch::Critical), 6, 0),
        ] {
            pass_month(&rules, &mut c, &month(hits, glitch, gremlins)).unwrap();
            let home = &c.lifestyles[0];
            let level = home.level_now(&rules, LifestyleCategory::Comforts);
            assert_eq!(level, now, "{hits} {glitch:?} {gremlins}");
            assert_eq!(i16::from(c.fatigue(&rules, home).damage), 6 - 2 * now);
        }
        let read = Character::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(read, c);
        let before = c.clone();
        for wrong in [
            month(5, None, 1),
            month(1, Some(Glitch::Critical), 1),
            month(1, None, 0),
        ] {
            assert!(pass_month(&rules, &mut c, &wrong).is_err(), "{wrong:?}");
        }
        assert_eq!(c, before);
        set_lifestyle(&rules, &mut c, 0, "lifestyle/middle".into());
        assert_eq!(c.lifestyles[0].comforts_change, 0);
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
        pass_month(&rules, &mut c, &Month::default()).unwrap();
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
    fn income_comes_unless_it_is_withheld() {
        let (rules, mut c) = living(&["lifestyle/middle"]);
        let quality = |id: &str, option: &str| QualityPick {
            id: id.into(),
            rating: option.is_empty().then_some(1),
            parts: [("fund".to_owned(), option.to_owned())]
                .into_iter()
                .filter(|(_, option)| !option.is_empty())
                .collect(),
            ..QualityPick::default()
        };
        let withheld = |withheld: &[Income]| Month {
            withheld: withheld.into(),
            ..Month::default()
        };
        assert!(pass_month(&rules, &mut c, &withheld(&[Income::Salary])).is_err());
        c.qualities = vec![quality("quality/day-job", "")];
        c.qualities
            .push(quality("quality/trust-fund", "middle-deal"));
        c.lifestyles[0].months = 2;
        let rolled = |fund_roll| Month {
            fund_roll,
            ..Month::default()
        };
        for wrong in [0, 5, 37] {
            assert!(pass_month(&rules, &mut c, &rolled(wrong)).is_err());
        }
        pass_month(&rules, &mut c, &rolled(20)).unwrap();
        assert_eq!(c.lifestyles[0].months, 2);
        let income = [
            "Salary of the day job (+1000 nuyen)",
            "Money of the trust fund (+5000 nuyen)",
        ];
        assert_eq!(log(&rules, &c), income);
        let read = Character::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(read, c);

        // Then what was paid in advance is used up, and the rent is due after that.
        let none = withheld(&[Income::TrustFund]);
        pass_month(&rules, &mut c, &none).unwrap();
        assert_eq!(c.lifestyles[0].months, 1);
        pass_month(&rules, &mut c, &none).unwrap();
        assert_eq!(
            log(&rules, &c).last().unwrap(),
            "Rent of Middle (-5000 nuyen)"
        );
        let mut rolled = rolled(20);
        rolled.withheld = none.withheld;
        assert!(pass_month(&rules, &mut c, &rolled).is_err());
    }

    #[test]
    fn a_bolt_hole_is_paid_in_months_it_is_used() {
        let (rules, mut c) = living(&["lifestyle/street", "lifestyle/bolt-hole"]);
        let months = |c: &Character| c.lifestyles[1].months;
        pass_month(&rules, &mut c, &Month::default()).unwrap();
        assert_eq!(months(&c), 1);
        // First what was paid in advance, then it is due like any other.
        pass_month(&rules, &mut c, &using(&[1])).unwrap();
        assert_eq!(months(&c), 0);
        assert_eq!(bills(&rules, &c, &Month::default()).rent, []);
        assert_eq!(bills(&rules, &c, &using(&[1])).rent, [(1, 1000)]);
        pass_month(&rules, &mut c, &using(&[1])).unwrap();
        assert_eq!(months(&c), 0);
        assert_eq!(log(&rules, &c)[1..], ["Rent of Bolt Hole (-1000 nuyen)"]);
        pass_month(
            &rules,
            &mut c,
            &Month {
                used: vec![1],
                ..missed(1, 6, 0)
            },
        )
        .unwrap();
        assert_eq!(c.lifestyles[1].owed, 1000);
        assert!(pass_month(&rules, &mut c, &using(&[0])).is_err());
        assert!(pass_month(&rules, &mut c, &missed(1, 6, 0)).is_err());
    }

    #[test]
    fn missed_rent_is_owed_until_the_dice_fail() {
        let (rules, mut c) = living(&["lifestyle/middle", "lifestyle/low"]);
        // The first month is lost only at a 1.
        pass_month(&rules, &mut c, &missed(0, 2, 0)).unwrap();
        assert_eq!((c.lifestyles[0].missed, c.lifestyles[0].owed), (1, 5000));
        // A month paid resets the count, not what is owed.
        let mut paid = c.clone();
        pass_month(&rules, &mut paid, &Month::default()).unwrap();
        assert_eq!(
            (paid.lifestyles[0].missed, paid.lifestyles[0].owed),
            (0, 5000)
        );

        assert!(pass_month(&rules, &mut c.clone(), &missed(0, 2, 10_001)).is_err());
        assert!(pass_month(&rules, &mut c.clone(), &missed(0, 3, 1)).is_err());
        pass_month(&rules, &mut c, &missed(0, 2, 6000)).unwrap();
        let primary = &c.lifestyles[0];
        assert_eq!(primary.id, "lifestyle/low");
        assert_eq!((primary.missed, primary.owed, primary.months), (0, 0, 1));
        assert_eq!(owed(&c, None), 6000);

        pass_month(&rules, &mut c, &missed(1, 1, 0)).unwrap();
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
            rent: [missed(1, 5, 0).unpaid.rent, missed(1, 5, 0).unpaid.rent].concat(),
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
            .chain([twice, food, dues].map(without))
        {
            assert!(pass_month(&rules, &mut c, &wrong).is_err(), "{wrong:?}");
        }
        assert_eq!(c, before);
        c.career = None;
        assert!(pass_month(&rules, &mut c, &Month::default()).is_err());
    }

    #[test]
    fn debts_are_paid_back() {
        let (rules, mut c) = living(&["lifestyle/low"]);
        pass_month(&rules, &mut c, &missed(0, 6, 0)).unwrap();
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
        pass_month(&rules, &mut c, &Month::default()).unwrap();
        let hungry = |food| {
            without(Unpaid {
                food: Some(food),
                dues: vec![0],
                ..Unpaid::default()
            })
        };
        pass_month(&rules, &mut c, &hungry(Unfed::Survive)).unwrap();
        assert!(!c.gear[0].dead);
        assert_eq!(c.stricture_drain(), 1);
        pass_month(&rules, &mut c, &hungry(Unfed::Die)).unwrap();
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
