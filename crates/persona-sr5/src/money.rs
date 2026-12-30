//! In which currency something is paid or received, as a part of the dialogs that ask for it.

use std::cell::RefCell;

use persona_sr5_core::character::Money;
use persona_sr5_core::rules::{Currency, Rate};

use super::*;

/// What a dialog wants a currency for.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum MoneyFor {
    /// An amount in that currency.
    Amount,
    /// A price in nuyen that can be paid otherwise, for a fee.
    Price,
    /// Nuyen changed into it or back, for a fee.
    Exchange,
}

#[derive(Clone, PartialEq)]
enum Choice {
    Nuyen,
    Of(Picked),
    /// The one named in the text field.
    New,
}

/// The lines that choose a currency: a menu, and where they are needed the name, rate and fee.
#[derive(Clone)]
pub(super) struct CurrencyPicker {
    entity: Entity<Persona>,
    rules: Arc<Rules>,
    character: Rc<Character>,
    wanted: MoneyFor,
    chosen: Rc<RefCell<Choice>>,
    name: Entity<InputState>,
    rate: Entity<InputState>,
    fee: Entity<InputState>,
}

/// What was chosen; no currency is nuyen.
#[derive(Clone, Default)]
pub(super) struct Payment {
    pub(super) currency: Option<Picked>,
    /// Named by the player, where no book has one.
    pub(super) rate: Option<Rate>,
    pub(super) fee: u8,
}

impl Payment {
    /// Has the character keep the rate the player named.
    pub(super) fn keep_rate(&self, rules: &Rules, c: &mut Character) -> Result<(), String> {
        match (&self.currency, self.rate) {
            (Some(currency), Some(rate)) => set_rate(rules, c, currency.clone(), rate),
            _ => Ok(()),
        }
    }

    /// Makes the change and pays all it adds to the log.
    pub(super) fn pay(
        &self,
        rules: &Rules,
        c: &mut Character,
        change: impl FnOnce(&mut Character) -> Result<(), String>,
    ) -> Result<(), String> {
        let since = c.career.as_ref().map_or(0, |career| career.log.len());
        self.keep_rate(rules, c)?;
        change(c)?;
        match &self.currency {
            Some(currency) => pay_since(rules, c, since, currency, self.fee),
            None => Ok(()),
        }
    }
}

impl CurrencyPicker {
    /// `None` without rules or a character.
    pub(super) fn new(
        this: &Persona,
        wanted: MoneyFor,
        (present, fee): (Option<&Picked>, u8),
        window: &mut Window,
        cx: &mut Context<Persona>,
    ) -> Option<Self> {
        let rules = this.rules.clone().ok()?;
        let character = this.character.clone()?;
        let chosen = match (present, wanted) {
            (Some(present), _) => Choice::Of(present.clone()),
            (None, MoneyFor::Exchange) => {
                let held = held(&character)
                    .next()
                    .map(|(currency, _)| currency.clone());
                let first = || Some(Picked::listed(&*rules.currencies.first()?.id));
                held.or_else(first).map_or(Choice::New, Choice::Of)
            }
            (None, _) => Choice::Nuyen,
        };
        let mut input = |text: String| cx.new(|cx| InputState::new(window, cx).default_value(text));
        let picker = Self {
            name: input(String::new()),
            rate: input(own_rate(&rules, &character, &chosen)),
            fee: input(fee.to_string()),
            entity: cx.entity(),
            rules,
            character: Rc::new(character),
            wanted,
            chosen: Rc::new(RefCell::new(chosen)),
        };
        Some(picker)
    }

    /// The name of the currency chosen, as far as there is one.
    pub(super) fn label(&self, cx: &App) -> String {
        match &*self.chosen.borrow() {
            Choice::Nuyen => tr!("Nuyen").into(),
            Choice::Of(currency) => picked_name(&self.rules, "currencies", currency),
            Choice::New => match self.name.read(cx).value().trim() {
                "" => tr!("Own currency").into(),
                name => name.into(),
            },
        }
    }

