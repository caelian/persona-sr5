use persona_sr5_core::character::{Career, Character, Money, Picked};
use persona_sr5_core::language::{grouped, nuyen};
use persona_sr5_core::names::picked_name;
use persona_sr5_core::rules::{Category, Rules};
use persona_sr5_core::tr;
use std::collections::BTreeMap;

/// Why `parse_nuyen` takes no other text.
pub(crate) fn whole_nuyen() -> &'static str {
    tr!("Whole numbers only, just the digits")
}

pub(crate) fn nuyen_left(rules: &Rules, character: &Character) -> i64 {
    i64::from(character.nuyen(rules)) - i64::from(character.nuyen_spent(rules))
}

/// The amount as `show` writes it, with a minus below zero.
pub(crate) fn with_minus(amount: i64, show: fn(u32) -> String) -> String {
    let sign = if amount < 0 { "-" } else { "" };
    let amount = u32::try_from(amount.unsigned_abs()).unwrap_or(u32::MAX);
    format!("{sign}{}", show(amount))
}

pub(crate) fn signed_nuyen(amount: i64) -> String {
    with_minus(amount, nuyen)
}

/// "+3,000¥"
pub(crate) fn nuyen_change(amount: i64) -> String {
    let sign = if amount > 0 { "+" } else { "" };
    format!("{sign}{}", signed_nuyen(amount))
}

/// Every other currency there is or was, and what is left of it.
pub(crate) fn currencies_held(character: &Character) -> impl Iterator<Item = (&Picked, i64)> {
    character.career.iter().flat_map(Career::currencies)
}

/// "+1,800 UCAS dollar"
pub(crate) fn money_change(rules: &Rules, money: &Money) -> String {
    currency_change(rules, &money.currency, money.amount.into())
}

fn currency_change(rules: &Rules, currency: &Picked, amount: i64) -> String {
    let sign = if amount > 0 { "+" } else { "" };
    let currency = picked_name(rules, Category::Currencies, currency);
    format!("{sign}{} {currency}", with_minus(amount, grouped))
}

/// What the character has more or less than before of nuyen and all else: "+900¥, +20 Euro".
pub(crate) fn money_since(rules: &Rules, before: &Character, after: &Character) -> String {
    let nuyen = nuyen_left(rules, after) - nuyen_left(rules, before);
    let mut others: BTreeMap<&Picked, i64> = currencies_held(after).collect();
    for (currency, left) in currencies_held(before) {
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

/// The names of the other currencies the character has or owes, and how much.
pub(crate) fn currencies_left(
    rules: &Rules,
    character: &Character,
) -> impl Iterator<Item = (String, i64)> {
    let held = currencies_held(character).filter(|(_, left)| *left != 0);
    held.map(|(currency, left)| (picked_name(rules, Category::Currencies, currency), left))
}

/// In play what goods cost by the list is not what was spent.
pub(crate) fn costs_title(character: &Character) -> &'static str {
    match character.career {
        Some(_) => tr!("List price"),
        None => tr!("Spent"),
    }
}
