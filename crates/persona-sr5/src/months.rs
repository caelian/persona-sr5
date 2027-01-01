//! A month passes: which bills are paid, and what becomes of the others.

use std::cell::RefCell;
use std::ops::RangeInclusive;

use persona_sr5_core::character::{Income, Stricture};
use persona_sr5_core::names::income_name;

use super::*;

/// The German texts need more than the usual width.
const WIDTH: f32 = 560.0;

/// Asks what is paid this month and makes it pass.
pub(super) fn ask_month(this: &mut Persona, window: &mut Window, cx: &mut Context<Persona>) {
    let (Ok(rules), Some(character)) = (this.rules.clone(), this.character.clone()) else {
        return;
    };
    let debts = character.lifestyles.iter();
    let debts = debts.map(|_| cx.new(|cx| InputState::new(window, cx).placeholder("0")));
    let debts: Vec<_> = debts.collect();
    let hits = character.lifestyles.iter();
    let hits = hits.map(|_| cx.new(|cx| InputState::new(window, cx).placeholder("0")));
    let hits: Vec<_> = hits.collect();
    let fund_roll = cx.new(|cx| InputState::new(window, cx).placeholder("0"));
    let Some(picker) = CurrencyPicker::new(this, MoneyFor::Price, (None, 0), window, cx) else {
        return;
    };
    let chosen = Rc::new(RefCell::new(Month::default()));
    let entity = cx.entity();
    window.open_dialog(cx, move |dialog, _, cx| {
        let mut month = chosen.borrow().clone();
        let text = |input: &Entity<InputState>| input.read(cx).value().trim().to_owned();
        let typed = Typed {
            hits: hits.iter().map(text).collect(),
            debts: debts.iter().map(text).collect(),
            fund_roll: text(&fund_roll),
        };
        let (bills, read) = read_month(&mut month, &typed, &rules, &character);
        let mut after = character.clone();
        let payment = read.and_then(|()| picker.read(cx));
        let passed = payment.and_then(|payment| {
            let pass = |c: &mut Character| pass_month(&rules, c, &month);
            payment.pay(&rules, &mut after, pass).map(|()| payment)
        });
        let left = nuyen_left(&rules, &after);
        let summary = match &passed {
            Ok(_) => div()
                .v_flex()
                .child(line(
                    tr!("Nuyen left").into(),
                    signed_nuyen(left),
                    left < 0,
                    cx,
                ))
                .children(currency_lines(&rules, &after, cx)),
            Err(why) => div().text_color(cx.theme().danger).child(why.clone()),
        };
        let uses = used_rows(&rules, &character, &month.used, &chosen);
        let rolls = roll_rows(&rules, &character, &month, &hits, &chosen, cx);
        let unpaid = &month.unpaid;
        let income = income_rows(&rules, &character, &month, &bills, &fund_roll, &chosen, cx);
        let nothing =
            income.is_empty() && bills.rent.is_empty() && bills.food == 0 && bills.dues.is_empty();
        let rows = income
            .into_iter()
            .chain(rent_rows(
                &rules, &character, &bills, unpaid, &debts, &chosen, cx,
            ))
            .chain(food_row(&bills, unpaid, &chosen, cx))
            .chain(dues_rows(&rules, &character, &bills, unpaid, &chosen, cx));
        let rows: Vec<_> = rows.collect();
        let payment = passed.ok();
        let accepted = payment.is_some();
        let entity = entity.clone();
        let pass = Rc::new(move |window: &mut Window, cx: &mut App| {
            window.close_dialog(cx);
            entity.update(cx, |this, cx| {
                // Without one the button is off.
                if let Some(payment) = &payment {
                    try_edit(this, window, cx, |r, c| {
                        payment.pay(r, c, |c| pass_month(r, c, &month))
                    });
                }
            });
        });
        let enter = pass.clone();
        let cancel = Button::new("cancel")
            .label(tr!("Cancel"))
            .on_click(|_, window, cx| window.close_dialog(cx));
        let take = Button::new("pass")
            .label(tr!("Month passes"))
            .primary()
            .disabled(!accepted)
            .on_click(move |_, window, cx| pass(window, cx));
        dialog
            .w(px(WIDTH))
            .title(tr!("A month passes"))
            .children(uses)
            .children(rolls)
            .child(muted(tr!("Take the mark off what is not paid."), cx).text_sm())
            .children(nothing.then(|| div().child(tr!("Nothing is due."))))
            .child(div().v_flex().gap_3().py_2().children(rows))
            .children((!nothing).then(|| picker.rows(cx)))
            .child(div().text_sm().child(summary))
            .footer(DialogFooter::new().child(cancel).child(take))
            .on_ok(move |_, window, cx| {
                if accepted {
                    enter(window, cx);
                }
                false
            })
    });
}

