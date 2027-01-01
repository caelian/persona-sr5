//! What of a career comes and goes as a whole: qualities, contacts and bonded foci.

use super::*;
use crate::names::{contact_label, display_name};
use crate::rules::Organization;
use std::ops::RangeInclusive;

/// How a change in play came about, where the edit alone doesn't say.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum InPlay {
    /// Takes back what the log has for it, Karma included; without that it is paid for, and
    /// new goods always are.
    #[default]
    Edited,
    /// Paid for, whatever the log has for it, such as a negative quality bought off.
    Bought,
    /// Without Karma or nuyen: the gamemaster gave or took it, a contact was met or lost, a
    /// bond broken, an item found, lost or used up.
    Given,
    /// Goods bought for this many nuyen instead of the list price.
    Paid(u32),
    /// Goods sold for this many nuyen.
    Sold(u32),
}

/// Something that changes as a whole, as it was at one time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Thing<'a> {
    Quality(&'a QualityPick),
    Contact(&'a Contact),
    Group(&'a str),
    Gear(&'a GearPick),
    Lifestyle(&'a LifestylePick),
}

impl Advance {
    fn quality(before: Option<&QualityPick>, after: Option<&QualityPick>) -> Self {
        let [before, after] = [before, after].map(|pick| pick.cloned().map(Box::new));
        Advance::Quality { before, after }
    }

    /// What it was before and after, `None` where there was none; only for a `Thing`.
    pub(super) fn ends(&self) -> Option<[Option<Thing<'_>>; 2]> {
        match self {
            Advance::Quality { before, after } => {
                Some([before, after].map(|pick| pick.as_deref().map(Thing::Quality)))
            }
            Advance::Contact { before, after } => {
                Some([before, after].map(|contact| contact.as_ref().map(Thing::Contact)))
            }
            Advance::Group { before, after, .. } => {
                Some([before, after].map(|name| name.as_deref().map(Thing::Group)))
            }
            Advance::Gear { before, after } => {
                Some([before, after].map(|pick| pick.as_deref().map(Thing::Gear)))
            }
            Advance::Lifestyle { before, after } => {
                Some([before, after].map(|pick| pick.as_deref().map(Thing::Lifestyle)))
            }
            _ => None,
        }
    }
}

impl Career {
    /// Logs a change of a `Thing` for `karma`, unless it takes back what is in the log.
    fn change(&mut self, advance: Advance, karma: u32, how: InPlay) {
        if how == InPlay::Edited && self.undo(&advance) {
            return;
        }
        let karma = if how == InPlay::Given { 0 } else { karma };
        self.pay(karma, advance);
    }

    /// Drops the entries that the change takes back; whether there were such.
    pub(super) fn undo(&mut self, advance: &Advance) -> bool {
        let Some([before, after]) = advance.ends() else {
            return false;
        };
        let Some(way) = self.way_back(self.log.len(), after, before, &mut Vec::new()) else {
            return false;
        };
        for i in way.into_iter().rev() {
            self.log.remove(i);
        }
        true
    }

    /// The entries before `end` that made `now` of `then`, the oldest first. `dead_ends` has
    /// what no entry before its `end` leads to: what comes and goes often would be tried in
    /// every combination.
    fn way_back<'a>(
        &'a self,
        end: usize,
        then: Option<Thing>,
        now: Option<Thing<'a>>,
        dead_ends: &mut Vec<(usize, Option<Thing<'a>>)>,
    ) -> Option<Vec<usize>> {
        if dead_ends.iter().any(|(e, dead)| *e >= end && *dead == now) {
            return None;
        }
        let way = (0..end).rev().find_map(|i| {
            let [before, after] = self.log[i].advance.as_ref()?.ends()?;
            if after != now {
                return None;
            }
            if before == then {
                return Some(vec![i]);
            }
            // Once it was gone, what came before is another story.
            before?;
            let mut way = self.way_back(i, then, before, dead_ends)?;
            way.push(i);
            Some(way)
        });
        if way.is_none() {
            dead_ends.push((end, now));
        }
        way
    }
}

/// What differs between two lists, as before and after. What is the `same` thing is paired,
/// all else came or went.
pub(super) fn changed<'a, T: PartialEq>(
    before: &'a [T],
    after: &'a [T],
    same: impl Fn(&T, &T) -> bool,
) -> Vec<(Option<&'a T>, Option<&'a T>)> {
    let mut old: Vec<&T> = before.iter().collect();
    let mut new: Vec<&T> = after.iter().collect();
    new.retain(|a| match old.iter().position(|b| b == a) {
        Some(i) => {
            old.remove(i);
            false
        }
        None => true,
    });
    let new = new.into_iter().map(|a| {
        let was = old.iter().position(|b| same(b, a));
        (was.map(|i| old.remove(i)), Some(a))
    });
    let mut pairs: Vec<_> = new.collect();
    pairs.extend(old.into_iter().map(|b| (Some(b), None)));
    pairs
}

impl Character {
    pub(super) fn log_qualities(
        &self,
        before: &Character,
        rules: &Rules,
        career: &mut Career,
        how: InPlay,
    ) {
        let is_drake = |p: &QualityPick| listed(rules, p).is_some_and(|q| q.drake.is_some());
        // A latent drake only pays the difference (HS p.164 / CK p.160).
        let same = |old: &QualityPick, new: &QualityPick| {
            old.id == new.id || old.id == LATENT_DRACOMORPHOSIS && is_drake(new)
        };
        for (old, new) in changed(&before.qualities, &self.qualities, same) {
            if let (Some(old), Some(new)) = (old, new)
                && old.id == new.id
                && self.quality_worth(rules, old) == self.quality_worth(rules, new)
                && (&old.mentor, old.owed, &old.element, &old.drake_powers)
                    == (&new.mentor, new.owed, &new.element, &new.drake_powers)
            {
                // Only a choice for it: the entry is about the new one.
                let entries = career.log.iter_mut().rev();
                let mut picks = entries.filter_map(|e| match &mut e.advance {
                    Some(Advance::Quality { after, .. }) => after.as_deref_mut(),
                    _ => None,
                });
                if let Some(pick) = picks.find(|p| *p == old) {
                    pick.clone_from(new);
                }
                continue;
            }
            let price = self.quality_price(before, rules, old, new);
            career.change(Advance::quality(old, new), price, how);
        }
    }

    /// The listed Karma, below zero for a negative quality.
    fn quality_worth(&self, rules: &Rules, pick: &QualityPick) -> i64 {
        let Some(quality) = listed(rules, pick) else {
            return 0;
        };
        // What a drake owes and another element have prices of their own.
        let plain = QualityPick {
            owed: 0,
            element: None,
            ..pick.clone()
        };
        let karma = self.quality_karma(quality, &plain).into();
        match quality.kind {
            QualityKind::Positive => karma,
            QualityKind::Negative => -karma,
        }
    }

    /// What it costs in play that `old`, a quality of `before`, became `new`, one of this
    /// character; `None` for one that came or went. Twice the listed Karma for what is better
    /// than before (Core p.106 / GRW p.106; the difference between two levels: ruling, user
    /// 2026-12-27). Mastery qualities never cost more than listed (FA p.30 / VK p.33), nor do Ways
    /// (ruling, user 2026-12-31), and one taken for lost Magic costs no Karma.
    pub fn quality_price(
        &self,
        before: &Character,
        rules: &Rules,
        old: Option<&QualityPick>,
        new: Option<&QualityPick>,
    ) -> u32 {
        let mastery = new.is_some_and(|pick| is_mastery(rules, pick));
        // A tradition gives one mastery quality: none more once that is taken.
        let taken = |pick: &QualityPick| {
            old.is_none() && is_mastery(rules, pick) && before.free_mastery(rules).is_some()
        };
        let worth = |c: &Character, pick: Option<&QualityPick>| {
            let paid = pick.filter(|p| !c.quality_is_free(rules, p) || taken(p));
            paid.map_or(0, |p| c.quality_worth(rules, p))
        };
        let (was, is) = (worth(before, old), worth(self, new));
        let times = match new.and_then(|pick| way_of(rules, pick)) {
            Some(way) if way.magic_lost.is_some() => 0,
            Some(_) => 1,
            None if mastery => 1,
            None => 2,
        };
        let mut price = times * (is - was).max(0);
        if let (Some(old), Some(new)) = (old, new) {
            if new.id == MENTOR_SPIRIT && old.mentor != new.mentor {
                // Bought off like a negative quality, and bought anew (Core p.76 / GRW p.86).
                price = 2 * (was + is);
            }
            if let Some(drake) = listed(rules, new).and_then(|q| q.drake.as_ref()) {
                price += i64::from(old.owed.saturating_sub(new.owed));
                if old.element != new.element {
                    price += i64::from(drake.element_karma);
                }
                for (id, &times) in &new.drake_powers {
                    let had = old.drake_powers.get(id).copied().unwrap_or(0);
                    let power = rules.drake_powers.iter().find(|p| p.id == *id);
                    let karma = power.and_then(|p| p.karma).unwrap_or(0);
                    price += i64::from(karma) * i64::from(times.saturating_sub(had));
                }
            }
        }
        u32::try_from(price).unwrap_or(u32::MAX)
    }

    /// Rulings (user 2026-12-27): a contact met in play costs Connection + Loyalty or nothing
    /// (RF p.177 / SL-DE p.181), what changes later costs nothing.
    /// Ruling (user 2027-01-01): so does an organization, for its listed Karma.
    /// Chips spent on Loyalty that is taken back return to the contact.
    pub(super) fn log_contacts(
        &mut self,
        before: &Character,
        rules: &Rules,
        career: &mut Career,
        how: InPlay,
    ) {
        // Without one more or less, it is the same one under a new name or role.
        let as_many = before.contacts.len() == self.contacts.len();
        let same = |old: &Contact, new: &Contact| {
            as_many || (&old.role, &old.name) == (&new.role, &new.name)
        };
        let chips = |career: &Career| career.log.iter().map(|e| e.chips).sum::<i32>();
        let mut returned = Vec::new();
        for (old, new) in changed(&before.contacts, &self.contacts, same) {
            let ratings = |c: &Contact| (c.connection, c.loyalty);
            let (entries, logged) = (career.log.len(), chips(career));
            if let (Some(old), Some(new)) = (old, new)
                && ratings(old) == ratings(new)
            {
                career.rename_contact(old, new);
            } else {
                let karma = new.filter(|_| old.is_none()).map_or(0, |c| c.karma(rules));
                let [before, after] = [old, new].map(|c| c.map(Contact::as_logged));
                career.change(Advance::Contact { before, after }, karma, how);
            }
            let Some(new) = new else {
                // Whoever was never met never had any.
                if let Some(old) = old.filter(|_| career.log.len() < entries) {
                    let of_old = Some(old.chips_entry());
                    career.log.retain(|e| e.advance != of_old);
                }
                continue;
            };
            let [had, has] = [old, Some(new)].map(|c| c.map_or(0, |c| i32::from(c.chips)));
            let back = if new.blackmail {
                0
            } else {
                chips(career) - logged
            };
            if had == has {
                let place = self.contacts.iter().position(|c| std::ptr::eq(c, new));
                returned.extend(place.map(|i| (i, back)));
            } else {
                career.log_chips(new, has - had - back);
            }
        }
        for (i, chips) in returned {
            let balance = &mut self.contacts[i].chips;
            *balance = balance.saturating_add(i16::try_from(chips).unwrap_or(i16::MAX));
        }
    }

    /// Whoever joins a magical group pays for the bond, and again to be free of it; not when the
    /// group itself is over (SG p.129-130, SG-DE p.150-151). What broken strictures took stays
    /// lost either way (ruling, user 2026-12-31).
    pub(super) fn log_groups(
        &self,
        before: &Character,
        rules: &Rules,
        career: &mut Career,
        how: InPlay,
    ) {
        let names = |c: &Character| -> Vec<String> {
            let groups = c.magical_groups().iter();
            groups.map(|g| g.name.clone()).collect()
        };
        let [old, new] = [before, self].map(names);
        // Without one more or less, it is the same one under a new name.
        let as_many = old.len() == new.len();
        for (old, new) in changed(&old, &new, |_, _| as_many) {
            let (karma, how) = match (old, new) {
                (Some(old), Some(new)) => {
                    career.rename_group(old, new);
                    continue;
                }
                // Back in a group one has left is a new bond, and doesn't take the leaving back.
                (None, _) if how == InPlay::Edited => (rules.creation.group_bond, InPlay::Bought),
                (None, _) => (rules.creation.group_bond, how),
                (_, None) => (rules.creation.group_leave, how),
            };
            let mut left = before.magical_groups().iter();
            let left = left.find(|g| new.is_none() && Some(&g.name) == old);
            let mut lost = left.map_or(BTreeMap::new(), |g| before.group_losses(g));
            lost.retain(|&attribute, points| {
                // There is no more to lose than what is left.
                *points = before.natural(rules, attribute).min(*points);
                *points > 0
            });
            let [before, after] = [old, new].map(Option::<&_>::cloned);
            let advance = Advance::Group {
                before,
                after,
                lost,
            };
            career.change(advance, karma.into(), how);
        }
    }

    /// A bond returns its Karma only when bonding is taken back, not when it is broken or the
    /// focus is gone (user 2026-12-27).
    pub(super) fn log_foci(
        &self,
        before: &Character,
        rules: &Rules,
        career: &mut Career,
        how: InPlay,
    ) {
        // A price is about the item, not the bond.
        let edited = !matches!(how, InPlay::Bought | InPlay::Given);
        let bonded = |c: &Character| -> Vec<(Advance, u32)> {
            let foci = c.bonded_foci().flat_map(|(pick, count)| {
                let focus = Advance::Focus {
                    id: pick.id.clone(),
                    force: pick.rating.unwrap_or(0),
                    power: pick.power.clone().map(Box::new),
                    bonded: true,
                };
                let karma = c.bonding_karma(rules, pick);
                std::iter::repeat_n((focus, karma), count as usize)
            });
            foci.collect()
        };
        let owned = |c: &Character, of: &str| -> u32 {
            let counted = c.counted_gear().filter(|(pick, _)| pick.id == of);
            counted.map(|(_, count)| count).sum()
        };
        let mut gone = bonded(before);
        let mut new = bonded(self);
        new.retain(
            |(focus, _)| match gone.iter().position(|(g, _)| g == focus) {
                Some(i) => {
                    gone.remove(i);
                    false
                }
                None => true,
            },
        );
        let mut lost = BTreeMap::new();
        for (focus, _) in gone {
            let Advance::Focus { id, .. } = &focus else {
                continue;
            };
            let lost = lost
                .entry(id.clone())
                .or_insert_with(|| owned(before, id).saturating_sub(owned(self, id)));
            if *lost > 0 {
                *lost -= 1;
            } else if !(edited && career.take_back(&focus)) {
                career.pay(0, focus.with_bond(false));
            }
        }
        for (focus, karma) in new {
            if !(edited && career.take_back(&focus.clone().with_bond(false))) {
                career.pay(if how == InPlay::Given { 0 } else { karma }, focus);
            }
        }
    }

    /// Contacts above the highest ratings there are.
    pub(in crate::character) fn contact_report(&self, rules: &Rules, errors: &mut Vec<Problem>) {
        let limits = &rules.creation;
        for c in &self.contacts {
            let listed = c.listed_organization(rules);
            let [connections, loyalties] = match c.organization {
                Some(_) => c.organization_ranges(rules),
                None => [1..=limits.connection_max, 1..=limits.loyalty_max],
            };
            if let Some(organization) = listed
                && !self.meets_requires(rules, organization.requires.as_ref())
            {
                let problem = tr!(
                    "contact `{name}`: requirements not met",
                    name = contact_label(rules, c)
                );
                errors.add(Area::Contacts, problem);
            }
            for (what, rating, range) in [
                (tr!("Connection"), c.connection, connections),
                (tr!("Loyalty"), c.loyalty, loyalties),
            ] {
                let (min, max) = range.into_inner();
                // `check` reports a 0.
                if (1..min).contains(&rating) {
                    let problem = tr!(
                        "contact `{name}`: {what} {rating}, at least {min}",
                        name = contact_label(rules, c),
                        what,
                        rating,
                        min
                    );
                    errors.add(Area::Contacts, problem);
                }
                if rating > max {
                    let problem = tr!(
                        "contact `{name}`: {what} {rating}, at most {max}",
                        name = contact_label(rules, c),
                        what,
                        rating,
                        max
                    );
                    errors.add(Area::Contacts, problem);
                }
            }
        }
    }

    /// A quality that brings an organization brings one: reminds of it, or of those too many.
    pub(in crate::character) fn free_organization_report(
        &self,
        rules: &Rules,
        warnings: &mut Vec<Problem>,
    ) {
        let free = rules.organizations.iter().filter(|o| o.karma == 0);
        for organization in free.filter(|o| self.meets_requires(rules, o.requires.as_ref())) {
            let of = |c: &&Contact| {
                c.organization.as_ref().and_then(Picked::id) == Some(&organization.id)
            };
            let count = self.contacts.iter().filter(of).count();
            if count != 1 {
                let name = display_name(rules, Category::Organizations, &organization.id);
                let problem = tr!("free contact {name}: {count} instead of 1", name, count);
                warnings.add(Area::Contacts, problem);
            }
        }
    }

    /// What play doesn't allow of contacts and qualities.
    pub(super) fn report_things(
        &self,
        rules: &Rules,
        created: &Character,
        errors: &mut Vec<Problem>,
    ) {
        self.contact_report(rules, errors);
        for pick in &self.qualities {
            if listed(rules, pick).is_some_and(|q| q.creation_only)
                && !created.qualities.iter().any(|q| q.id == pick.id)
            {
                let problem = tr!("quality `{id}`: only at creation", id = pick.id);
                errors.add(Area::Quality(pick.id.clone()), problem);
            }
        }
    }
}

impl Contact {
    /// Connection + Loyalty (Core p.98 / GRW p.98), 1 more for family and 2 for blackmail (RF
    /// p.178 / SL-DE p.182); an organization has a price of its own.
    pub fn karma(&self, rules: &Rules) -> u32 {
        if self.organization.is_some() {
            let listed = self.listed_organization(rules).map(|o| o.karma);
            return listed.or(self.organization_karma).unwrap_or(0).into();
        }
        u32::from(self.connection)
            + u32::from(self.loyalty)
            + u32::from(self.family)
            + 2 * u32::from(self.blackmail)
    }

    pub(crate) fn listed_organization<'a>(&self, rules: &'a Rules) -> Option<&'a Organization> {
        rules.organization(self.organization.as_ref()?.id()?)
    }

    /// The Connection bonus and the Loyalty an organization can have: no Loyalty above 1, but
    /// for members (RF p.148, p.176 / SL-DE p.127, p.180).
    pub(crate) fn organization_ranges(&self, rules: &Rules) -> [RangeInclusive<u8>; 2] {
        let listed = self.listed_organization(rules);
        let connection = match listed {
            Some(o) if !o.connection_open => o.connection..=o.connection,
            _ => 1..=rules.creation.connection_max,
        };
        let loyalty = listed.map_or(1, |o| o.loyalty);
        [connection, loyalty..=loyalty]
    }

    fn chips_entry(&self) -> Advance {
        Advance::Chips {
            role: self.role.clone(),
            name: self.name.clone(),
        }
    }

    /// Without what is of today alone, the notes and chips.
    pub(crate) fn as_logged(&self) -> Contact {
        Contact {
            notes: String::new(),
            chips: 0,
            ..self.clone()
        }
    }
}

impl Advance {
    fn with_bond(mut self, on: bool) -> Self {
        if let Advance::Focus { bonded, .. } = &mut self {
            *bonded = on;
        }
        self
    }
}

impl Entry {
    /// What broken strictures took for good with a group that was left.
    pub fn lost(&self) -> Option<&BTreeMap<Attribute, u8>> {
        match &self.advance {
            Some(Advance::Group { lost, .. }) if !lost.is_empty() => Some(lost),
            _ => None,
        }
    }

    pub(super) fn lost_to_group(&self, attribute: Attribute) -> u8 {
        let lost = self.lost().and_then(|lost| lost.get(&attribute));
        lost.copied().unwrap_or(0)
    }
}

impl Career {
    /// The points of the attribute that groups left with broken strictures took.
    pub(in crate::character) fn lost_to_groups(&self, attribute: Attribute) -> u8 {
        let lost = self.log.iter().map(|e| e.lost_to_group(attribute));
        lost.fold(0, u8::saturating_add)
    }

    /// The bought Power Points that went with Magic lost that way, as many as there were then.
    pub(in crate::character) fn power_points_lost(&self) -> u8 {
        let created = self.created.magic.as_ref();
        let mut left = created.and_then(|m| m.power_points).unwrap_or(0);
        let mut lost = 0;
        for entry in &self.log {
            if matches!(entry.advance, Some(Advance::PowerPoint { .. })) {
                left = left.saturating_add(1);
            }
            let gone = entry.lost_to_group(Attribute::Magic).min(left);
            left -= gone;
            lost = gone.saturating_add(lost);
        }
        lost
    }

    /// Where the log has the quality come last; `None` when creation gave it.
    pub(in crate::character) fn gained_at(&self, quality: &QualityId) -> Option<usize> {
        self.log.iter().rposition(|e| {
            matches!(&e.advance, Some(Advance::Quality { after: Some(q), .. }) if q.id == *quality)
        })
    }

    /// Whether the character ever was on a Way that makes standard implants alphaware.
    pub(super) fn was_burnout(&self, rules: &Rules) -> bool {
        let gained = self.log.iter().filter_map(|e| match &e.advance {
            Some(Advance::Quality { after, .. }) => after.as_deref(),
            _ => None,
        });
        let mut picks = self.created.qualities.iter().chain(gained);
        picks.any(|q| way_of(rules, q).is_some_and(|way| way.standard_as_alphaware))
    }

    /// Whether a magical group was joined in play, be it one left since.
    pub(in crate::character) fn joined_group(&self) -> bool {
        let mut advances = self.log.iter().filter_map(|e| e.advance.as_ref());
        advances.any(|a| matches!(a, Advance::Group { after: Some(_), .. }))
    }

    /// The entry of when it was joined is about the new name.
    fn rename_group(&mut self, old: &str, name: &str) {
        let joined = self
            .log
            .iter_mut()
            .rev()
            .find_map(|e| match &mut e.advance {
                Some(Advance::Group {
                    after: Some(after), ..
                }) if after == old => Some(after),
                _ => None,
            });
        if let Some(joined) = joined {
            name.clone_into(joined);
        }
    }

    /// Logs chips that came or went; those of the same contact in a row add up.
    fn log_chips(&mut self, contact: &Contact, chips: i32) {
        let advance = Some(contact.chips_entry());
        let last = self.log.pop_if(|e| e.advance == advance);
        let chips = chips + last.map_or(0, |e| e.chips);
        if chips != 0 {
            self.log.push(Entry {
                chips,
                advance,
                ..Entry::default()
            });
        }
    }

    /// Its entries, from the newest back to when it came, are about all that is new but ratings.
    fn rename_contact(&mut self, old: &Contact, new: &Contact) {
        let (before, after) = (Some(old.chips_entry()), new.chips_entry());
        for entry in self.log.iter_mut().filter(|e| e.advance == before) {
            entry.advance = Some(after.clone());
        }
        let mut now = old.as_logged();
        let rename = |c: &mut Contact| {
            *c = Contact {
                connection: c.connection,
                loyalty: c.loyalty,
                ..new.as_logged()
            };
        };
        for entry in self.log.iter_mut().rev() {
            if let Some(Advance::Contact { before, after }) = &mut entry.advance
                && let Some(after) = after.as_mut().filter(|c| **c == now)
            {
                rename(after);
                let Some(before) = before else { return };
                now = before.clone();
                rename(before);
            }
        }
    }
}

fn listed<'a>(rules: &'a Rules, pick: &QualityPick) -> Option<&'a Quality> {
    rules.qualities.iter().find(|q| q.id == pick.id)
}
