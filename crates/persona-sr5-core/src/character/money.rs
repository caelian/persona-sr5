//! Money in other currencies than nuyen: its rates, and what the career's log says of it.

use super::*;
use crate::names::picked_name;
use crate::rules::Rate;

/// The rate of a currency for which no book has one.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct OwnRate {
    pub currency: Picked,
    /// How much of it one nuyen is.
    pub per_nuyen: Rate,
}

/// An amount in another currency, with the rate and fee as they were then.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Money {
    pub currency: Picked,
    /// Below zero when paid or lost, fee included.
    pub amount: i32,
    /// How much of it one nuyen was.
    pub per_nuyen: Rate,
    /// In percent.
    #[serde(default, skip_serializing_if = "model::is_zero")]
    pub fee: u8,
    /// The price in nuyen it stands for, below zero when paid; none for a reward or an exchange.
    #[serde(default, skip_serializing_if = "career::is_zero_i32")]
    pub price: i32,
}

/// Up to the most there can be.
pub(crate) fn signed(amount: u32, paid: bool) -> i32 {
    let amount = i32::try_from(amount).unwrap_or(i32::MAX);
    if paid { -amount } else { amount }
}

impl Money {
    /// The same currency, rate and fee for a price in nuyen, below zero when paid.
    pub(crate) fn at_price(self, price: i32) -> Self {
        let nuyen = price.unsigned_abs();
        let amount = match price < 0 {
            true => self.per_nuyen.cost(nuyen, self.fee),
            false => self.per_nuyen.proceeds(nuyen, self.fee),
        };
        Money {
            amount: signed(amount, price < 0),
            price,
            ..self
        }
    }
}

impl Entry {
    /// The price in nuyen, be it paid in another currency; below zero when paid.
    pub fn price(&self) -> i32 {
        self.money.as_ref().map_or(self.nuyen, |m| m.price)
    }

    /// Changes the price, which stays in the currency it was paid in.
    pub(super) fn set_price(&mut self, price: i32) {
        match self.money.take() {
            Some(money) if price != 0 => self.money = Some(money.at_price(price)),
            _ => self.nuyen = price,
        }
    }

    /// Has the price paid in the currency of `money` at its rate and fee, or in nuyen.
    pub(crate) fn pay_in(&mut self, money: Option<Money>) {
        let price = self.price();
        self.nuyen = 0;
        self.money = money;
        self.set_price(price);
    }

    /// Whether it changes nuyen into another currency, or back.
    pub fn is_exchange(&self) -> bool {
        let amount = self.money.as_ref().map_or(0, |m| m.amount);
        self.advance.is_none() && amount.signum() * self.nuyen.signum() < 0
    }
}

impl Career {
    /// What is left of each other currency there ever was, below zero when more was paid.
    pub fn currencies(&self) -> BTreeMap<&Picked, i64> {
        let mut left = BTreeMap::new();
        for money in self.log.iter().filter_map(|e| e.money.as_ref()) {
            *left.entry(&money.currency).or_default() += i64::from(money.amount);
        }
        left
    }

    /// Has the dues just logged paid in their own currency while there is enough of it, to the
    /// unit; else they stay paid in nuyen.
    pub(crate) fn pay_dues_in(&mut self, money: Option<Money>) {
        let left = |money: &Money| self.currencies().get(&money.currency).copied();
        let money = money.filter(|m| left(m).unwrap_or(0) + i64::from(m.amount) >= 0);
        if let (Some(money), Some(entry)) = (money, self.log.last_mut()) {
            entry.nuyen = 0;
            entry.money = Some(money);
        }
    }
}

impl Character {
    /// The dues of a group for a month as paid in their own currency, if that isn't nuyen.
    pub(crate) fn dues_money(&self, rules: &Rules, place: usize) -> Option<Money> {
        let group = self.magical_groups().get(place)?;
        let currency = group.currency.clone()?;
        Some(Money {
            per_nuyen: self.rate(rules, &currency)?,
            currency,
            amount: signed(group.dues_a_month(), true),
            fee: 0,
            price: signed(self.dues_in_nuyen(rules, group), true),
        })
    }

    /// How much of the currency one nuyen is: as printed, else as the player named it.
    pub fn rate(&self, rules: &Rules, currency: &Picked) -> Option<Rate> {
        let listed = rules.currencies.iter();
        let mut listed = listed.filter(|c| currency.id() == Some(&c.id));
        let own = || self.currencies.iter().find(|r| r.currency == *currency);
        let rate = listed.next().and_then(|c| c.per_nuyen);
        rate.or_else(|| Some(own()?.per_nuyen))
            .filter(|r| !r.is_zero())
    }

    /// The dues of the group for a month in nuyen; none while its currency has no rate, which
    /// is an error.
    pub fn dues_in_nuyen(&self, rules: &Rules, group: &MagicalGroup) -> u32 {
        let dues = group.dues_a_month();
        match &group.currency {
            Some(currency) => self.rate(rules, currency).map_or(0, |r| r.worth(dues)),
            None => dues,
        }
    }

    /// Currencies nobody knows or without a rate, and more paid than there was.
    pub(super) fn money_report(&self, rules: &Rules, errors: &mut Vec<Problem>) {
        let log = self.career.iter().flat_map(|c| &c.log);
        let logged = log.filter_map(|e| e.money.as_ref()).map(|m| &m.currency);
        let used = self.currencies.iter().map(|r| &r.currency).chain(logged);
        let dues = self.magical_groups().iter();
        let dues = dues.filter_map(|g| g.currency.as_ref());
        let known = |id: &str| rules.currencies.iter().any(|c| c.id == id);
        for currency in used.chain(dues.clone()).collect::<BTreeSet<_>>() {
            if let Some(id) = currency.id().filter(|id| !known(id)) {
                errors.add(Area::Gear, tr!("unknown currency `{id}`", id));
            }
        }
        for currency in dues.collect::<BTreeSet<_>>() {
            if self.rate(rules, currency).is_none() {
                let currency = picked_name(rules, Category::Currencies, currency);
                errors.add(Area::Magic, tr!("{currency}: needs a rate", currency));
            }
        }
        let left = self.career.iter().flat_map(Career::currencies);
        for (currency, short) in left.filter(|(_, left)| *left < 0) {
            let problem = tr!(
                "{currency}: {short} more paid than there was",
                currency = picked_name(rules, Category::Currencies, currency),
                short = -short
            );
            errors.add(Area::Gear, problem);
        }
    }
}
