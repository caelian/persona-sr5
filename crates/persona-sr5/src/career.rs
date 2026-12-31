//! The time in play: what came in and what it bought.

use std::ops::RangeInclusive;

use super::*;

/// Wide enough for the button of the currency in German.
const LAST: f32 = 92.0;

/// The width of the log's Karma and nuyen columns.
const AMOUNT: f32 = 110.0;

/// The least width of Karma and reputation side by side, in German.
const SCORES: f32 = 412.0;

/// The nuyen left, where the Karma came from, and the log.
pub(super) fn career_tab(
    rules: &Rules,
    character: &Character,
    career: &Career,
    cx: &mut Context<Persona>,
) -> Div {
    let (spent, budget) = character.karma_budget(rules);
    let carried = career.karma_carried(rules);
    let karma = [
        (tr!("Left from creation"), carried),
        (tr!("Rewards"), budget - carried),
        (tr!("Spent"), -spent),
    ];
    let karma = karma.map(|(label, n)| (label.to_owned(), signed(n).into_any_element()));
    let karma = titled_lines(tr!("Karma"), karma.into(), cx);
    let columns = || div().h_flex().items_start().gap_8();
    // Below the nuyen where a narrow window would cut them off.
    let scores = columns()
        .flex_1()
        .min_w(px(SCORES))
        .child(karma.flex_1())
        .child(reputation_section(rules, character, cx).flex_1());
    let budgets = columns()
        .flex_wrap()
        .child(nuyen_gauge(rules, character, cx).flex_none().w(px(300.0)))
        .child(scores);
    div()
        .v_flex()
        .gap_6()
        .w_full()
        .max_w(px(PAGE))
        .text_sm()
        .child(budgets)
        .child(log(rules, character, career, cx))
}

/// The scores a character is known by, under their names.
pub(super) fn reputation<'a>(
    rules: &'a Rules,
    character: &'a Character,
) -> [(&'static str, Value<'a>); 3] {
    [
        (tr!("Street Cred"), character.street_cred()),
        (tr!("Notoriety"), character.notoriety(rules)),
        (tr!("Public Awareness"), character.public_awareness(rules)),
    ]
}

/// The scores, and the way to be rid of Notoriety.
fn reputation_section(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let scores = reputation(rules, character).map(|(label, value)| {
        let total = value.total().to_string();
        let of = Breakdown::value(rules, label.into(), total, &value);
        (label.to_owned(), of.button(format!("career-{label}"), cx))
    });
    let clear = Button::new("clear-name")
        .label(tr!("Clear your name…"))
        .small()
        .disabled(!character.can_clear_name(rules))
        .on_click(cx.listener(|_, _, window, cx| ask_clear_name(window, cx)));
    titled_lines(tr!("Reputation"), scores.into(), cx).child(div().h_flex().mt_2().child(clear))
}

fn ask_clear_name(window: &mut Window, cx: &mut Context<Persona>) {
    let clear: MenuAction = Rc::new(|this, _, cx| edit_with_rules(this, cx, clear_name));
    let about = tr!(
        "Gives up {n} Street Cred for good to remove 1 Notoriety.",
        n = CLEARING_COST
    );
    let actions = vec![(tr!("Clear your name"), clear)];
    ask(
        tr!("Clear your name?"),
        vec![about],
        actions,
        tr!("Cancel"),
        window,
        cx,
    );
}

