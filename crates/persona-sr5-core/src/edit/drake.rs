use super::*;

/// The Drake quality or the latent one: a character has one of them at most.
pub fn is_dracomorphosis(rules: &Rules, id: &QualityId) -> bool {
    *id == LATENT_DRACOMORPHOSIS
        || rules
            .qualities
            .iter()
            .any(|q| q.id == *id && q.drake.is_some())
}

/// Replaces the drake quality; a new drake takes the first type on offer.
pub fn set_dracomorphosis(rules: &Rules, c: &mut Character, id: Option<&QualityId>) {
    if id.is_some_and(|id| c.qualities.iter().any(|q| q.id == *id)) {
        return;
    }
    refit(rules, c, |c| {
        c.qualities.retain(|q| !is_dracomorphosis(rules, &q.id));
        let Some(id) = id else { return };
        let first = rules
            .drake_types
            .iter()
            .find(|d| allowed(rules, c, Category::DrakeTypes, &d.id));
        let drake_type = first
            .filter(|_| *id != LATENT_DRACOMORPHOSIS)
            .map(|d| d.id.clone());
        c.qualities.push(QualityPick {
            id: id.clone(),
            drake_type,
            ..Default::default()
        });
    });
}

/// Changes the pick of the quality `id`.
pub fn edit_pick(c: &mut Character, id: &QualityId, change: impl FnOnce(&mut QualityPick)) {
    if let Some(pick) = c.qualities.iter_mut().find(|q| q.id == *id) {
        change(pick);
    }
}

/// A new type drops the bought powers it can't buy.
pub fn set_drake_type(rules: &Rules, c: &mut Character, quality: &QualityId, kind: &str) {
    let Some(kind) = rules.drake_types.iter().find(|d| d.id == kind) else {
        return;
    };
    edit_pick(c, quality, |pick| {
        pick.drake_type = Some(kind.id.clone());
        pick.drake_powers.retain(|id, _| {
            let power = rules.drake_powers.iter().find(|p| p.id == *id);
            power.is_some_and(|p| p.purchase_problem(kind).is_none())
        });
    });
}

#[cfg(test)]
mod tests;
