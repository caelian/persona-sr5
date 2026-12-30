//! What goods cost or bring in play, asked with each purchase and sale.

use super::*;

/// The highest share of the list price the stepper goes to, in percent: more brings no more dice
/// (Core p.418 / GRW p.420).
const HIGHEST: u32 = 400;

/// What a buyer offers before anyone haggles, in percent (Core p.418 / GRW p.420).
const OFFERED: u32 = 25;

/// A change of goods that needs an amount or a reason.
#[derive(Debug, PartialEq)]
pub(super) struct Deal {
    /// Else it goes.
    buys: bool,
    /// By the list; 0 for goods that have no price to go by.
    list: u32,
    /// The amount to start with; nothing where the books name none.
    start: Option<u32>,
    /// It can be sold, and not just be used up.
    sells: bool,
    /// The money it brings when it takes back what is in the log.
    pub(super) back: Option<String>,
    /// Implants go, but not the loss of Essence.
    leaves_hole: bool,
}

impl Deal {
    /// `None` when there is nothing to ask.
    pub(super) fn of(
        rules: &Rules,
        character: &Character,
        set: &dyn Fn(&Rules, &mut Character),
    ) -> Option<Deal> {
        let log = &character.career.as_ref()?.log;
        let mut after = character.clone();
        after.change_in_play(rules, InPlay::Edited, |c| set(rules, c));
        let shorter = after
            .career
            .as_ref()
            .is_some_and(|c| c.log.len() < log.len());
        let back = shorter.then(|| money_since(rules, character, &after));
        let trade = after.trade_since(character, rules);
        if trade.bought > 0 {
            return Some(Deal {
                buys: true,
                list: trade.bought,
                start: Some(trade.bought),
                sells: false,
                back: None,
                leaves_hole: false,
            });
        }
        let mut lost = character.clone();
        lost.change_in_play(rules, InPlay::Given, |c| set(rules, c));
        let leaves_hole = lost.essence_hole(rules) > character.essence_hole(rules);
        let owned = |c: &Character| c.lifestyles.iter().filter(|p| p.permanent).count();
        let sells = trade.gone > 0 || owned(&after) < owned(character);
        let less = after.lifestyle_nuyen(rules) < character.lifestyle_nuyen(rules);
        (sells || less && back.is_some()).then(|| Deal {
            buys: false,
            list: trade.gone,
            start: trade.fenceable.then(|| share(trade.gone, OFFERED)),
            sells,
            back,
            leaves_hole,
        })
    }

    /// The nearest amount above or below at a step of the percentage.
    fn step(&self, amount: u32, up: bool) -> Option<u32> {
        let step = if self.buys { 25 } else { 5 };
        let mut amounts = (0..=HIGHEST / step).map(|n| share(self.list, n * step));
        if up {
            amounts.find(|n| *n > amount)
        } else {
            amounts.rfind(|n| *n < amount)
        }
    }
}

/// So many percent of the amount, rounded.
fn share(amount: u32, percent: u32) -> u32 {
    let share = (u64::from(amount) * u64::from(percent) + 50) / 100;
    u32::try_from(share).unwrap_or(u32::MAX)
}

/// How many percent of the list price it is, rounded.
fn percent(amount: u32, list: u32) -> u64 {
    let list = u64::from(list.max(1));
    (u64::from(amount) * 100 + list / 2) / list
}

