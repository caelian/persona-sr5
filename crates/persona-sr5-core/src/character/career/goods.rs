//! What nuyen buys in play: gear and lifestyles.

use std::ptr;

use super::changes::{Thing, changed};
use super::*;

/// What a change of the gear is worth.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Trade {
    /// The list price of what is new.
    pub bought: u32,
    /// The list price of what is gone.
    pub gone: u32,
    /// Something of what is gone has an Availability: only that sells for a share of its price
    /// (Core p.418 / GRW p.420).
    pub fenceable: bool,
}

impl InPlay {
    /// The nuyen that goods bring that are `worth` this much more than before, by the list; an
    /// amount named for them counts only once.
    fn nuyen(&mut self, worth: i64) -> i64 {
        match *self {
            InPlay::Paid(paid) if worth > 0 => {
                *self = InPlay::Given;
                -i64::from(paid)
            }
            InPlay::Sold(got) if worth < 0 => {
                *self = InPlay::Given;
                got.into()
            }
            InPlay::Given => 0,
            _ => -worth.max(0),
        }
    }
}

impl GearPick {
    /// The item without what costs nothing to change.
    fn goods(&self) -> GearPick {
        GearPick {
            detail: None,
            side: None,
            hand: None,
            loaded: Vec::new(),
            modifications: Vec::new(),
            burnout: false,
            bonded: false,
            stowed: false,
            burned: false,
            dead: false,
            taken: None,
            offline: false,
            slaved: false,
            chosen: false,
            persona: false,
            arrangement: None,
            overclocked: None,
            with: self.with.iter().map(GearPick::goods).collect(),
            ..self.clone()
        }
    }
}

/// The innermost item that makes the difference, as before and after, and the one it is in.
pub(crate) fn changed_part<'a>(
    before: &'a GearPick,
    after: &'a GearPick,
) -> (
    Option<&'a GearPick>,
    Option<&'a GearPick>,
    Option<&'a GearPick>,
) {
    let alone = |pick: &GearPick| GearPick {
        with: Vec::new(),
        ..pick.clone()
    };
    if alone(before) == alone(after)
        && let [(old, new)] = changed(&before.with, &after.with, |a, b| a.id == b.id)[..]
    {
        return match (old, new) {
            (Some(old), Some(new)) => {
                let (old, new, host) = changed_part(old, new);
                (old, new, host.or(Some(after)))
            }
            _ => (old, new, Some(after)),
        };
    }
    (Some(before), Some(after), None)
}

impl LifestylePick {
    /// The same for a home.
    fn goods(&self) -> LifestylePick {
        LifestylePick {
            name: String::new(),
            rolled: 1,
            comforts_change: 0,
            missed: 0,
            owed: 0,
            ..self.clone()
        }
    }
}

impl Career {
    /// Logs goods that came, went or changed and are `worth` this much more than before.
    fn trade(&mut self, advance: Advance, worth: i64, how: &mut InPlay) {
        let Some([before, after]) = advance.ends() else {
            return;
        };
        if worth == 0
            && let (Some(old), Some(new)) = (before, after)
        {
            // Only a choice for it: the entry is about the new one.
            let mut entries = self.log.iter_mut().rev().filter_map(|e| e.advance.as_mut());
            let entry = entries.find(|a| a.ends().is_some_and(|[_, after]| after == Some(old)));
            match (entry, new) {
                (Some(Advance::Gear { after, .. }), Thing::Gear(new)) => {
                    *after = Some(Box::new(new.clone()));
                }
                (Some(Advance::Lifestyle { after, .. }), Thing::Lifestyle(new)) => {
                    *after = Some(Box::new(new.clone()));
                }
                _ => {}
            }
            return;
        }
        // What is bought again after it was used up is no loss taken back: the next month has
        // its price.
        if *how == InPlay::Edited && worth < 0 && self.undo(&advance) {
            return;
        }
        let nuyen = how.nuyen(worth);
        self.log.push(Entry {
            nuyen: i32::try_from(nuyen).unwrap_or(if nuyen < 0 { i32::MIN } else { i32::MAX }),
            advance: Some(advance),
            ..Entry::default()
        });
    }
}

impl Character {
    fn goods(&self) -> Vec<GearPick> {
        // What comes with a quality or the like is no purchase.
        let own = self.gear.iter().filter(|p| !p.factory);
        own.map(GearPick::goods).collect()
    }

    /// How much more the new item is worth than the old one, by the list.
    fn worth(&self, rules: &Rules, old: Option<&GearPick>, new: Option<&GearPick>) -> i64 {
        let rigged = |pick: Option<&GearPick>| pick.map(|p| p.is_rigged(rules));
        // What was paid to refit a vehicle doesn't come back with a rigger interface.
        let refitted = old.is_some() && new.is_some() && rigged(old) != rigged(new);
        let cost = |pick: Option<&GearPick>| {
            pick.map_or(0, |p| match refitted {
                true => p.cost(rules),
                false => self.cost_of(rules, p, None),
            })
        };
        i64::from(cost(new)) - i64::from(cost(old))
    }

    /// What of the gear is new or gone since `before`.
    pub fn trade_since(&self, before: &Character, rules: &Rules) -> Trade {
        let mut trade = Trade::default();
        for (old, new) in changed(&before.goods(), &self.goods(), |a, b| a.id == b.id) {
            let worth = self.worth(rules, old, new);
            let sum = u32::try_from(worth.unsigned_abs()).unwrap_or(u32::MAX);
            if worth > 0 {
                trade.bought = trade.bought.saturating_add(sum);
            } else if worth < 0 {
                trade.gone = trade.gone.saturating_add(sum);
                let part = match (old, new) {
                    (Some(old), Some(new)) => changed_part(old, new).0,
                    _ => old,
                };
                let avail = part.map(|p| p.availability(rules));
                trade.fenceable |= avail.is_some_and(|a| a.number > 0 || a.legality.is_some());
            }
        }
        trade
    }

    pub(super) fn log_goods(
        &self,
        before: &Character,
        rules: &Rules,
        career: &mut Career,
        mut how: InPlay,
    ) {
        for (old, new) in changed(&before.goods(), &self.goods(), |a, b| a.id == b.id) {
            let worth = self.worth(rules, old, new);
            let [before, after] = [old, new].map(|pick| pick.cloned().map(Box::new));
            career.trade(Advance::Gear { before, after }, worth, &mut how);
        }
        // Without one more or less, it is the same home with another lifestyle.
        let as_many = before.lifestyles.len() == self.lifestyles.len();
        let same = |old: &LifestylePick, new: &LifestylePick| as_many || old.id == new.id;
        let homes = [before, self]
            .map(|c| -> Vec<_> { c.lifestyles.iter().map(LifestylePick::goods).collect() });
        for (old, new) in changed(&homes[0], &homes[1], same) {
            // By its place, as a trust fund pays for only one of the same.
            let cost = |c: &Character, homes: &[LifestylePick], pick: Option<&LifestylePick>| {
                let place = homes
                    .iter()
                    .position(|h| pick.is_some_and(|p| ptr::eq(h, p)));
                let costs = c.lifestyle_costs(rules);
                place.map_or(0, |i| i64::from(costs[i].total))
            };
            let worth = cost(self, &homes[1], new) - cost(before, &homes[0], old);
            let [before, after] = [old, new].map(|pick| pick.cloned().map(Box::new));
            career.trade(Advance::Lifestyle { before, after }, worth, &mut how);
        }
    }
}