/// The entries, the newest first, down to what creation left.
fn log(rules: &Rules, character: &Character, career: &Career, cx: &mut Context<Persona>) -> Div {
    let add = add_button("reward-add", tr!("Add reward…"), cx, ask_reward);
    let exchange = add_button("exchange", tr!("Exchange…"), cx, ask_exchange);
    let roll = career.starting_dice(rules).map(|dice| {
        let (dice, rolls, present) = (dice.dice, dice.rolls(), career.starting_roll);
        add_button(
            "starting-roll",
            tr!("Enter roll…"),
            cx,
            move |_, window, cx| ask_starting_roll(dice, rolls.clone(), present, window, cx),
        )
    });
    let month = add_button("month", tr!("Month passes…"), cx, ask_month);
    let essence = add_button("essence-loss", tr!("Essence loss…"), cx, ask_essence_loss);
    // In German all five are too wide for a narrow window.
    let buttons = div().h_flex().flex_wrap().justify_end().gap_2p5().py_1();
    let buttons = buttons.children(roll.into_iter().chain([exchange, month, essence, add]));
    let head = list_head(
        tr!("Log"),
        String::new(),
        vec![buttons.into_any_element()],
        cx,
    );
    let amount = |text: String| cell(AMOUNT).flex_none().text_right().child(text);
    let titles = head_row(cx)
        .gap_2p5()
        .pl_2()
        .child(div().flex_1().child(tr!("Entry")))
        .child(amount(tr!("Karma").into()))
        .child(amount(tr!("Nuyen").into()))
        .child(cell(LAST).flex_none());
    let row = |name: String, about: &str, karma: i64, nuyen: i64, cx: &App| {
        // One of the two is often none.
        let shown = |n: i64, text: fn(i64) -> String| (n != 0).then(|| text(n));
        ruled_row(cx)
            .gap_2p5()
            .pl_2()
            .child(name_cell(name, about.into(), false, cx))
            .child(amount(shown(karma, signed).unwrap_or_default()))
            .child(amount(shown(nuyen, nuyen_change).unwrap_or_default()))
    };
    let mut rows = vec![titles];
    let special = character.magic_start(rules).map(|(attribute, _)| attribute);
    let tolls: Vec<_> = career.tolls(rules).zip(career.grades_lost(rules)).collect();
    for (i, (entry, (toll, grades))) in career.log.iter().zip(tolls).enumerate().rev() {
        let money = entry.money.as_ref().map_or(0, |m| m.amount);
        let kind = match entry.advance {
            Some(_) => "",
            None if entry.is_exchange() => "",
            None if entry.drained > Essence::default() => tr!("Loss"),
            None if (entry.karma, entry.nuyen, money) == (0, 0, 0) => tr!("Reputation"),
            None if entry.karma < 0 || entry.nuyen < 0 || money < 0 => tr!("Loss"),
            None => tr!("Reward"),
        };
        let (name, kind) = match entry_label(rules, entry) {
            name if name.is_empty() => (kind.to_owned(), ""),
            name => (name, kind),
        };
        let kind = (!kind.is_empty()).then(|| kind.to_owned());
        let money = entry.money.as_ref().map(|m| money_change(rules, m));
        let about = kind.into_iter().chain(money).chain(reputation_text(entry));
        let about = about.chain(toll_text(toll, special));
        let grades = (grades > 0).then(|| match special {
            Some(Attribute::Resonance) => tr!("Submersion grade -{grades}", grades),
            _ => tr!("Initiate grade -{grades}", grades),
        });
        let about = about.chain(grades);
        let about: Vec<_> = about.chain(entry.training_text()).collect();
        let about = about.join(" · ");
        let mut last = cell(LAST).flex_none();
        // What was bought is given back where it was bought.
        if entry.advance.is_none() {
            let remove = format!("log-{i}-remove");
            last = last.child(remove_button(remove, cx, move |this, _, cx| {
                edit_with_rules(this, cx, |r, c| remove_reward(r, c, i))
            }));
        } else if entry.price() != 0 {
            let change = Button::new(SharedString::from(format!("log-{i}-currency")))
                .label(tr!("Currency…"))
                .small()
                .compact()
                .on_click(cx.listener(move |this, _, w, cx| ask_pay_in(this, i, w, cx)));
            last = last.child(change);
        }
        let row = row(name, &about, entry.karma.into(), entry.nuyen.into(), cx);
        rows.push(row.child(last));
    }
    let start = row(
        tr!("Left from creation").into(),
        "",
        career.karma_carried(rules),
        career.nuyen_carried(rules),
        cx,
    );
    if let Some(dice) = career.starting_dice(rules) {
        let about = match career.starting_roll {
            0 => tr!("Not rolled yet").to_owned(),
            _ => starting_dice_text(dice),
        };
        let nuyen = career.starting_nuyen(rules).into();
        let row = row(tr!("Starting nuyen").into(), &about, 0, nuyen, cx);
        rows.push(row.child(cell(LAST).flex_none()));
    }
    rows.push(start.child(cell(LAST).flex_none()));
    div().v_flex().child(head).children(rows)
}