type Chosen = Rc<RefCell<Month>>;

/// The texts typed, trimmed; hits and debts by the place of their home.
struct Typed {
    hits: Vec<String>,
    debts: Vec<String>,
    fund_roll: String,
}

/// Adds what is typed to what is chosen. Returns what is due then, and what is missing or wrong.
fn read_month(
    month: &mut Month,
    typed: &Typed,
    rules: &Rules,
    character: &Character,
) -> (Bills, Result<(), String>) {
    let hits = add_hits(month, rules, character, &typed.hits);
    let fund_dice = month.fund_dice(rules, character);
    // Anything but a number is no valid roll either.
    month.fund_roll = fund_dice.map_or(0, |_| typed.fund_roll.parse().unwrap_or(0));
    let bills = bills(rules, character, month);
    // A home may count as used no more.
    let due = |home: usize| bills.rent.iter().any(|(i, _)| *i == home);
    month.unpaid.rent.retain(|m| due(m.lifestyle));
    let read = hits
        .and_then(|()| check_dice(month, rules, character))
        .and_then(|()| add_debts(&mut month.unpaid, character, &typed.debts));
    (bills, read)
}

/// Asks for each home that is only paid when used whether it was.
fn used_rows(rules: &Rules, character: &Character, used: &[usize], chosen: &Chosen) -> Option<Div> {
    let homes = character.lifestyles.iter().enumerate();
    let homes = homes.filter(|(_, pick)| asks_if_used(rules, pick));
    let rows = homes.map(|(i, pick)| {
        let mut label = tr!(
            "{home} used this month",
            home = lifestyle_label(rules, pick)
        );
        if pick.months > 0 {
            label += &format!(" ({})", tr!("paid in advance"));
        }
        Checkbox::new(SharedString::from(format!("month-used-{i}")))
            .label(label)
            .checked(used.contains(&i))
            .on_click(choosing(chosen, move |c: &mut Month, on: &bool| {
                c.used.retain(|other| *other != i);
                if *on {
                    c.used.push(i);
                }
            }))
    });
    let rows: Vec<_> = rows.collect();
    (!rows.is_empty()).then(|| div().v_flex().gap_3().pb_2().children(rows))
}

/// What is chosen for the home, added when nothing was yet.
fn rolls_of(month: &mut Month, home: usize) -> &mut HomeRolls {
    let place = month.rolls.iter().position(|r| r.lifestyle == home);
    let place = place.unwrap_or_else(|| {
        month.rolls.push(HomeRolls {
            lifestyle: home,
            ..HomeRolls::default()
        });
        month.rolls.len() - 1
    });
    &mut month.rolls[place]
}

/// A critical glitch has no hits.
fn set_hunting(rolls: &mut HomeRolls, hits: u8) {
    rolls.hunting = hits;
    if hits > 0 && rolls.glitch == Some(Glitch::Critical) {
        rolls.glitch = None;
    }
}

fn set_glitch(rolls: &mut HomeRolls, glitch: Option<Glitch>) {
    rolls.glitch = glitch;
    if glitch == Some(Glitch::Critical) {
        rolls.hunting = 0;
    }
}

