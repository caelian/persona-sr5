use super::limbs::spot_name;
use super::*;
use crate::names::display_name;
use crate::rules::{Accuracy, Gear, LimbExtent, Weapon};

const UNARMED_COMBAT: &str = "unarmed-combat";

/// The condition a weapon meets or not by itself, whatever the situation.
const NON_EXPLOSIVE: &str = "throwing-non-explosives";

/// What the character adds to a weapon's own values, without situational effects.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct AttackBonus {
    pub accuracy: i32,
    pub damage: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum UnarmedKind {
    Stun,
    Physical,
    /// As the attacker likes.
    Either,
}

/// An attack without a weapon.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct Unarmed {
    /// The cyberlimb it is made with, e.g. "left arm"; `None` for the natural body.
    pub limb: Option<String>,
    pub damage: i32,
    pub ap: i32,
    pub kind: UnarmedKind,
}

impl Character {
    /// What the character can attack with, also what is built into a cyberlimb.
    pub fn weapons<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = (&'a GearPick, &'a Gear)> {
        let picks = self.gear.iter().flat_map(GearPick::all);
        let picks = picks.filter_map(|p| Some((p, p.gear(rules)?)));
        picks.filter(|(p, g)| !g.weapons.is_empty() && (!g.is_implant() || self.in_use(p)))
    }

    /// What the character's skill, powers and gear add to an attack with `weapon` of the
    /// gear `id`.
    pub fn attack_bonus(&self, rules: &Rules, id: &str, weapon: &Weapon) -> AttackBonus {
        // shortcut: an exotic weapon goes by its skill only where that is called like it, until
        // the pick of an exotic weapon names the skill.
        let name = display_name(rules, "gear", id);
        let detail = self.skills.iter().find_map(|p| {
            let detail = p.detail.as_deref().filter(|_| p.id == weapon.skill)?;
            (detail.trim().to_lowercase() == name.to_lowercase()).then_some(detail)
        });
        self.skill_bonus(rules, &weapon.skill, detail, Some(weapon))
    }

    fn skill_bonus(
        &self,
        rules: &Rules,
        skill: &str,
        detail: Option<&str>,
        weapon: Option<&Weapon>,
    ) -> AttackBonus {
        let Some(pool) = self.dice_pool(rules, skill, detail) else {
            return AttackBonus::default();
        };
        let non_explosive = weapon.is_some_and(|w| w.blast.is_none());
        let fixed = weapon.is_some_and(|w| matches!(w.accuracy, Some(Accuracy::Fixed(_))));
        // Skillwires raise the inherent limits, not what a weapon has instead (Core p.455).
        let inherent =
            |b: &Bonus| b.kind == BonusKind::Limit && matches!(b.source, Source::Gear { .. });
        let sum = |kind| {
            let counted = pool.bonuses.iter().filter(|b| {
                let met = b.when.is_none() || non_explosive && b.when == Some(NON_EXPLOSIVE);
                b.kind == kind && b.scope == Scope::All && met && !(fixed && inherent(b))
            });
            counted.map(|b| b.by).sum()
        };
        AttackBonus {
            accuracy: sum(BonusKind::Limit),
            damage: sum(BonusKind::Damage),
        }
    }

    /// With the natural body (STR)S, then with each cyberarm and cyberleg (STR)P (Core p.168,
    /// p.456, GRW p.171, p.462). All are limited by the body's Physical limit.
    // shortcut: a character without a natural arm left still gets the body's attack, for kicks.
    pub fn unarmed(&self, rules: &Rules) -> Vec<Unarmed> {
        let stat = |wanted| self.modifier(rules, |stat, _| i32::from(*stat == wanted));
        let strength = i32::from(self.attribute(rules, Attribute::Strength));
        let skill = self.skill_bonus(rules, UNARMED_COMBAT, None, None).damage;
        let ap = stat(Stat::UnarmedAp);
        let either = stat(Stat::UnarmedEither) > 0;
        let attack = |limb, strength, physical| Unarmed {
            limb,
            damage: strength + skill,
            ap,
            kind: match physical {
                _ if either => UnarmedKind::Either,
                true => UnarmedKind::Physical,
                false => UnarmedKind::Stun,
            },
        };
        let body = attack(
            None,
            strength + stat(Stat::UnarmedDamage),
            stat(Stat::UnarmedPhysical) > 0,
        );
        let limbs = self.working_limbs(rules).filter_map(|(pick, limb)| {
            let spot = pick.spot(rules).filter(|_| limb.place.is_sided())?;
            // The body moves what is left of a partly natural limb.
            let own = pick.limb_attribute(rules, Attribute::Strength)?;
            let strength = match limb.extent {
                LimbExtent::Full => i32::from(own),
                LimbExtent::Partial | LimbExtent::End => strength,
            };
            Some(attack(Some(spot_name(spot)), strength, true))
        });
        std::iter::once(body).chain(limbs).collect()
    }
}