/// "Essence -0.5 · Magic -1"; the points only for who has the `special` attribute.
fn toll_text(toll: Toll, special: Option<Attribute>) -> Option<String> {
    let Toll { essence, points } = toll;
    if essence == Essence::default() {
        return None;
    }
    let special = special.filter(|_| points > 0);
    let points = special.map(|a| format!(" · {} -{points}", attribute_name(a)));
    let text = format!("{} -{essence}", tr!("Essence"));
    Some(text + &points.unwrap_or_default())
}

/// "+5", "-20" or "0".
fn signed(n: i64) -> String {
    match n {
        0 => n.to_string(),
        _ => format!("{n:+}"),
    }
}

/// "+3,000¥"
pub(super) fn nuyen_change(amount: i64) -> String {
    let sign = if amount > 0 { "+" } else { "" };
    format!("{sign}{}", signed_nuyen(amount))
}

/// Asks what the dice for the starting nuyen added up to.
fn ask_starting_roll(
    dice: u8,
    rolls: RangeInclusive<u8>,
    present: u8,
    window: &mut Window,
    cx: &mut Context<Persona>,
) {
    let present = Some(present).filter(|n| *n > 0);
    let present = present.map(|n| n.to_string()).unwrap_or_default();
    let allowed = rolls.clone();
    ask_in(
        tr!("Starting nuyen: sum of {dice}D6", dice),
        &present,
        tr!("Enter"),
        move |text| {
            let fits = text.is_empty() || read_roll(text, &allowed).is_some();
            let (min, max) = (allowed.start(), allowed.end());
            (!fits).then(|| Err(tr!("From {min} to {max}", min, max)))
        },
        window,
        cx,
        move |this, _, cx, text| {
            if let Some(roll) = read_roll(&text, &rolls) {
                this.edit(cx, |c| set_starting_roll(c, roll));
            }
        },
    );
}

/// The sum typed, or 0 to take the roll back.
fn read_roll(text: &str, rolls: &RangeInclusive<u8>) -> Option<u8> {
    text.parse().ok().filter(|n| *n == 0 || rolls.contains(n))
}

/// Asks for the Karma, money and reputation of a reward or loss and logs it.
fn ask_reward(this: &mut Persona, window: &mut Window, cx: &mut Context<Persona>) {
    let Some(picker) = CurrencyPicker::new(this, MoneyFor::Amount, (None, 0), window, cx) else {
        return;
    };
    let (above, read) = (picker.clone(), picker.clone());
    ask_fields(
        tr!("Add reward"),
        (
            // Above the amount.
            move |place, cx| (place == 1).then(|| above.rows(cx)),
            [
                (tr!("Karma"), ""),
                (tr!("Amount"), ""),
                (tr!("Street Cred"), ""),
                (tr!("Notoriety"), ""),
                (tr!("Public Awareness"), ""),
                (tr!("What for"), ""),
            ],
        ),
        [tr!("Add")],
        move |texts, cx| {
            let payment = read.read(cx);
            let reward = payment.and_then(|payment| {
                let c = read.with_rate(&payment)?;
                read_reward(read.rules(), &c, &payment, texts)
            });
            Some(reward.map(|(_, text)| text))
        },
        window,
        cx,
        move |this, _, cx, _, texts| {
            let Ok(payment) = picker.read(cx) else {
                return;
            };
            edit_with_rules(this, cx, |r, c| {
                // Only what the dialog accepts gets here.
                if payment.keep_rate(r, c).is_ok()
                    && let Ok((reward, _)) = read_reward(r, c, &payment, &texts)
                {
                    add_reward(c, reward);
                }
            });
        },
    );
}