/// Asks for the amount, or how else the goods went, and makes the change.
pub(super) fn ask_deal(
    this: &Persona,
    deal: Deal,
    set: Change,
    window: &mut Window,
    cx: &mut Context<Persona>,
) {
    let mut ways = Vec::new();
    let mut about = Vec::new();
    if !deal.buys {
        ways.push((tr!("Lost or used up"), InPlay::Given));
        about.push(tr!("Lost or used up: returns nothing.").to_owned());
    }
    if deal.leaves_hole {
        about.push(
            tr!("Sold or lost, its Essence stays gone until new implants use the room.").to_owned(),
        );
    }
    if let Some(nuyen) = &deal.back {
        ways.push((tr!("Take back"), InPlay::Edited));
        about.push(tr!("Take back: off the log, {nuyen}.", nuyen));
    }
    let (title, take, label) = if deal.buys {
        (tr!("What was paid?"), tr!("Buy"), tr!("Paid"))
    } else {
        (tr!("What happened in play?"), tr!("Sold"), tr!("Received"))
    };
    if !deal.buys && !deal.sells {
        let ways = ways.into_iter();
        let actions = ways.map(|(label, how)| (label, in_play_action(how, set.clone())));
        return ask(title, about, actions.collect(), tr!("Cancel"), window, cx);
    }
    let Some(picker) = CurrencyPicker::new(this, MoneyFor::Price, (None, 0), window, cx) else {
        return;
    };
    let start = deal.start.map(|n| n.to_string()).unwrap_or_default();
    let input = cx.new(|cx| InputState::new(window, cx).default_value(start));
    input.update(cx, |input, cx| {
        input.focus(window, cx);
        input.select_all(window, cx);
    });
    let entity = cx.entity();
    let picker_read = picker.clone();
    let run = Rc::new(move |how: InPlay, window: &mut Window, cx: &mut App| {
        // Nothing is paid for what is lost or taken back.
        let payment = match how {
            InPlay::Paid(_) | InPlay::Sold(_) => picker_read.read(cx).unwrap_or_default(),
            _ => Payment::default(),
        };
        window.close_dialog(cx);
        let set = set.clone();
        let action = settled_action(move |r, c| {
            let change = |c: &mut Character| {
                c.change_in_play(r, how, |c| set(r, c));
                Ok(())
            };
            // Only what the dialog accepts gets here.
            drop(payment.pay(r, c, change));
        });
        entity.update(cx, |this, cx| action(this, window, cx));
    });
    window.open_dialog(cx, move |dialog, _, cx| {
        let text = input.read(cx).value().trim().to_string();
        let amount = parse_nuyen(&text);
        let price = |n: u32| {
            let price = i32::try_from(n).unwrap_or(i32::MAX);
            if deal.buys { -price } else { price }
        };
        let priced = picker.priced(price(amount.unwrap_or(0)), cx);
        let how = amount.filter(|_| priced.is_ok()).map(|n| match deal.buys {
            true => InPlay::Paid(n),
            false => InPlay::Sold(n),
        });
        let button = |label: &'static str, how: Option<InPlay>| {
            let run = run.clone();
            let button = Button::new(label).label(label).disabled(how.is_none());
            button.on_click(move |_, window, cx| {
                if let Some(how) = how {
                    run(how, window, cx)
                }
            })
        };
        let steps = (deal.list > 0).then(|| percent_steps(&deal, amount, &input));
        let typed = div().flex_1().min_w_0().child(Input::new(&input));
        let amounts = div().h_flex().gap_2().child(typed).children(steps);
        let hint = if !text.is_empty() && amount.is_none() {
            div().text_color(cx.theme().danger).child(whole_nuyen())
        } else if deal.list > 0 {
            let list = tr!("List price: {list}", list = nuyen(deal.list));
            muted(list, cx)
        } else {
            div()
        };
        let priced = match priced {
            Ok(text) => muted(text, cx),
            Err(why) => div().text_color(cx.theme().danger).child(why),
        };
        let cancel = Button::new("cancel")
            .label(tr!("Cancel"))
            .on_click(|_, window, cx| window.close_dialog(cx));
        // The main one at the end, like in `ask`.
        let others = ways.iter().rev();
        let others = others.map(|(label, how)| button(label, Some(*how)));
        let footer = DialogFooter::new().child(cancel).children(others);
        let enter = run.clone();
        dialog
            .title(title)
            // The German buttons need more than the usual width.
            .w(px(540.0))
            .child(field(label, amounts, cx))
            .child(hint.h(px(20.0)).text_sm())
            .child(picker.rows(cx))
            .child(priced.h(px(20.0)).text_sm())
            .children(about.iter().map(|line| div().child(line.clone())))
            .footer(footer.child(button(take, how).primary()))
            // Enter in the text box goes to the dialog, not to the button.
            .on_ok(move |_, window, cx| {
                if let Some(how) = how {
                    enter(how, window, cx);
                }
                false
            })
    });
}