    pub(super) fn rows(&self, cx: &mut App) -> AnyElement {
        let chosen = self.chosen.borrow().clone();
        let label = match chosen {
            Choice::New => tr!("Own currency").into(),
            _ => self.label(cx),
        };
        let items = self.items();
        let menu = self
            .entity
            .update(cx, |_, cx| menu("currency", label, items, cx));
        let left = match &chosen {
            Choice::Of(currency) => {
                let held = held(&self.character).find(|(c, _)| *c == currency);
                Some(held.map_or(0, |(_, left)| left))
            }
            Choice::Nuyen => Some(nuyen_left(&self.rules, &self.character)),
            Choice::New => None,
        };
        let left = left.filter(|_| self.wanted != MoneyFor::Amount);
        let left =
            left.map(|left| note(tr!("{amount} left", amount = with_minus(left, grouped)), cx));
        let menu = div().h_flex().gap_2().child(menu).children(left);
        let mut rows = div()
            .v_flex()
            .gap_2()
            .child(field(tr!("Currency"), menu, cx));
        if chosen == Choice::New {
            rows = rows.child(field(tr!("Name"), Input::new(&self.name), cx));
        }
        if needs_rate(&self.rules, &chosen) {
            rows = rows.child(field(tr!("Worth of 1 nuyen"), Input::new(&self.rate), cx));
        }
        if chosen != Choice::Nuyen && self.wanted != MoneyFor::Amount {
            rows = rows.child(field(tr!("Fee in percent"), Input::new(&self.fee), cx));
        }
        let scrip = listed(&self.rules, &chosen).is_some_and(Currency::is_scrip);
        if scrip && self.wanted == MoneyFor::Price {
            let text = tr!(
                "Only its own corporation takes scrip. Elsewhere, exchange it for nuyen first."
            );
            rows = rows.child(muted(text, cx).text_sm());
        }
        rows.into_any_element()
    }

    /// Nuyen, one of the player's own, those the character has a rate for, and those of the books.
    fn items(&self) -> Vec<(String, MenuAction)> {
        let name = |currency: &Picked| picked_name(&self.rules, "currencies", currency);
        let own = self.character.currencies.iter().map(|r| &r.currency);
        let own = own.filter(|c| c.id().is_none()).cloned();
        let listed = self.rules.currencies.iter();
        let listed = listed.map(|c| Picked::listed(&*c.id));
        let known = own.chain(listed).map(|c| (name(&c), Choice::Of(c)));
        let nuyen = (self.wanted != MoneyFor::Exchange).then_some(Choice::Nuyen);
        let nuyen = nuyen.map(|nuyen| (tr!("Nuyen").to_owned(), nuyen));
        let new = (tr!("Custom…").to_owned(), Choice::New);
        let choices = nuyen.into_iter().chain([new]).chain(known);
        choices
            .map(|(label, choice)| (label, self.choose(choice)))
            .collect()
    }

    fn choose(&self, choice: Choice) -> MenuAction {
        let picker = self.clone();
        Rc::new(move |_, window, cx| {
            let rate = own_rate(&picker.rules, &picker.character, &choice);
            picker
                .rate
                .update(cx, |input, cx| input.set_value(rate, window, cx));
            if choice == Choice::New {
                picker.name.update(cx, |input, cx| input.focus(window, cx));
            }
            *picker.chosen.borrow_mut() = choice.clone();
            window.refresh();
        })
    }