/// Asks how much Essence was lost by other means than an implant and logs it.
fn ask_essence_loss(this: &mut Persona, window: &mut Window, cx: &mut Context<Persona>) {
    let (Ok(rules), Some(character)) = (&this.rules, &this.character) else {
        return;
    };
    let (rules, character) = (rules.clone(), character.clone());
    ask_fields(
        tr!("Essence loss"),
        (|_, _| None, [(tr!("Essence"), ""), (tr!("Cause"), "")]),
        [tr!("Enter")],
        move |texts, _| {
            let typed = texts.iter().any(|text| !text.is_empty());
            typed.then(|| read_essence_loss(&rules, &character, texts).map(|(_, text)| text))
        },
        window,
        cx,
        |this, _, cx, _, texts| {
            edit_with_rules(this, cx, |r, c| {
                // Only what the dialog accepts gets here.
                if let Ok((after, _)) = read_essence_loss(r, c, &texts) {
                    *c = after;
                }
            });
        },
    );
}

/// The character after the loss typed, and what it takes; or what is wrong with it.
fn read_essence_loss(
    rules: &Rules,
    character: &Character,
    [essence, note]: &[String; 2],
) -> Result<(Character, String), String> {
    let essence = parse_decimal(essence)
        .ok_or_else(|| tr!("A number such as {example}", example = decimal(0.5)))?;
    let mut after = character.clone();
    lose_essence(rules, &mut after, essence.into(), note.clone())?;
    let special = after.magic_start(rules).map(|(attribute, _)| attribute);
    let toll = after.career.iter().flat_map(|c| c.tolls(rules)).last();
    let text = toll.and_then(|toll| toll_text(toll, special));
    Ok((after, text.unwrap_or_default()))
}

/// The reward typed, and how it is understood; or what is wrong with it.
fn read_reward(
    rules: &Rules,
    character: &Character,
    payment: &Payment,
    texts: &[String; 6],
) -> Result<(LogEntry, String), String> {
    let [amounts @ .., note] = texts;
    let amounts = amounts.each_ref().map(|text| parse_change(text));
    let [
        Some(karma),
        Some(amount),
        Some(street_cred),
        Some(notoriety),
        Some(public_awareness),
    ] = amounts
    else {
        return Err(tr!("Whole numbers only, with a minus for a loss").into());
    };
    let currency = payment.currency.clone().filter(|_| amount != 0);
    let money = currency.map(|currency| {
        let sum = Sum { currency, amount };
        reward_money(rules, character, &sum)
    });
    let money = money.transpose()?;
    let reward = LogEntry {
        note: note.clone(),
        karma,
        nuyen: if money.is_some() { 0 } else { amount },
        money,
        street_cred,
        notoriety,
        public_awareness,
        ..LogEntry::default()
    };
    if amounts == [Some(0); 5] && texts.iter().any(|text| !text.is_empty()) {
        return Err(tr!("Enter Karma, money or reputation").into());
    }
    let karma = (karma != 0).then(|| {
        let karma = signed(karma.into());
        tr!("{karma} Karma", karma)
    });
    let nuyen = (reward.nuyen != 0).then(|| nuyen_change(reward.nuyen.into()));
    let money = reward.money.as_ref().map(|m| money_change(rules, m));
    let text = karma.into_iter().chain(nuyen).chain(money);
    let text: Vec<_> = text.chain(reputation_text(&reward)).collect();
    Ok((reward, text.join(", ")))
}

/// The whole amount typed, below zero with a minus; none is 0.
fn parse_change(text: &str) -> Option<i32> {
    if text.is_empty() {
        return Some(0);
    }
    let (sign, digits) = match text.strip_prefix('-') {
        Some(digits) => (-1, digits),
        None => (1, text),
    };
    let amount = i32::try_from(parse_nuyen(digits)?).ok()?;
    Some(sign * amount)
}

/// What a change in play can have been that took no Karma.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Free {
    Never,
    /// What goes was lost.
    Lost,
    /// What comes is the gamemaster's gift.
    Given,
}

