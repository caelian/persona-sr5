use super::implants::boosts_reaction;
use super::*;
use crate::rules::Drug;

impl DrugPhase {
    fn effects(self, drug: &Drug) -> &[Effect] {
        match self {
            DrugPhase::InEffect => &drug.effects,
            DrugPhase::Afterwards => &drug.afterwards,
        }
    }
}

impl GearPick {
    pub fn drug<'a>(&self, rules: &'a Rules) -> Option<&'a Drug> {
        self.gear(rules)?.drug.as_ref()
    }

    /// What the drug does then.
    pub fn drug_bonuses<'a>(&'a self, rules: &'a Rules, phase: DrugPhase) -> Vec<SourceBonus<'a>> {
        self.bonuses_of(self.drug(rules).map_or(&[], |d| phase.effects(d)))
    }
}

impl Character {
    /// The drugs that work on the character or did until just now, each once.
    pub(crate) fn drugs<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> Vec<(&'a GearPick, &'a Drug, DrugPhase)> {
        let mut taken: Vec<(&GearPick, &Drug, DrugPhase)> = Vec::new();
        for pick in self.gear.iter().flat_map(GearPick::all) {
            if let Some(phase) = pick.taken
                && let Some(drug) = pick.drug(rules)
                && taken.iter().all(|(p, ..)| p.id != pick.id)
            {
                taken.push((pick, drug, phase));
            }
        }
        taken
    }

    /// What the drugs do now. Beside an implant that alone may raise Reaction or Initiative
    /// they don't.
    pub(super) fn drug_effects<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = (&'a GearPick, &'a Effect)> {
        let drugs = self.drugs(rules);
        let outdone = !drugs.is_empty() && self.sole_booster(rules).is_some();
        let effects = drugs.into_iter().flat_map(|(pick, drug, phase)| {
            let effects = phase.effects(drug);
            effects.iter().map(move |e| (pick, e))
        });
        effects.filter(move |(_, e)| !(outdone && raises_reaction(e)))
    }

    /// The implant that keeps the drug in effect from raising Reaction or Initiative
    /// (GRW p.460, p.466).
    pub fn drug_outdone_by<'a>(
        &'a self,
        rules: &'a Rules,
        pick: &GearPick,
    ) -> Option<&'a GearPick> {
        let raises = pick.drug(rules)?.effects.iter().any(raises_reaction);
        let implant = self.sole_booster(rules)?;
        (raises && pick.taken == Some(DrugPhase::InEffect)).then_some(implant)
    }

    /// The other drugs in effect that share an effect with this one, and the Stun damage of
    /// taking it on top of them (Core p.415, GRW p.417).
    pub fn overdose<'a>(
        &'a self,
        rules: &'a Rules,
        pick: &GearPick,
    ) -> Option<(Vec<&'a GearPick>, u32)> {
        let drug = pick.drug(rules)?;
        let on = self.drugs(rules).into_iter();
        let on = on.filter(|(p, _, phase)| p.id != pick.id && *phase == DrugPhase::InEffect);
        let shared = on.filter(|(_, d, _)| {
            let mut effects = drug.effects.iter();
            effects.any(|a| d.effects.iter().any(|b| same_target(a, b)))
        });
        let shared: Vec<_> = shared.map(|(p, ..)| p).collect();
        let ratings = shared.iter().copied().chain([pick]);
        let damage = ratings.map(|p| addiction_rating(rules, p)).sum();
        (!shared.is_empty()).then_some((shared, damage))
    }

    /// The Stun damage of one more dose while the drug is in effect.
    pub fn second_dose(&self, rules: &Rules, pick: &GearPick) -> Option<u32> {
        let mut drugs = self.drugs(rules).into_iter();
        drugs.find(|(p, _, phase)| p.id == pick.id && *phase == DrugPhase::InEffect)?;
        let rating = addiction_rating(rules, pick);
        let first = self.overdose(rules, pick);
        Some(rating + first.map_or(rating, |(_, damage)| damage))
    }
}

fn addiction_rating(rules: &Rules, pick: &GearPick) -> u32 {
    let addiction = pick.gear(rules).and_then(|g| g.addiction);
    addiction.and_then(|a| a.rating).unwrap_or(0).into()
}

fn raises_reaction(effect: &Effect) -> bool {
    let up = matches!(effect, Effect::Modify { by, .. } if by.at(None, &NO_PARTS) > 0);
    up && boosts_reaction(effect, None)
}

/// Whether both change the same value, whichever way.
fn same_target(a: &Effect, b: &Effect) -> bool {
    match (a, b) {
        (Effect::Modify { stat: a, .. }, Effect::Modify { stat: b, .. }) => {
            let all = |a, b| matches!((a, b), (&Stat::AllLimits, &Stat::Limit(_)));
            a == b || all(a, b) || all(b, a)
        }
        _ => a.pool().is_some() && a.pool() == b.pool(),
    }
}