/// Puts the hits typed to the homes with a test for their rent.
fn add_hits(
    month: &mut Month,
    rules: &Rules,
    character: &Character,
    hits: &[String],
) -> Result<(), String> {
    for (i, pick) in character.lifestyles.iter().enumerate() {
        let used = month.used.contains(&i);
        if month_tests(rules, pick, used).business.is_none() {
            continue;
        }
        rolls_of(month, i).business = match &*hits[i] {
            "" => 0,
            text => text
                .parse()
                .map_err(|_| tr!("Enter the hits as a number").to_owned())?,
        };
    }
    Ok(())
}

/// Asks for the 1D6 in words that need no place in a list.
fn check_dice(month: &Month, rules: &Rules, character: &Character) -> Result<(), String> {
    let missing = character.lifestyles.iter().enumerate().any(|(i, pick)| {
        let tests = month_tests(rules, pick, month.used.contains(&i));
        let rolls = month.rolls_for(i);
        tests.points && rolls.points == 0 || tests.gremlins.is_some() && rolls.gremlins == 0
    });
    match missing {
        true => Err(tr!("Enter the 1D6 rolled for each home").into()),
        false => Ok(()),
    }
}

/// Below each home what is rolled for it every month.
fn roll_rows(
    rules: &Rules,
    character: &Character,
    month: &Month,
    hits: &[Entity<InputState>],
    chosen: &Chosen,
    cx: &App,
) -> Vec<Div> {
    let homes = character.lifestyles.iter().enumerate();
    let rows = homes.filter_map(|(i, pick)| {
        let tests = month_tests(rules, pick, month.used.contains(&i));
        let rolls = month.rolls_for(i);
        let row = |label: &'static str, about: String, control: AnyElement| {
            let control = div().v_flex().gap_1().child(control);
            field(label, control.child(muted(about, cx).text_xs()), cx)
        };
        let numbers = |id: &str, range: RangeInclusive<u8>, now, set: fn(&mut HomeRolls, u8)| {
            let numbers = range.map(|n| (n, n.to_string().into())).collect();
            let id = SharedString::from(format!("month-{id}-{i}"));
            let choose = choosing(chosen, move |c: &mut Month, n: &u8| set(rolls_of(c, i), *n));
            radio_row(id, numbers, now, choose).into_any_element()
        };
        let mut rows = Vec::new();
        if let Some(saves) = tests.business {
            let about = tr!(
                "Charisma + Etiquette (Corporate) [Social]: {nuyen} less rent per hit",
                nuyen = nuyen(saves)
            );
            let input = Input::new(&hits[i]).into_any_element();
            rows.push(row(tr!("Business hits"), about, input));
        }
        if tests.points {
            let dice = numbers("points", 1..=6, rolls.points, |r, n| r.points = n);
            let about = tr!("Lifestyle points this month").into();
            rows.push(row(tr!("Points, 1D6"), about, dice));
        }
        if let Some(Hunting { limit, threshold }) = tests.hunting {
            let about = tr!(
                "Survival + Willpower [{limit}] ({threshold}), without Edge: net hits raise Comforts & Necessities",
                limit,
                threshold
            );
            let hits = numbers("hunting", 0..=limit, rolls.hunting, set_hunting);
            let glitches = vec![
                (None, tr!("No glitch").into()),
                (Some(Glitch::Normal), tr!("Glitch").into()),
                (Some(Glitch::Critical), tr!("Critical glitch").into()),
            ];
            let choose = choosing(chosen, move |c: &mut Month, glitch: &Option<Glitch>| {
                set_glitch(rolls_of(c, i), *glitch);
            });
            let id = SharedString::from(format!("month-glitch-{i}"));
            let glitches = radio_row(id, glitches, rolls.glitch, choose);
            let both = div().v_flex().gap_2().child(hits).child(glitches);
            rows.push(row(tr!("Hunting hits"), about, both.into_any_element()));
        }
        if let Some(levels) = tests.gremlins {
            let about = tr!(
                "At 5 or 6, Comforts & Necessities drops by {levels}",
                levels
            );
            let dice = numbers("gremlins", 1..=6, rolls.gremlins, |r, n| r.gremlins = n);
            rows.push(row(tr!("Gremlins, 1D6"), about, dice));
        }
        (!rows.is_empty()).then(|| {
            let rows = div().v_flex().gap_2().pl_6().children(rows);
            let home = lifestyle_label(rules, pick);
            div().v_flex().gap_2().pb_3().child(home).child(rows)
        })
    });
    rows.collect()
}