/// A `rules_action` that first asks how it came about in play, where that makes a difference:
/// taken back, paid for or `free`; of goods, for how many nuyen.
pub(super) fn played_action(
    free: Free,
    set: impl Fn(&Rules, &mut Character) + 'static,
) -> MenuAction {
    let set: Change = Rc::new(set);
    Rc::new(move |this, window, cx| {
        let (Ok(rules), Some(character)) = (&this.rules, &this.character) else {
            return;
        };
        if let Some(deal) = Deal::of(rules, character, &*set) {
            return ask_deal(this, deal, set.clone(), window, cx);
        }
        let action = |how| in_play_action(how, set.clone());
        let ways = ways_in_play(rules, character, free != Free::Never, &*set);
        if ways.len() < 2 {
            return action(InPlay::Edited)(this, window, cx);
        }
        let mut detail = Vec::new();
        let mut actions = Vec::new();
        for (how, karma, after) in ways {
            let (label, mut about) = match how {
                InPlay::Given if free == Free::Given => (
                    tr!("Given by the gamemaster"),
                    tr!("Given by the gamemaster: costs nothing.").to_owned(),
                ),
                InPlay::Given => (
                    tr!("Lost in play"),
                    tr!("Lost in play: costs nothing and returns nothing.").to_owned(),
                ),
                _ if karma < 0 && free == Free::Lost => {
                    (tr!("Buy off"), tr!("Buy off: {n} Karma.", n = -karma))
                }
                _ if karma < 0 => (tr!("Pay Karma"), tr!("Pay Karma: {n} Karma.", n = -karma)),
                _ if karma > 0 => (
                    tr!("Take back"),
                    tr!("Take back: off the log, {karma} Karma return.", karma),
                ),
                _ => (
                    tr!("Take back"),
                    tr!("Take back: off the log, as if it never was.").to_owned(),
                ),
            };
            if let Some(lost) = new_loss(character, &after) {
                about = format!("{about} {}.", lost_for_good(lost));
            }
            detail.push(about);
            actions.push((label, action(how)));
        }
        let title = tr!("What happened in play?");
        ask(title, detail, actions, tr!("Cancel"), window, cx);
    })
}

/// An edit whose way in play is still to be settled.
pub(super) type Change = Rc<dyn Fn(&Rules, &mut Character)>;

/// The change as what it was in play.
pub(super) fn in_play_action(how: InPlay, set: Change) -> MenuAction {
    settled_action(move |r, c| c.change_in_play(r, how, |c| set(r, c)))
}

/// How the change can have come about in play, each with the Karma it brings and what it leaves;
/// only those that differ in that.
fn ways_in_play(
    rules: &Rules,
    character: &Character,
    free: bool,
    set: &dyn Fn(&Rules, &mut Character),
) -> Vec<(InPlay, i64, Character)> {
    if character.career.is_none() {
        return Vec::new();
    }
    let left = |c: &Character| karma_left(rules, c);
    let mut ways: Vec<(InPlay, i64, Character)> = Vec::new();
    for how in [InPlay::Edited, InPlay::Bought, InPlay::Given] {
        let mut after = character.clone();
        after.change_in_play(rules, how, |c| set(rules, c));
        let karma = left(&after) - left(character);
        let fits = match how {
            InPlay::Edited => true,
            InPlay::Bought => karma < 0,
            _ => free,
        };
        if fits && ways.iter().all(|(_, _, other)| *other != after) {
            ways.push((how, karma, after));
        }
    }
    ways
}

/// What broken strictures take for good, if the change left their group.
fn new_loss<'a>(before: &Character, after: &'a Character) -> Option<&'a BTreeMap<Attribute, u8>> {
    let logged = before.career.as_ref()?.log.len();
    after.career.as_ref()?.log.get(logged..)?.last()?.lost()
}

pub(super) fn karma_left(rules: &Rules, character: &Character) -> i64 {
    let (spent, budget) = character.karma_budget(rules);
    budget - spent
}