/// `-` percentage of the list price `+`; each writes its amount into the `input`.
fn percent_steps(deal: &Deal, amount: Option<u32>, input: &Entity<InputState>) -> Div {
    let present = amount.unwrap_or(0);
    let step = |label: &'static str, to: Option<u32>| {
        let input = input.clone();
        Button::new(label)
            .label(label)
            .small()
            .compact()
            .disabled(to.is_none())
            .on_click(move |_, window, cx| {
                if let Some(to) = to {
                    input.update(cx, |input, cx| input.set_value(to.to_string(), window, cx));
                }
            })
    };
    let shown = amount.map_or("–".to_owned(), |n| format!("{}%", percent(n, deal.list)));
    div()
        .h_flex()
        .flex_none()
        .gap_1()
        .child(step("-", deal.step(present, false)))
        .child(div().w(px(48.0)).text_center().child(shown))
        .child(step("+", deal.step(present, true)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use persona_sr5_core::character::LifestylePick;
    use persona_sr5_core::edit::gear::{buy, new_pick};

    #[test]
    fn the_percentage_steps_to_the_next_amount() {
        let deal = |buys, list| Deal {
            buys,
            list,
            start: None,
            sells: !buys,
            back: None,
            leaves_hole: false,
        };
        let buy = deal(true, 725);
        assert_eq!(buy.step(725, true), Some(906));
        assert_eq!(buy.step(906, false), Some(725));
        assert_eq!(buy.step(800, false), Some(725));
        assert_eq!(buy.step(2900, true), None);
        assert_eq!(percent(906, 725), 125);
        let sale = deal(false, 1000);
        assert_eq!(sale.step(250, true), Some(300));
        assert_eq!(sale.step(0, false), None);
        // Of cheap goods several steps are the same amount.
        assert_eq!(deal(false, 5).step(1, true), Some(2));
    }

    #[test]
    fn goods_are_asked_about_where_nuyen_change_hands() {
        let (rules, mut c) = rules_and_human();
        let pistol = rules.gear.iter().find(|g| g.id == "weapon/ares-predator-v");
        let pistol = new_pick(pistol.unwrap());
        let list = pistol.cost(&rules);
        let buy = |r: &Rules, c: &mut Character| buy(r, c, &vec![], pistol.clone());
        let remove = |_: &Rules, c: &mut Character| c.gear.clear();
        assert_eq!(Deal::of(&rules, &c, &buy), None);
        c.career = Some(Career::new(c.clone()));
        let bought = Deal::of(&rules, &c, &buy).unwrap();
        assert_eq!(
            (bought.buys, bought.start, bought.back),
            (true, Some(list), None)
        );
        c.change_in_play(&rules, InPlay::Paid(900), |c| buy(&rules, c));
        let gone = Deal::of(&rules, &c, &remove).unwrap();
        assert_eq!(
            (gone.buys, gone.sells, gone.back.as_deref()),
            (false, true, Some("+900¥"))
        );
        assert_eq!(gone.start, Some(share(list, 25)));
        let wear = |_: &Rules, c: &mut Character| c.gear[0].stowed = true;
        assert_eq!(Deal::of(&rules, &c, &wear), None);

        // Months are paid by the list; there is only something to ask when one is gone.
        let month = |n| {
            move |_: &Rules, c: &mut Character| {
                c.lifestyles = vec![LifestylePick::new("lifestyle/low".into())];
                c.lifestyles[0].months = n;
            }
        };
        assert_eq!(Deal::of(&rules, &c, &month(1)), None);
        c.change_in_play(&rules, InPlay::Edited, |c| month(1)(&rules, c));
        c.change_in_play(&rules, InPlay::Edited, |c| month(2)(&rules, c));
        let lived = Deal::of(&rules, &c, &month(1)).unwrap();
        assert_eq!(
            (lived.sells, lived.back.as_deref()),
            (false, Some("+2,000¥"))
        );
    }
}