/// Puts the debts typed to the homes that are lost.
fn add_debts(unpaid: &mut Unpaid, character: &Character, debts: &[String]) -> Result<(), String> {
    for missed in &mut unpaid.rent {
        if missed.roll == 0 {
            return Err(tr!("Enter the 1D6 rolled for each rent not paid").into());
        }
        let pick = &character.lifestyles[missed.lifestyle];
        if pick.is_lost_at(missed.roll) {
            missed.debt = match &*debts[missed.lifestyle] {
                "" => 0,
                text => parse_nuyen(text).ok_or_else(whole_nuyen)?,
            };
        }
    }
    Ok(())
}

/// The bill or income with a mark while it is paid, and `more` below.
fn bill_row(
    id: String,
    (label, cost): (String, String),
    paid: bool,
    pay: impl Fn(&bool, &mut Window, &mut App) + 'static,
    more: Vec<AnyElement>,
) -> Div {
    let mark = Checkbox::new(SharedString::from(id))
        .label(label)
        .checked(paid)
        .on_click(pay);
    let head = div().h_flex().justify_between().child(mark);
    let more = (!more.is_empty()).then(|| div().v_flex().gap_2().pl_6().children(more));
    div()
        .v_flex()
        .gap_2()
        .child(head.child(cost))
        .children(more)
}

/// What comes in, with a mark unless it is withheld.
fn income_rows(
    rules: &Rules,
    character: &Character,
    month: &Month,
    bills: &Bills,
    fund_roll: &Entity<InputState>,
    chosen: &Chosen,
    cx: &App,
) -> Vec<Div> {
    let salary = (character.salary(rules) > 0).then_some(Income::Salary);
    let fund = character.trust_fund(rules).map(|_| Income::TrustFund);
    let rows = salary.into_iter().chain(fund).map(|income| {
        let comes = !month.withheld.contains(&income);
        let get = choosing(chosen, move |c: &mut Month, comes: &bool| {
            c.withheld.retain(|other| *other != income);
            if !comes {
                c.withheld.push(income);
            }
        });
        let mut more = Vec::new();
        if income == Income::TrustFund && comes {
            let home = character
                .trust_home(rules)
                .map(|i| &character.lifestyles[i]);
            more.extend(home.map(|pick| {
                let text = tr!("Pays for {home}", home = lifestyle_label(rules, pick));
                muted(text, cx).text_sm().into_any_element()
            }));
            more.extend(month.fund_dice(rules, character).map(|dice| {
                let label = tr!("Sum of {dice}D6", dice);
                field(label, Input::new(fund_roll), cx).into_any_element()
            }));
        }
        let nuyen_of = bills.income.iter().find(|(from, _)| *from == income);
        let amount = nuyen_change(nuyen_of.map_or(0, |(_, n)| i64::from(*n)));
        let id = format!("month-income-{income:?}");
        bill_row(id, (income_name(income).into(), amount), comes, get, more)
    });
    rows.collect()
}

