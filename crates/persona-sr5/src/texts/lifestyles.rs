use persona_sr5_core::character::{Character, Income, LifestyleCost, LifestylePick};
use persona_sr5_core::language::nuyen;
use persona_sr5_core::names::{counted, display_name, fund_text, income_name, source_label};
use persona_sr5_core::rules::{Category, LifestyleCategory, RUN_FASTER, Rules, StartingNuyen};
use persona_sr5_core::tr;

/// "2,000¥ a month, 3 months".
pub(crate) fn paid_text(pick: &LifestylePick, cost: &LifestyleCost) -> String {
    match pick.permanent {
        true => tr!("permanent").into(),
        false => tr!(
            "{nuyen} a month, {months}",
            nuyen = nuyen(cost.month),
            months = counted(pick.months.into(), tr!("month"), tr!("months"))
        ),
    }
}

/// What costs nuyen every month besides the lifestyles.
pub(crate) fn expenses(rules: &Rules, character: &Character) -> Vec<(String, u32)> {
    let costs = character.upkeep(rules).into_iter();
    let costs = costs.map(|(source, cost)| (source_label(rules, source), cost));
    let groups = character.magical_groups().iter();
    let dues = groups.filter(|g| g.dues > 0).map(|group| {
        let label = tr!("Dues of {group}", group = group.name);
        (label, character.dues_in_nuyen(rules, group))
    });
    costs.chain(dues).collect()
}

/// The same where the label has to say that it is for a month.
pub(crate) fn upkeep(rules: &Rules, character: &Character) -> Vec<(String, u32)> {
    let expenses = expenses(rules, character).into_iter();
    let expenses = expenses.map(|(source, cost)| (tr!("{source}, a month", source), cost));
    expenses.collect()
}

/// What comes in every month.
pub(crate) fn income(rules: &Rules, character: &Character) -> Vec<(String, String)> {
    let salary = Some(character.salary(rules)).filter(|n| *n > 0);
    let salary = salary.map(|n| (Income::Salary, nuyen(n)));
    let fund = character.trust_fund(rules);
    let fund = fund.map(|(fund, _)| (Income::TrustFund, fund_text(fund)));
    let income = salary.into_iter().chain(fund);
    let income = income.map(|(from, n)| (tr!("{source}, a month", source = income_name(from)), n));
    income.collect()
}

/// "3D6 × 60¥".
pub(crate) fn starting_dice_text(start: &StartingNuyen) -> String {
    tr!(
        "{dice}D6 × {nuyen}",
        dice = start.dice,
        nuyen = nuyen(start.times)
    )
}

pub(crate) fn lifestyle_name(rules: &Rules, id: &str) -> String {
    display_name(rules, Category::Lifestyles, id)
}

/// Whether the character's books have levels, points and entertainments (Run Faster p.216).
pub(crate) fn advanced(character: &Character) -> bool {
    character.rules.allows(RUN_FASTER)
}

/// What the level of a category means, in short and in full.
pub(crate) fn category_text(
    rules: &Rules,
    character: &Character,
    pick: &LifestylePick,
    category: LifestyleCategory,
) -> (String, String) {
    match category {
        LifestyleCategory::Comforts => {
            let fatigue = character.fatigue(rules, pick);
            let mut more = match fatigue.from_allergies() {
                0 => String::new(),
                n => tr!(", up to +{n} for allergies", n),
            };
            if pick.comforts_change != 0 {
                let change = format!("{:+}", pick.comforts_change);
                more += &tr!(" · {change} this month", change);
            }
            let mut about = tr!("Damage to resist at the start of a session").to_owned();
            for (source, more) in &fatigue.allergies {
                let source = source_label(rules, *source);
                about.push('\n');
                about += &tr!(
                    "+{more} for {source} if food or surroundings have the allergen",
                    more,
                    source
                );
            }
            (
                tr!("Fatigue {damage}S{more}", damage = fatigue.damage, more),
                about,
            )
        }
        LifestyleCategory::Security => {
            let level = pick.level(rules, category).level.max(0);
            let level = 2 * level;
            let about = [
                tr!("Opposes the Sneaking + Agility of burglars while you are away").to_owned(),
                tr!("Items above Availability {level} draw thieves", level),
            ];
            (
                tr!("{level} dice against burglars", level),
                about.join("\n"),
            )
        }
        LifestyleCategory::Neighborhood => {
            let response = pick.response_time(rules);
            (
                tr!(
                    "{zone} zone, {time}",
                    zone = response.zone,
                    time = response.in_words()
                ),
                tr!("How long security, fire and medical services take to come").into(),
            )
        }
    }
}

/// "+1 point", "2 points"; nothing for none.
pub(crate) fn points_text(points: impl Into<i32>, sign: bool) -> String {
    match points.into() {
        0 => String::new(),
        n => {
            let points = if n.abs() == 1 {
                tr!("point")
            } else {
                tr!("points")
            };
            if sign {
                format!("{n:+} {points}")
            } else {
                format!("{n} {points}")
            }
        }
    }
}
