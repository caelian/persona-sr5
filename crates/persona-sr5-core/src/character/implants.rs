use super::*;
use crate::rules::Gear;

/// What implants in one body do to each other.
impl Character {
    pub(super) fn implants<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = (&'a GearPick, &'a Gear)> {
        let picks = self.gear.iter();
        picks.filter_map(|p| Some((p, p.gear(rules).filter(|g| g.is_implant())?)))
    }

    /// The implant that leaves no place for `pick`: another one of it, or one that excludes it.
    pub(crate) fn kept_out_by<'a>(
        &'a self,
        rules: &'a Rules,
        pick: &GearPick,
    ) -> Option<&'a GearPick> {
        let gear = pick.gear(rules).filter(|g| g.is_implant())?;
        let mut implants = self.implants(rules);
        implants
            .find(|&(p, g)| same_twice((p, g), pick) || excludes(g, gear))
            .map(|(p, _)| p)
    }

    /// Implants of which one goes in twice, or beside what leaves no place for it.
    pub(super) fn implant_problems(&self, rules: &Rules) -> Vec<Problem> {
        let implants: Vec<_> = self.implants(rules).collect();
        let mut problems = self.limb_place_problems(rules);
        for (i, &(pick, gear)) in implants.iter().enumerate() {
            let (id, before) = (&pick.id, &implants[..i]);
            if pick.quantity > 1 && gear.goes_in_once()
                || before.iter().any(|&other| same_twice(other, pick))
            {
                problems.push(Problem::of_item(id, tr!("only one goes in")));
            } else if let Some((other, _)) = before.iter().find(|(_, g)| excludes(g, gear)) {
                let problem = tr!("no place beside `{id}`", id = other.id);
                problems.push(Problem::of_item(id, problem));
            }
            // What modifies the eyes or ears is a part of their replacement.
            let organ = |(_, g): &&(_, &Gear)| g.is_organ() && g.category == gear.category;
            if !gear.is_organ()
                && let Some((organ, _)) = implants.iter().find(organ)
            {
                let problem = tr!("belongs into `{id}`", id = organ.id);
                problems.push(Problem::of_item(id, problem));
            }
        }
        problems
    }

    /// The implants in use that don't work while the item does.
    fn conflicting<'a>(
        &'a self,
        pick: &'a GearPick,
        gear: &'a Gear,
    ) -> impl Iterator<Item = usize> + 'a {
        let picks = self.gear.iter().enumerate();
        picks
            .filter(move |(_, p)| !p.stowed && !std::ptr::eq(*p, pick) && conflict((pick, gear), p))
            .map(|(i, _)| i)
    }

    /// Adds the item, switched off if it is for a while only, something in use does not
    /// work beside it or no skilljack has room for it: which one is in use is up to the
    /// player (ruling, user 2026-12-23).
    pub(crate) fn add_gear(&mut self, rules: &Rules, mut pick: GearPick) {
        if let Some(gear) = pick.gear(rules)
            && (gear.on_demand
                || self.conflicting(&pick, gear).next().is_some()
                || self.skillsoft_stopped_by(rules, &pick).is_some())
        {
            pick.stowed = true;
        }
        self.gear.push(pick);
        self.slave_drones(rules, self.gear.len() - 1);
    }

    /// Puts the item on or takes it off; an implant switched on switches off what does not
    /// work beside it.
    pub(crate) fn switch_gear(&mut self, rules: &Rules, i: usize, on: bool) {
        if i >= self.gear.len() {
            return;
        }
        self.gear[i].stowed = !on;
        self.stow_conflicting(rules, i);
    }

    /// Switches the item's WiFi; off, an implant in use switches off what only works beside
    /// it with WiFi.
    pub(crate) fn switch_wifi(&mut self, rules: &Rules, i: usize, on: bool) {
        if let Some(pick) = self.gear.get_mut(i) {
            pick.offline = !on;
            self.stow_conflicting(rules, i);
        }
    }

    fn stow_conflicting(&mut self, rules: &Rules, i: usize) {
        let pick = &self.gear[i];
        if !pick.stowed
            && let Some(gear) = pick.gear(rules)
        {
            for other in self.conflicting(pick, gear).collect::<Vec<_>>() {
                self.gear[other].stowed = true;
            }
        }
    }

    /// The implant in use that keeps the power from raising Reaction or Initiative: at least
    /// one of the two only does so alone. The implant's switch decides which one it is.
    pub fn outdone_by<'a>(&'a self, rules: &'a Rules, pick: &PowerPick) -> Option<&'a GearPick> {
        let power = pick.power(rules)?;
        let mut effects = power.effects.iter();
        if !effects.any(|e| boosts_reaction(e, pick.attribute)) {
            return None;
        }
        let outdoes = |(_, g): &(_, &Gear)| power.sole_boost || g.sole_boost;
        self.boosting(rules).find(outdoes).map(|(p, _)| p)
    }

    /// The implant in use that alone may raise Reaction or Initiative, so that drugs don't.
    /// Its switch decides which one does.
    pub(super) fn sole_booster<'a>(&'a self, rules: &'a Rules) -> Option<&'a GearPick> {
        let mut boosting = self.boosting(rules);
        boosting.find(|(_, g)| g.sole_boost).map(|(p, _)| p)
    }

    /// The implants in use that raise Reaction or Initiative.
    fn boosting<'a>(&'a self, rules: &'a Rules) -> impl Iterator<Item = (&'a GearPick, &'a Gear)> {
        let boosts = |g: &Gear| g.effects.iter().any(|e| boosts_reaction(e, None));
        let implants = self.implants(rules);
        implants.filter(move |(p, g)| self.in_use(p) && boosts(g))
    }

    /// What the implants in use that go beyond the usual maximum together add to the
    /// attribute with their WiFi on (GRW p.460).
    pub(super) fn uncapped(&self, rules: &Rules, attribute: Attribute) -> i32 {
        let used = || {
            let implants = self.implants(rules);
            implants.filter(|(p, _)| self.in_use(p) && !p.offline)
        };
        let adds = |(pick, gear): (&GearPick, &Gear)| {
            let by = gear.effects.iter().map(|e| match e {
                Effect::Modify {
                    stat: Stat::Augmented(AttributeRef::Fixed(a)),
                    by,
                } if *a == attribute => by.at(pick.rating, &NO_PARTS),
                _ => 0,
            });
            by.sum::<i32>()
        };
        let pairs = used().filter_map(|one| {
            let id = one.1.wifi_with.as_ref()?;
            let other = used().find(|(p, _)| p.id == *id)?;
            Some(adds(one) + adds(other))
        });
        pairs.max().unwrap_or(0)
    }

    pub(super) fn implant_report(&self, rules: &Rules, report: &mut CreationReport) {
        let rejects = self.rejects_bioware(rules);
        for (i, (pick, gear)) in self.implants(rules).enumerate() {
            if let Some(quality) = rejects.filter(|_| gear.is_bioware()) {
                let problem = Problem::of_item(&pick.id, tr!("rejected, `{id}`", id = quality.id));
                report.errors.push(problem);
            }
            let mut before = self.implants(rules).take(i).filter(|(p, _)| !p.stowed);
            let other = before.find(|(p, _)| !pick.stowed && conflict((pick, gear), p));
            if let Some((other, _)) = other {
                let problem =
                    Problem::of_item(&pick.id, tr!("does not work with `{id}`", id = other.id));
                report.errors.push(problem);
            }
        }
    }
}