    /// What is chosen, or what is missing or wrong.
    pub(super) fn read(&self, cx: &App) -> Result<Payment, String> {
        let text = |input: &Entity<InputState>| input.read(cx).value().trim().to_owned();
        let chosen = self.chosen.borrow();
        let currency = match &*chosen {
            Choice::Nuyen => return Ok(Payment::default()),
            Choice::Of(currency) => currency.clone(),
            Choice::New => Picked::custom(text(&self.name)),
        };
        let rate = needs_rate(&self.rules, &chosen).then(|| {
            let rate = parse_rate(&text(&self.rate));
            rate.ok_or_else(|| tr!("Enter how much of it 1 nuyen is worth").to_owned())
        });
        let fee = match (self.wanted, text(&self.fee)) {
            (MoneyFor::Amount, _) => 0,
            (_, fee) if fee.is_empty() => 0,
            (_, fee) => {
                let fee = fee.parse().ok().filter(|fee| FEES.contains(fee));
                let (min, max) = (FEES.start(), FEES.end());
                fee.ok_or_else(|| tr!("Fee: from {min} to {max} percent", min, max))?
            }
        };
        let payment = Payment {
            currency: Some(currency),
            rate: rate.transpose()?,
            fee,
        };
        self.with_rate(&payment)?;
        Ok(payment)
    }

    pub(super) fn rules(&self) -> &Rules {
        &self.rules
    }

    /// The character as the dialog found it, but with the rate just named.
    pub(super) fn with_rate(&self, payment: &Payment) -> Result<Character, String> {
        let mut c = Character::clone(&self.character);
        let kept = payment.keep_rate(&self.rules, &mut c);
        kept.map(|()| c).map_err(|why| capitalized(&why))
    }

    /// What the price in nuyen, below zero when paid, comes to: "-213 UCAS dollar"; nothing for
    /// nuyen.
    pub(super) fn priced(&self, price: i32, cx: &App) -> Result<String, String> {
        let payment = self.read(cx)?;
        let Some(currency) = &payment.currency else {
            return Ok(String::new());
        };
        let c = self.with_rate(&payment)?;
        let money = price_in(&self.rules, &c, currency, payment.fee, price)?;
        Ok(money_change(&self.rules, &money))
    }
}

/// Every other currency there is or was, and what is left of it.
fn held(character: &Character) -> impl Iterator<Item = (&Picked, i64)> {
    character.career.iter().flat_map(Career::currencies)
}

fn listed<'a>(rules: &'a Rules, choice: &Choice) -> Option<&'a Currency> {
    let Choice::Of(currency) = choice else {
        return None;
    };
    let mut listed = rules.currencies.iter();
    listed.find(|c| currency.id() == Some(&c.id))
}

/// Whether no book has a rate for it, so that the player names one.
fn needs_rate(rules: &Rules, choice: &Choice) -> bool {
    *choice != Choice::Nuyen && listed(rules, choice).is_none_or(|c| c.per_nuyen.is_none())
}

/// The rate the player named before, as typed.
fn own_rate(rules: &Rules, character: &Character, choice: &Choice) -> String {
    let rate = match choice {
        Choice::Of(currency) => character.rate(rules, currency),
        _ => None,
    };
    rate.map(|rate| decimal(rate.into())).unwrap_or_default()
}

/// A number with a point or comma for its decimals.
fn parse_rate(text: &str) -> Option<Rate> {
    let text = text.replace(',', ".");
    let digits = text.chars().all(|c| c.is_ascii_digit() || c == '.');
    let rate = digits.then(|| text.parse::<f64>().ok()).flatten()?;
    Some(rate.into())
}

/// "+1,800 UCAS dollar"
pub(super) fn money_change(rules: &Rules, money: &Money) -> String {
    currency_change(rules, &money.currency, money.amount.into())
}

fn currency_change(rules: &Rules, currency: &Picked, amount: i64) -> String {
    let sign = if amount > 0 { "+" } else { "" };
    let currency = picked_name(rules, "currencies", currency);
    format!("{sign}{} {currency}", with_minus(amount, grouped))
}

/// What the character has more or less than before of nuyen and all else: "+900¥, +20 Euro".
pub(super) fn money_since(rules: &Rules, before: &Character, after: &Character) -> String {
    let nuyen = nuyen_left(rules, after) - nuyen_left(rules, before);
    let mut others: BTreeMap<&Picked, i64> = held(after).collect();
    for (currency, left) in held(before) {
        *others.entry(currency).or_default() -= left;
    }
    others.retain(|_, change| *change != 0);
    let nuyen = (nuyen != 0 || others.is_empty()).then(|| nuyen_change(nuyen));
    let others = others.into_iter();
    let others = others.map(|(currency, change)| currency_change(rules, currency, change));
    nuyen
        .into_iter()
        .chain(others)
        .collect::<Vec<_>>()
        .join(", ")
}

