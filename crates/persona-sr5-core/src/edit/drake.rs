use super::*;

/// The Drake quality or the latent one: a character has one of them at most.
pub fn is_dracomorphosis(rules: &Rules, id: &str) -> bool {
    id == LATENT_DRACOMORPHOSIS
        || rules
            .qualities
            .iter()
            .any(|q| q.id == id && q.drake.is_some())
}

/// Replaces the drake quality; a new drake takes the first type on offer.
pub fn set_dracomorphosis(rules: &Rules, c: &mut Character, id: Option<&str>) {
    if id.is_some_and(|id| c.qualities.iter().any(|q| q.id == id)) {
        return;
    }
    refit(rules, c, |c| {
        c.qualities.retain(|q| !is_dracomorphosis(rules, &q.id));
        let Some(id) = id else { return };
        let first = rules
            .drake_types
            .iter()
            .find(|d| allowed(rules, c, "drake-types", &d.id));
        let drake_type = first
            .filter(|_| id != LATENT_DRACOMORPHOSIS)
            .map(|d| d.id.clone());
        c.qualities.push(QualityPick {
            id: id.into(),
            drake_type,
            ..Default::default()
        });
    });
}

/// Changes the pick of the quality `id`.
pub fn edit_pick(c: &mut Character, id: &str, change: impl FnOnce(&mut QualityPick)) {
    if let Some(pick) = c.qualities.iter_mut().find(|q| q.id == id) {
        change(pick);
    }
}

/// A new type drops the bought powers it can't buy.
pub fn set_drake_type(rules: &Rules, c: &mut Character, quality: &str, kind: &str) {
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
mod tests {
    use super::*;

    #[test]
    fn drake_edits() {
        let (rules, mut c) = rules_and_human();
        c.rules.books = vec!["book/hs".into(), "book/rf".into()];
        let magic = |c: &Character| c.attributes.get(&Attribute::Magic).copied();
        let ids = |c: &Character| -> Vec<_> { c.qualities.iter().map(|q| q.id.clone()).collect() };
        set_dracomorphosis(&rules, &mut c, Some(LATENT_DRACOMORPHOSIS));
        assert_eq!(
            (ids(&c), magic(&c)),
            (vec!["quality/latent-dracomorphosis".into()], None)
        );
        assert_eq!(c.qualities[0].drake_type, None);
        set_dracomorphosis(&rules, &mut c, Some("quality/drake"));
        assert_eq!(
            (ids(&c), magic(&c)),
            (vec!["quality/drake".into()], Some(1))
        );

        // Only the powers the new type can't buy go: a western drake has horns.
        let powers = [
            "drake-power/magical-flight",
            "drake-power/horns",
            "drake-power/venom",
        ];
        c.qualities[0].drake_powers = powers.map(|id| (id.into(), 1)).into();
        set_drake_type(&rules, &mut c, "quality/drake", "drake-type/western");
        assert_eq!(
            c.qualities[0].drake_type.as_deref(),
            Some("drake-type/western")
        );
        let kept: Vec<_> = c.qualities[0].drake_powers.keys().cloned().collect();
        assert_eq!(kept, ["drake-power/venom"]);

        // A drake keeps Magic without a magic type.
        let mage = Magic {
            kind: "magic-type/magician".into(),
            ..Default::default()
        };
        refit(&rules, &mut c, |c| c.magic = Some(mage));
        refit(&rules, &mut c, |c| c.magic = None);
        assert_eq!(magic(&c), Some(1));
        set_dracomorphosis(&rules, &mut c, None);
        assert_eq!((ids(&c), magic(&c)), (vec![], None));
    }
}