/// Whether `other` is one more of what goes in once, for the same skill if it has one.
fn same_twice((pick, gear): (&GearPick, &Gear), other: &GearPick) -> bool {
    let named = |p: &GearPick| (p.id.clone(), p.skill.clone(), p.detail.clone());
    gear.goes_in_once() && named(pick) == named(other)
}

/// Whether only one of the two works while both are in use.
fn conflict((pick, gear): (&GearPick, &Gear), other: &GearPick) -> bool {
    let need_wifi = gear.wifi_with.as_ref() == Some(&other.id);
    gear.conflicts.contains(&other.id) || need_wifi && (pick.offline || other.offline)
}

fn excludes(a: &Gear, b: &Gear) -> bool {
    a.excludes.contains(&b.id) || b.excludes.contains(&a.id)
}

/// Whether the effect raises Reaction or Initiative; `chosen` is the pick's attribute.
pub(super) fn boosts_reaction(effect: &Effect, chosen: Option<Attribute>) -> bool {
    let Effect::Modify { stat, .. } = effect else {
        return false;
    };
    match stat {
        Stat::InitiativeDice => true,
        Stat::Augmented(AttributeRef::Fixed(a)) => *a == Attribute::Reaction,
        Stat::Augmented(AttributeRef::Chosen) => chosen == Some(Attribute::Reaction),
        _ => false,
    }
}