/// What is left of each other currency, for below the nuyen.
pub(super) fn currency_lines(rules: &Rules, character: &Character, cx: &App) -> Vec<Div> {
    let lines = currencies_left(rules, character);
    let lines = lines.map(|(name, left)| line(name, with_minus(left, grouped), left < 0, cx));
    lines.collect()
}

/// The names of the other currencies the character has or owes, and how much.
pub(super) fn currencies_left(
    rules: &Rules,
    character: &Character,
) -> impl Iterator<Item = (String, i64)> {
    let held = held(character).filter(|(_, left)| *left != 0);
    held.map(|(currency, left)| (picked_name(rules, "currencies", currency), left))
}

/// Asks what is changed into which currency, or back, and for what fee.
pub(super) fn ask_exchange(this: &mut Persona, window: &mut Window, cx: &mut Context<Persona>) {
    let Some(picker) = CurrencyPicker::new(this, MoneyFor::Exchange, (None, 0), window, cx) else {
        return;
    };
    let gives_nuyen = Rc::new(RefCell::new(true));
    let given = {
        let gives_nuyen = gives_nuyen.clone();
        move |text: &str| match parse_nuyen(text) {
            Some(amount) if *gives_nuyen.borrow() => Ok(Given::Nuyen(amount)),
            Some(amount) => Ok(Given::Currency(amount)),
            None => Err(whole_nuyen().to_owned()),
        }
    };
    let make = move |rules: &Rules, c: &mut Character, payment: &Payment, text: &str| {
        let currency = payment.currency.as_ref().ok_or_else(String::new)?;
        payment.keep_rate(rules, c)?;
        exchange(rules, c, currency, given(text)?, payment.fee)
    };
    let (above, read, try_make) = (picker.clone(), picker.clone(), make.clone());
    ask_fields(
        tr!("Exchange money"),
        (
            move |place, cx| {
                (place == 0).then(|| {
                    let sides = vec![(true, tr!("Nuyen").into()), (false, above.label(cx).into())];
                    let choose = choosing(&gives_nuyen, |gives: &mut bool, to: &bool| *gives = *to);
                    let sides = radio_row("exchange-from", sides, *gives_nuyen.borrow(), choose);
                    let rows = div().v_flex().gap_2().child(above.rows(cx));
                    let rows = rows.child(field(tr!("Give"), sides, cx));
                    rows.into_any_element()
                })
            },
            [(tr!("Amount"), "")],
        ),
        [tr!("Exchange")],
        move |[text], cx| {
            let payment = match read.read(cx) {
                Ok(_) if text.is_empty() => return Some(Ok(String::new())),
                Ok(payment) => payment,
                Err(why) => return Some(Err(why)),
            };
            let mut after = Character::clone(&read.character);
            let made = try_make(&read.rules, &mut after, &payment, text);
            Some(match made {
                Ok(()) => {
                    let entry = after.career.as_ref().and_then(|career| career.log.last());
                    let money = entry.and_then(|e| Some((e.nuyen, e.money.as_ref()?)));
                    Ok(money.map_or(String::new(), |(nuyen, money)| {
                        let nuyen = nuyen_change(nuyen.into());
                        format!("{nuyen}, {}", money_change(&read.rules, money))
                    }))
                }
                Err(why) => Err(capitalized(&why)),
            })
        },
        window,
        cx,
        move |this, _, cx, _, [text]| {
            if let Ok(payment) = picker.read(cx) {
                // Only what the dialog accepts gets here.
                edit_with_rules(this, cx, |r, c| drop(make(r, c, &payment, &text)));
            }
        },
    );
}