/// Starts the career, or goes back to creation once it has.
pub(super) fn career_section(
    character: &Character,
    errors: bool,
    cx: &mut Context<Persona>,
) -> Div {
    let (about, button) = if let Some(career) = &character.career {
        let entries = career.log.len();
        let back = add_button(
            "career-end",
            tr!("Back to creation…"),
            cx,
            move |_, w, cx| ask_end(entries, w, cx),
        );
        let about = tr!("In play. What creation decided stays as it was.");
        (about, back)
    } else {
        let start = Button::new("career-start")
            .label(tr!("Start career…"))
            .small()
            .disabled(errors)
            .on_click(cx.listener(|this, _, window, cx| ask_start(this, window, cx)));
        let about = if errors {
            tr!("Fix the errors before the career starts.")
        } else {
            tr!("Ends creation: from then on the character learns with the Karma earned in play.")
        };
        (about, div().h_flex().child(start))
    };
    div()
        .v_flex()
        .mt_4()
        .gap_2()
        .child(heading(tr!("Career"), cx))
        .child(muted(about, cx).text_sm())
        .child(button)
}

/// Shows what is left of creation before its limits and points are gone.
fn ask_start(this: &mut Persona, window: &mut Window, cx: &mut Context<Persona>) {
    let (Ok(rules), Some(character)) = (&this.rules, &this.character) else {
        return;
    };
    let warnings = character.problems(rules).warnings.into_iter();
    let warnings = warnings.map(|p| capitalized(&with_names(rules, &p.text)));
    let mut detail: Vec<_> = warnings.collect();
    if !detail.is_empty() {
        detail.insert(0, tr!("Still open, and too late to change in play:").into());
    }
    let start: MenuAction = Rc::new(|this, _, cx| {
        edit_with_rules(this, cx, |r, c| {
            // Without errors, or the button would be off.
            let _ = start_career(r, c);
        });
        this.tab = Tab::Career;
    });
    ask(
        tr!("Start the career?"),
        detail,
        vec![(tr!("Start career"), start)],
        tr!("Cancel"),
        window,
        cx,
    );
}

