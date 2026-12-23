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
    pub fn kept_out_by<'a>(&'a self, rules: &'a Rules, pick: &GearPick) -> Option<&'a GearPick> {
        let gear = pick.gear(rules).filter(|g| g.is_implant())?;
        let mut implants = self.implants(rules);
        implants
            .find(|&(p, g)| same_twice((p, g), pick) || excludes(g, gear))
            .map(|(p, _)| p)
    }

    /// Implants of which one goes in twice, or beside what leaves no place for it.
    pub(super) fn implant_problems(&self, rules: &Rules) -> Vec<String> {
        let implants: Vec<_> = self.implants(rules).collect();
        let mut problems = self.limb_place_problems(rules);
        for (i, &(pick, gear)) in implants.iter().enumerate() {
            let (id, before) = (&pick.id, &implants[..i]);
            if pick.quantity > 1 && gear.goes_in_once()
                || before.iter().any(|&other| same_twice(other, pick))
            {
                problems.push(format!("gear `{id}`: only one goes in"));
            } else if let Some((other, _)) = before.iter().find(|(_, g)| excludes(g, gear)) {
                problems.push(format!("gear `{id}`: no place beside `{}`", other.id));
            }
            // What modifies the eyes or ears is a part of their replacement.
            let organ = |(_, g): &&(_, &Gear)| g.is_organ() && g.category == gear.category;
            if !gear.is_organ()
                && let Some((organ, _)) = implants.iter().find(organ)
            {
                problems.push(format!("gear `{id}`: belongs into `{}`", organ.id));
            }
        }
        problems
    }

    /// The implants in use that don't work while one of the item does.
    fn conflicting<'a>(&'a self, gear: &'a Gear) -> impl Iterator<Item = usize> + 'a {
        let picks = self.gear.iter().enumerate();
        picks
            .filter(|(_, p)| !p.stowed && gear.conflicts.contains(&p.id))
            .map(|(i, _)| i)
    }

    /// Adds the item, switched off if it is for a while only or something in use does not
    /// work beside it: which one is in use is up to the player (ruling, user 2026-12-23).
    pub fn add_gear(&mut self, rules: &Rules, mut pick: GearPick) {
        if let Some(gear) = pick.gear(rules)
            && (gear.on_demand || self.conflicting(gear).next().is_some())
        {
            pick.stowed = true;
        }
        self.gear.push(pick);
    }

    /// Puts the item on or takes it off; an implant switched on switches off what does not
    /// work beside it.
    pub fn switch_gear(&mut self, rules: &Rules, i: usize, on: bool) {
        let Some(pick) = self.gear.get(i) else { return };
        if on && let Some(gear) = pick.gear(rules) {
            for other in self.conflicting(gear).collect::<Vec<_>>() {
                self.gear[other].stowed = true;
            }
        }
        self.gear[i].stowed = !on;
    }

    /// The implant in use that keeps the power from raising Reaction or Initiative: at least
    /// one of the two only does so alone. The implant's switch decides which one it is.
    pub fn outdone_by<'a>(&'a self, rules: &'a Rules, pick: &PowerPick) -> Option<&'a GearPick> {
        let power = rules.adept_powers.iter().find(|p| p.id == pick.id)?;
        let mut effects = power.effects.iter();
        if !effects.any(|e| boosts_reaction(e, pick.attribute)) {
            return None;
        }
        let mut boosting = self
            .implants(rules)
            .filter(|(p, g)| self.in_use(p) && g.effects.iter().any(|e| boosts_reaction(e, None)));
        let outdoes = |(_, g): &(_, &Gear)| power.sole_boost || g.sole_boost;
        boosting.find(outdoes).map(|(p, _)| p)
    }

    /// What the implants in use that go beyond the usual maximum together add to the
    /// attribute; their wireless is taken to be on (GRW p.460).
    pub(super) fn uncapped(&self, rules: &Rules, attribute: Attribute) -> i32 {
        let used = || self.implants(rules).filter(|(p, _)| self.in_use(p));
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
            let id = one.1.uncapped_with.as_ref()?;
            let other = used().find(|(p, _)| p.id == *id)?;
            Some(adds(one) + adds(other))
        });
        pairs.max().unwrap_or(0)
    }

    pub(super) fn implant_report(&self, rules: &Rules, report: &mut CreationReport) {
        let rejects = self.rejects_bioware(rules);
        for (i, (pick, gear)) in self.implants(rules).enumerate() {
            if let Some(quality) = rejects.filter(|_| gear.is_bioware()) {
                let problem = format!("gear `{}`: rejected, `{}`", pick.id, quality.id);
                report.errors.push(problem);
            }
            let mut before = self.implants(rules).take(i).filter(|(p, _)| !p.stowed);
            let other = before.find(|(p, _)| !pick.stowed && gear.conflicts.contains(&p.id));
            if let Some((other, _)) = other {
                let problem = format!("gear `{}`: does not work with `{}`", pick.id, other.id);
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