fn rent_rows(
    rules: &Rules,
    character: &Character,
    bills: &Bills,
    unpaid: &Unpaid,
    debts: &[Entity<InputState>],
    chosen: &Chosen,
    cx: &App,
) -> Vec<Div> {
    let rows = bills.rent.iter().map(|&(i, rent)| {
        let pick = &character.lifestyles[i];
        let missed = unpaid.rent.iter().find(|m| m.lifestyle == i);
        let pay = choosing(chosen, move |c: &mut Month, paid: &bool| {
            c.unpaid.rent.retain(|m| m.lifestyle != i);
            if !paid {
                c.unpaid.rent.push(MissedRent {
                    lifestyle: i,
                    roll: 0,
                    debt: 0,
                });
            }
        });
        let mut more = Vec::new();
        if let Some(missed) = missed {
            let rolls = (1..=6).map(|n: u8| (n, n.to_string().into())).collect();
            let roll = choosing(chosen, move |c: &mut Month, roll: &u8| {
                let missed = c.unpaid.rent.iter_mut().find(|m| m.lifestyle == i);
                if let Some(missed) = missed {
                    missed.roll = *roll;
                }
            });
            let id = SharedString::from(format!("month-roll-{i}"));
            let rolls = radio_row(id, rolls, missed.roll, roll);
            more.push(field(tr!("1D6 roll"), rolls, cx).into_any_element());
            let lost = missed.roll > 0 && pick.is_lost_at(missed.roll);
            let fate = match (missed.roll, lost) {
                (0, _) => tr!("Above {n}, the rent is only owed", n = pick.missed + 1),
                (_, false) => tr!("The rent is owed for now").into(),
                (_, true) if i == 0 => tr!("Evicted: the lifestyle drops a level").into(),
                (_, true) => tr!("Evicted: the home is lost").into(),
            };
            more.push(muted(fate, cx).text_sm().into_any_element());
            if lost {
                let most = nuyen(pick.owed.saturating_add(rent));
                let about = tr!("What the gamemaster leaves as a debt, at most {most}", most);
                let input = div().v_flex().gap_1().child(Input::new(&debts[i]));
                let input = input.child(note(about, cx));
                more.push(field(tr!("Rent owed"), input, cx).into_any_element());
            }
        }
        let label = tr!("Rent of {home}", home = lifestyle_label(rules, pick));
        let id = format!("month-rent-{i}");
        bill_row(
            id,
            (label, nuyen_change(-i64::from(rent))),
            missed.is_none(),
            pay,
            more,
        )
    });
    rows.collect()
}

fn food_row(bills: &Bills, unpaid: &Unpaid, chosen: &Chosen, cx: &App) -> Option<Div> {
    let pay = choosing(chosen, |c: &mut Month, paid: &bool| {
        c.unpaid.food = (!paid).then_some(Unfed::Survive);
    });
    let fate = unpaid.food.map(|fate| {
        let fates = vec![
            (Unfed::Survive, tr!("Survive").into()),
            (Unfed::Die, tr!("Die").into()),
        ];
        let choose = choosing(chosen, |c: &mut Month, fate: &Unfed| {
            c.unpaid.food = Some(*fate)
        });
        let fates = radio_row("month-unfed", fates, fate, choose);
        field(tr!("The gamemaster decides"), fates, cx).into_any_element()
    });
    let bill = (
        tr!("Food of symbiotes").into(),
        nuyen_change(-i64::from(bills.food)),
    );
    let more = fate.into_iter().collect();
    (bills.food > 0).then(|| {
        let paid = unpaid.food.is_none();
        bill_row("month-food".into(), bill, paid, pay, more)
    })
}

fn dues_rows(
    rules: &Rules,
    character: &Character,
    bills: &Bills,
    unpaid: &Unpaid,
    chosen: &Chosen,
    cx: &App,
) -> Vec<Div> {
    let rows = bills.dues.iter().map(|&(i, dues)| {
        let group = &character.magical_groups()[i];
        let paid = !unpaid.dues.contains(&i);
        let pay = choosing(chosen, move |c: &mut Month, paid: &bool| {
            c.unpaid.dues.retain(|other| *other != i);
            if !paid {
                c.unpaid.dues.push(i);
            }
        });
        let breaks = !paid && group.strictures.contains_key(&Stricture::Dues);
        let breaks = breaks.then(|| {
            let text = tr!(
                "Breaks the stricture {name}",
                name = stricture_name(Stricture::Dues)
            );
            muted(text, cx).text_sm().into_any_element()
        });
        let label = tr!("Dues of {group}", group = group.name);
        let more = breaks.into_iter().collect();
        // Paid in their own currency while there is enough.
        let own = group
            .currency
            .is_some()
            .then(|| dues_amount(rules, group, group.dues_a_month()));
        let dues = nuyen_change(-i64::from(dues));
        let dues = match own {
            Some(own) => format!("-{own} ({dues})"),
            None => dues,
        };
        bill_row(format!("month-dues-{i}"), (label, dues), paid, pay, more)
    });
    rows.collect()
}

#[cfg(test)]
mod tests;
