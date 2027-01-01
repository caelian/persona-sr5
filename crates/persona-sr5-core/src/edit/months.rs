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
mod tests;
