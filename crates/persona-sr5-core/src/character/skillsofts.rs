use super::*;
use crate::names::display_name;
use crate::rules::{Gear, SoftImplant};

/// Skillsofts and what runs them, Core p.442, p.452, p.455 / GRW p.446, p.457, p.461.
impl Character {
    /// The implant switched on for them; of several the best one.
    fn soft_implant(&self, rules: &Rules, wanted: SoftImplant) -> Option<&GearPick> {
        let on = |(p, g): &(&GearPick, &Gear)| !p.stowed && g.skillsofts == Some(wanted);
        let picks = self.gear.iter();
        let implants = picks.filter_map(|p| Some((p, p.gear(rules)?)));
        implants.filter(on).map(|(p, _)| p).max_by_key(|p| p.rating)
    }

    /// The skillsofts switched on, whether they work or not.
    fn skillsofts_on(&self, rules: &Rules) -> impl Iterator<Item = &GearPick> {
        let picks = self.gear.iter();
        picks.filter(|p| !p.stowed && p.gear(rules).is_some_and(Gear::is_skillsoft))
    }

    /// The ratings of those switched on together, and the most the skilljack runs; `None`
    /// without one in use.
    pub fn skillsoft_load(&self, rules: &Rules) -> Option<(u32, u32)> {
        let jack = self.soft_implant(rules, SoftImplant::Jack)?;
        let times = if jack.offline { 2 } else { 3 };
        let ratings = self.skillsofts_on(rules).map(rating);
        Some((ratings.sum(), times * rating(jack)))
    }

    /// Why the skillsoft doesn't work, whatever else runs.
    fn skillsoft_misfit(&self, rules: &Rules, soft: &GearPick) -> Option<String> {
        let Some(jack) = self.soft_implant(rules, SoftImplant::Jack) else {
            return Some(tr!("needs a skilljack in use").into());
        };
        let (own, max) = (rating(soft), rating(jack));
        if own > max {
            return Some(tr!(
                "Rating {own}, the skilljack runs at most {max}",
                own,
                max
            ));
        }
        // Incompetent: no gear helps with such a skill (Core p.81, GRW p.92).
        let skill = soft.named_skill(rules)?;
        let quality = display_name(rules, Category::Qualities, self.forbidden_by(rules, skill)?);
        Some(tr!("no benefit with {quality}", quality))
    }

    /// Why the pick can't be switched on beside what runs already, if it is a skillsoft.
    pub fn skillsoft_stopped_by(&self, rules: &Rules, pick: &GearPick) -> Option<String> {
        pick.gear(rules).filter(|g| g.is_skillsoft())?;
        self.skillsoft_misfit(rules, pick).or_else(|| {
            let (used, max) = self.skillsoft_load(rules)?;
            let (own, left) = (rating(pick), max.saturating_sub(used));
            (own > left).then(|| {
                tr!(
                    "Rating {own}, {left} of {max} left on the skilljack",
                    own,
                    left,
                    max
                )
            })
        })
    }

    /// Those that work; none in dracoform, whose implants are inert.
    fn skillsofts_running(&self, rules: &Rules) -> Vec<&GearPick> {
        let on = self.skillsofts_on(rules).filter(|_| !self.shifted);
        on.filter(|p| self.skillsoft_misfit(rules, p).is_none())
            .collect()
    }

    /// The skillwires in use, if they are up to the soft.
    fn wires_for(&self, rules: &Rules, soft: &GearPick) -> Option<&GearPick> {
        let wires = self.soft_implant(rules, SoftImplant::Wires)?;
        (soft.skill.is_some() && soft.rating <= wires.rating).then_some(wires)
    }

    /// The running softs that stand in for an active skill.
    pub(super) fn activesofts(&self, rules: &Rules) -> Vec<&GearPick> {
        let running = self.skillsofts_running(rules).into_iter();
        running
            .filter(|p| self.wires_for(rules, p).is_some())
            .collect()
    }

    /// The best soft for the active skill, and the skillwires it works with.
    pub(super) fn activesoft(
        &self,
        rules: &Rules,
        skill: &SkillId,
        detail: Option<&Picked>,
    ) -> Option<(&GearPick, &GearPick)> {
        let softs = self.activesofts(rules).into_iter();
        let of = |p: &&GearPick| p.skill.as_deref() == Some(skill) && p.detail.as_ref() == detail;
        let soft = softs.filter(of).max_by_key(|p| p.rating)?;
        Some((soft, self.wires_for(rules, soft)?))
    }

    /// The running softs that are knowledge: also activesofts the skillwires don't run.
    pub fn skillsoft_knowledge(&self, rules: &Rules) -> Vec<&GearPick> {
        let running = self.skillsofts_running(rules).into_iter();
        running
            .filter(|p| self.wires_for(rules, p).is_none())
            .collect()
    }

    pub(super) fn skillsoft_report(&self, rules: &Rules, report: &mut CreationReport) {
        let mut last = None;
        for soft in self.skillsofts_on(rules) {
            last = Some(soft);
            if let Some(misfit) = self.skillsoft_misfit(rules, soft) {
                let problem = Problem::of_item(&soft.id, misfit);
                if !report.errors.contains(&problem) {
                    report.errors.push(problem);
                }
            }
        }
        if let (Some(soft), Some((used, max))) = (last, self.skillsoft_load(rules))
            && used > max
        {
            let problem = Problem::of_item(
                &soft.id,
                tr!(
                    "skillsofts run at {used} in all, the skilljack at most {max}",
                    used,
                    max
                ),
            );
            report.errors.push(problem);
        }
    }
}

fn rating(pick: &GearPick) -> u32 {
    pick.rating.unwrap_or(0).into()
}
