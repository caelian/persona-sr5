//! The grades of initiation bought in play, and those that went with Magic.

use super::*;

impl Advance {
    fn initiation(place: usize, initiation: &Initiation) -> Self {
        Advance::Initiation {
            grade: u8::try_from(place + 1).unwrap_or(u8::MAX),
            initiation: initiation.clone(),
        }
    }
}

impl Entry {
    /// The price of the grade, if it is one.
    pub(super) fn price_initiation(&mut self, rules: &Rules) {
        if let Some(Advance::Initiation { grade, initiation }) = &self.advance {
            self.karma = signed(initiation.karma(rules, *grade), true);
            let price = signed(initiation.nuyen(rules), true);
            self.set_price(price);
        }
    }
}

impl Career {
    /// Takes back the grades that are gone, the newest first, pays for new ones, and at what
    /// changed in the others for the difference.
    pub(super) fn log_initiations(
        &mut self,
        before: &[Initiation],
        after: &[Initiation],
        rules: &Rules,
    ) {
        for (place, gone) in before.iter().enumerate().skip(after.len()).rev() {
            self.take_back(&Advance::initiation(place, gone));
        }
        for (place, new) in after.iter().enumerate() {
            let advance = Advance::initiation(place, new);
            let Some(old) = before.get(place) else {
                self.pay(0, advance);
                if let Some(entry) = self.log.last_mut() {
                    entry.price_initiation(rules);
                }
                continue;
            };
            let old = Some(Advance::initiation(place, old));
            let mut entries = self.log.iter_mut().rev();
            if old.as_ref() != Some(&advance)
                && let Some(entry) = entries.find(|e| e.advance == old)
            {
                entry.advance = Some(advance);
                entry.price_initiation(rules);
            }
        }
    }

    /// How many of the grades creation gave are left; those bought in play come after them.
    pub(crate) fn grades_given(&self, rules: &Rules) -> u8 {
        let given = self.created.initiate_grade();
        let Some(mut course) = Course::of(&self.created, rules) else {
            return given;
        };
        let entries = self.log.iter().zip(self.tolls(rules));
        entries.fold(given, |given, (entry, toll)| {
            course.pass(entry, toll);
            given.min(course.grade())
        })
    }

    /// The Ways each grade may still go by though the character has left them: those it was taken
    /// on, once a Way came that keeps their metamagics.
    pub(crate) fn kept_ways(&self, rules: &Rules) -> Vec<Vec<&QualityId>> {
        let created = self.created.qualities.iter();
        let ways = created.filter(|q| is_way(rules, q)).map(|q| &q.id);
        let mut on: Vec<&QualityId> = ways.collect();
        // With whether they are kept.
        let mut grades = vec![(on.clone(), false); self.created.initiations().len()];
        for (entry, lost) in self.log.iter().zip(self.grades_lost(rules)) {
            grades.truncate(grades.len().saturating_sub(lost.into()));
            match &entry.advance {
                Some(Advance::Initiation { .. }) => grades.push((on.clone(), false)),
                Some(Advance::Quality { before, after }) => {
                    if let Some(old) = before {
                        on.retain(|id| **id != old.id);
                    }
                    let new = after.as_deref();
                    if let Some((new, way)) = new.and_then(|q| Some((q, way_of(rules, q)?))) {
                        on.push(&new.id);
                        for (_, kept) in &mut grades {
                            *kept |= way.keeps_metamagics;
                        }
                    }
                }
                _ => {}
            }
        }
        let grades = grades.into_iter();
        let kept = grades.map(|(ways, kept)| if kept { ways } else { Vec::new() });
        kept.collect()
    }

    /// How many grades each entry of the log took, the oldest entry first.
    pub fn grades_lost(&self, rules: &Rules) -> Vec<u8> {
        let mut course = Course::of(&self.created, rules);
        let entries = self.log.iter().zip(self.tolls(rules));
        entries
            .map(|(entry, toll)| course.as_mut().map_or(0, |c| c.pass(entry, toll)))
            .collect()
    }
}

/// Magic or Resonance and the initiations, as the log's entries leave them one by one.
pub(super) struct Course {
    pub(super) attribute: Attribute,
    pub(super) natural: u8,
    pub(super) initiations: Vec<Initiation>,
}

impl Course {
    /// As creation left them; `None` for who only got the attribute in play, with nothing to go
    /// back to.
    pub(super) fn of(created: &Character, rules: &Rules) -> Option<Self> {
        let (attribute, _) = created.magic_start(rules)?;
        created.attributes.contains_key(&attribute).then(|| Course {
            attribute,
            natural: created.natural(rules, attribute),
            initiations: created.initiations().to_vec(),
        })
    }

    pub(super) fn grade(&self) -> u8 {
        u8::try_from(self.initiations.len()).unwrap_or(u8::MAX)
    }

    /// Goes past an entry; how many grades it took. The newest go first, with what they gave,
    /// for good (Core p.325 / GRW p.324; ruling, user 2026-12-27).
    pub(super) fn pass(&mut self, entry: &Entry, toll: Toll) -> u8 {
        let points = entry.lost_to_group(self.attribute);
        let points = toll.points.saturating_add(points);
        self.natural = self.natural.saturating_sub(points);
        let mut lost = 0;
        if points > 0 {
            lost = self.grade().saturating_sub(self.natural);
            self.initiations.truncate(self.natural.into());
        }
        match &entry.advance {
            Some(Advance::Attribute { attribute, .. }) if *attribute == self.attribute => {
                self.natural = self.natural.saturating_add(1);
            }
            Some(Advance::Initiation { initiation, .. }) => {
                self.initiations.push(initiation.clone());
            }
            _ => {}
        }
        lost
    }
}