/// Asks in which currency the price of an entry of the log was paid or received.
pub(super) fn ask_pay_in(
    this: &mut Persona,
    place: usize,
    window: &mut Window,
    cx: &mut Context<Persona>,
) {
    let career = this.character.as_ref().and_then(|c| c.career.as_ref());
    let Some(entry) = career.and_then(|career| career.log.get(place)) else {
        return;
    };
    let price = entry.price();
    let present = entry.money.as_ref();
    let present = present.map_or((None, 0), |m| (Some(&m.currency), m.fee));
    let Some(picker) = CurrencyPicker::new(this, MoneyFor::Price, present, window, cx) else {
        return;
    };
    let title = match price < 0 {
        true => tr!("What was it paid in?"),
        false => tr!("What did it bring?"),
    };
    let (above, read) = (picker.clone(), picker.clone());
    ask_fields(
        title,
        (move |_, cx| Some(above.rows(cx)), []),
        [tr!("Apply")],
        move |[], cx| {
            let text = read.priced(price, cx);
            Some(text.map(|text| match text.is_empty() {
                true => nuyen_change(price.into()),
                false => text,
            }))
        },
        window,
        cx,
        move |this, _, cx, _, []| {
            let Ok(payment) = picker.read(cx) else {
                return;
            };
            edit_with_rules(this, cx, |r, c| {
                // Only what the dialog accepts gets here.
                let kept = payment.keep_rate(r, c);
                let currency = payment.currency.as_ref();
                drop(kept.and_then(|()| pay_in(r, c, place, currency, payment.fee)));
            });
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_is_a_number_with_decimals() {
        let read = |text| parse_rate(text).map(f64::from);
        assert_eq!([read("2.5"), read("0,9")], [Some(2.5), Some(0.9)]);
        for wrong in ["", ".", "-1", "1e5", "inf", "NaN", "1.000,5"] {
            assert_eq!(read(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn only_currencies_without_a_printed_rate_ask_for_one() {
        let (rules, mut c) = rules_and_human();
        let of = |id: &str| Choice::Of(Picked::listed(id));
        let proteus = of("currency/proteus-scrip");
        assert!(!needs_rate(&rules, &Choice::Nuyen));
        assert!(!needs_rate(&rules, &of("currency/euro")));
        assert!(needs_rate(&rules, &proteus) && needs_rate(&rules, &Choice::New));
        assert_eq!(own_rate(&rules, &c, &proteus), "");
        set_rate(
            &rules,
            &mut c,
            Picked::listed("currency/proteus-scrip"),
            2.5.into(),
        )
        .unwrap();
        assert_eq!(own_rate(&rules, &c, &proteus), "2.5");
    }

    #[test]
    fn a_purchase_and_its_rate_are_one_change() {
        let (rules, mut c) = rules_and_human();
        c.career = Some(Career::new(c.clone()));
        let chips = Picked::custom("Barter chips");
        let payment = Payment {
            currency: Some(chips.clone()),
            rate: Some(2.0.into()),
            fee: 10,
        };
        let start = nuyen_left(&rules, &c);
        let knife = rules.gear.iter().find(|g| g.id == "weapon/knife");
        let knife = persona_sr5_core::edit::gear::new_pick(knife.unwrap());
        let buy = |c: &mut Character| {
            c.change_in_play(&rules, InPlay::Paid(100), |c| c.gear.push(knife));
            Ok(())
        };
        payment.pay(&rules, &mut c, buy).unwrap();
        assert_eq!(nuyen_left(&rules, &c), start);
        assert_eq!(held(&c).collect::<Vec<_>>(), [(&chips, -220)]);
        assert_eq!(known_rate(&rules, &c, &chips), Ok(2.0.into()));
        // Taken back, it says what returns.
        let gone = |_: &Rules, c: &mut Character| c.gear.clear();
        let back = Deal::of(&rules, &c, &gone).unwrap().back;
        assert_eq!(back.as_deref(), Some("+220 Barter chips"));
    }
}
