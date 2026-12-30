//! A month passes: which bills are paid, and what becomes of the others.

use std::cell::RefCell;

use persona_sr5_core::character::Stricture;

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
    let chosen = Rc::new(RefCell::new(Unpaid::default()));
    let chosen_used = Rc::new(RefCell::new(Vec::new()));
    let entity = cx.entity();
    window.open_dialog(cx, move |dialog, _, cx| {
        let used = chosen_used.borrow().clone();
        let bills = bills(&rules, &character, &used);
        let mut unpaid = chosen.borrow().clone();
        // A home may count as used no more.
        let due = |home: usize| bills.rent.iter().any(|(i, _)| *i == home);
        unpaid.rent.retain(|m| due(m.lifestyle));
        let typed = add_debts(&mut unpaid, &character, &debts, cx);
        let mut after = character.clone();
        let passed = typed.and_then(|()| pass_month(&rules, &mut after, &used, &unpaid));
        let left = nuyen_left(&rules, &after);
        let summary = match &passed {
            Ok(()) => line(tr!("Nuyen left").into(), signed_nuyen(left), left < 0, cx),
            Err(why) => div().text_color(cx.theme().danger).child(why.clone()),
        };
        let uses = used_rows(&rules, &character, &used, &chosen_used);
        let nothing = bills.rent.is_empty() && bills.food == 0 && bills.dues.is_empty();
        let rows = rent_rows(&rules, &character, &bills, &unpaid, &debts, &chosen, cx)
            .into_iter()
            .chain(food_row(&bills, &unpaid, &chosen, cx))
            .chain(dues_rows(&character, &bills, &unpaid, &chosen, cx));
        let rows: Vec<_> = rows.collect();
        let accepted = passed.is_ok();
        let entity = entity.clone();
        let pass = Rc::new(move |window: &mut Window, cx: &mut App| {
            window.close_dialog(cx);
            entity.update(cx, |this, cx| {
                // Only what the dialog accepts gets here.
                edit_with_rules(this, cx, |r, c| drop(pass_month(r, c, &used, &unpaid)));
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
            .child(muted(tr!("Take the mark off what is not paid."), cx).text_sm())
            .children(nothing.then(|| div().child(tr!("Nothing is due."))))
            .child(div().v_flex().gap_3().py_2().children(rows))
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

type Chosen = Rc<RefCell<Unpaid>>;

/// Asks for each home that is only paid when used whether it was.
fn used_rows(
    rules: &Rules,
    character: &Character,
    used: &[usize],
    chosen: &Rc<RefCell<Vec<usize>>>,
) -> Option<Div> {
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
            .on_click(choosing(chosen, move |used: &mut Vec<usize>, on: &bool| {
                used.retain(|other| *other != i);
                if *on {
                    used.push(i);
                }
            }))
    });
    let rows: Vec<_> = rows.collect();
    (!rows.is_empty()).then(|| div().v_flex().gap_3().pb_2().children(rows))
}

/// Puts the debts typed to the homes that are lost.
fn add_debts(
    unpaid: &mut Unpaid,
    character: &Character,
    debts: &[Entity<InputState>],
    cx: &App,
) -> Result<(), String> {
    for missed in &mut unpaid.rent {
        if missed.roll == 0 {
            return Err(tr!("Enter the 1D6 rolled for each rent not paid").into());
        }
        let pick = &character.lifestyles[missed.lifestyle];
        if pick.is_lost_at(missed.roll) {
            let text = debts[missed.lifestyle].read(cx).value();
            missed.debt = match text.trim() {
                "" => 0,
                text => parse_nuyen(text).ok_or_else(whole_nuyen)?,
            };
        }
    }
    Ok(())
}

/// The bill with a mark while it is paid, and `more` below.
fn bill_row(
    id: String,
    (label, cost): (String, u32),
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
        .child(head.child(nuyen(cost)))
        .children(more)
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
        let pay = choosing(chosen, move |c: &mut Unpaid, paid: &bool| {
            c.rent.retain(|m| m.lifestyle != i);
            if !paid {
                c.rent.push(MissedRent {
                    lifestyle: i,
                    roll: 0,
                    debt: 0,
                });
            }
        });
        let mut more = Vec::new();
        if let Some(missed) = missed {
            let rolls = (1..=6).map(|n: u8| (n, n.to_string().into())).collect();
            let roll = choosing(chosen, move |c: &mut Unpaid, roll: &u8| {
                let missed = c.rent.iter_mut().find(|m| m.lifestyle == i);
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
        bill_row(id, (label, rent), missed.is_none(), pay, more)
    });
    rows.collect()
}

fn food_row(bills: &Bills, unpaid: &Unpaid, chosen: &Chosen, cx: &App) -> Option<Div> {
    let pay = choosing(chosen, |c: &mut Unpaid, paid: &bool| {
        c.food = (!paid).then_some(Unfed::Survive);
    });
    let fate = unpaid.food.map(|fate| {
        let fates = vec![
            (Unfed::Survive, tr!("Survive").into()),
            (Unfed::Die, tr!("Die").into()),
        ];
        let choose = choosing(chosen, |c: &mut Unpaid, fate: &Unfed| c.food = Some(*fate));
        let fates = radio_row("month-unfed", fates, fate, choose);
        field(tr!("The gamemaster decides"), fates, cx).into_any_element()
    });
    let bill = (tr!("Food of symbiotes").into(), bills.food);
    let more = fate.into_iter().collect();
    (bills.food > 0).then(|| {
        let paid = unpaid.food.is_none();
        bill_row("month-food".into(), bill, paid, pay, more)
    })
}

fn dues_rows(
    character: &Character,
    bills: &Bills,
    unpaid: &Unpaid,
    chosen: &Chosen,
    cx: &App,
) -> Vec<Div> {
    let rows = bills.dues.iter().map(|&(i, dues)| {
        let group = &character.magical_groups()[i];
        let paid = !unpaid.dues.contains(&i);
        let pay = choosing(chosen, move |c: &mut Unpaid, paid: &bool| {
            c.dues.retain(|other| *other != i);
            if !paid {
                c.dues.push(i);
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
        bill_row(format!("month-dues-{i}"), (label, dues), paid, pay, more)
    });
    rows.collect()
}