fn ask_end(entries: usize, window: &mut Window, cx: &mut Context<Persona>) {
    let end: MenuAction = Rc::new(|this, window, cx| {
        this.edit(cx, end_career);
        // Contacts may have come and gone in play.
        this.show_names(window, cx);
    });
    let mut detail = vec![tr!("Everything that changed in play is undone.").to_owned()];
    if entries > 0 {
        detail.push(tr!("Log entries lost: {entries}", entries));
    }
    ask(
        tr!("Go back to creation?"),
        detail,
        vec![(tr!("Back to creation"), end)],
        tr!("Cancel"),
        window,
        cx,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reward_is_read_as_whole_amounts() {
        let (rules, c) = rules_and_human();
        let nuyen = Payment::default();
        let read = |karma: &str, amount: &str, note: &str| {
            let texts = [karma, amount, "", "", "", note].map(str::to_owned);
            let read = read_reward(&rules, &c, &nuyen, &texts);
            read.map(|(reward, text)| ((reward.karma, reward.nuyen), text))
        };
        let both = Ok(((5, 3000), "+5 Karma, +3,000¥".into()));
        assert_eq!(read("5", "3000", "Run"), both);
        assert_eq!(read("-2", "", ""), Ok(((-2, 0), "-2 Karma".into())));
        // Nothing typed yet is nothing wrong.
        assert_eq!(read("", "", ""), Ok(((0, 0), String::new())));
        for (karma, nuyen, note) in [
            ("", "", "Run"),
            ("0", "", ""),
            ("-", "", ""),
            ("5.5", "", ""),
            ("5", "3,000", ""),
            ("", "4000000000", ""),
        ] {
            assert!(read(karma, nuyen, note).is_err(), "{karma} {nuyen}");
        }
        let fame = ["", "", "1", "-1", "2", "On the news"].map(str::to_owned);
        let (reward, text) = read_reward(&rules, &c, &nuyen, &fame).unwrap();
        assert_eq!(text, "+1 Street Cred, -1 Notoriety, +2 Public Awareness");
        assert_eq!(reward.note, "On the news");
        let euro = Payment {
            currency: Some(Picked::listed("currency/euro")),
            ..Payment::default()
        };
        let texts = ["1", "500", "", "", "", ""].map(str::to_owned);
        let (reward, text) = read_reward(&rules, &c, &euro, &texts).unwrap();
        assert_eq!((reward.nuyen, &*text), (0, "+1 Karma, +500 Euro"));
    }

    #[test]
    fn an_essence_loss_is_read_with_what_it_takes() {
        let (rules, mut c) = rules_and_human();
        c.career = Some(Career::new(c.clone()));
        let read = |essence: &str| {
            let texts = [essence, "Vampire"].map(str::to_owned);
            read_essence_loss(&rules, &c, &texts).map(|(_, text)| text)
        };
        for text in ["0.5", "0,5"] {
            assert_eq!(read(text).as_deref(), Ok("Essence -0.5"));
        }
        assert!(read("6").is_ok());
        for text in ["", "0", "-1", "6.1", "x"] {
            assert!(read(text).is_err(), "{text}");
        }
    }

    #[test]
    fn a_roll_is_what_the_dice_can_add_up_to() {
        let read = |text| read_roll(text, &(3..=18));
        assert_eq!(
            [read("3"), read("18"), read("0")],
            [Some(3), Some(18), Some(0)]
        );
        assert_eq!([read("2"), read("19"), read("x"), read("")], [None; 4]);
    }

    #[test]
    fn what_went_in_play_is_asked_where_it_matters() {
        let (rules, mut c) = rules_and_human();
        let ways = |c: &Character, goes, set: &dyn Fn(&Rules, &mut Character)| {
            let ways = ways_in_play(&rules, c, goes, set).into_iter();
            ways.map(|(how, karma, _)| (how, karma)).collect::<Vec<_>>()
        };
        let none = |_: &Rules, c: &mut Character| c.qualities.clear();
        let gremlins = |rating| {
            vec![QualityPick {
                id: "quality/gremlins".into(),
                rating: Some(rating),
                ..Default::default()
            }]
        };
        c.qualities = gremlins(1);
        assert_eq!(ways(&c, true, &none), []);
        c.career = Some(Career::new(c.clone()));
        let both = [(InPlay::Edited, -8), (InPlay::Given, 0)];
        assert_eq!(ways(&c, true, &none), both);
        let worse = |_: &Rules, c: &mut Character| c.qualities = gremlins(2);
        assert_eq!(ways(&c, false, &worse), [(InPlay::Edited, 0)]);
        c.change_in_play(&rules, InPlay::Edited, |c| worse(&rules, c));
        let better = |_: &Rules, c: &mut Character| c.qualities = gremlins(1);
        let both = [(InPlay::Edited, 0), (InPlay::Bought, -8)];
        assert_eq!(ways(&c, false, &better), both);
        let warrior = |r: &Rules, c: &mut Character| set_way(r, c, Some("quality/warriors-way"));
        let both = [(InPlay::Edited, -20), (InPlay::Given, 0)];
        assert_eq!(ways(&c, true, &warrior), both);
        // Nothing to ask about what creation gave.
        c.contacts = vec![Contact {
            name: "Fixer".into(),
            connection: 1,
            loyalty: 1,
            role: None,
            notes: String::new(),
        }];
        let lost = |_: &Rules, c: &mut Character| c.contacts.clear();
        assert_eq!(ways(&c, true, &lost), [(InPlay::Edited, 0)]);
        // Only a group that is really left keeps what broken strictures took.
        c.magic = Some(toml::from_str("type = 'magic-type/magician'").unwrap());
        c.attributes.insert(Attribute::Magic, 3);
        let group = "name = 'Lodge'\nstrictures = { deed = true }\npenalties = ['magic-loss']";
        let group = toml::from_str(group).unwrap();
        c.change_in_play(&rules, InPlay::Bought, |c| join_group(c, group));
        let leave = |_: &Rules, c: &mut Character| leave_group(c, 0);
        let ways = ways_in_play(&rules, &c, true, &leave).into_iter();
        let lost = ways.map(|(how, _, after)| (how, new_loss(&c, &after).is_some()));
        let expected = [
            (InPlay::Edited, false),
            (InPlay::Bought, true),
            (InPlay::Given, true),
        ];
        assert_eq!(lost.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn the_career_has_its_tab_in_play() {
        let (rules, mut c) = rules_and_human();
        assert!(!shown_tabs(&rules, &c).contains(&Tab::Career));
        c.career = Some(Career::new(c.clone()));
        assert_eq!(shown_tabs(&rules, &c)[1], Tab::Career);
    }
}
