use super::limbs::spot_name;
use super::*;
use crate::names::display_name;
use crate::rules::{Accuracy, Gear, LimbExtent, LimbPlace, TwoHanded, Weapon};

const UNARMED_COMBAT: &str = "unarmed-combat";

/// The condition a weapon meets or not by itself, whatever the situation.
const NON_EXPLOSIVE: &str = "throwing-non-explosives";

/// Off the dice with the off hand (Core p.178, p.187, GRW p.179, p.188).
const OFF_HAND: i32 = -2;

/// The limbs an attack is made with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Striking {
    Limb(LimbPlace, Option<Side>),
    BothArms,
}

impl Striking {
    pub fn name(self) -> String {
        match self {
            Striking::Limb(place, side) => spot_name((place, side)),
            Striking::BothArms => "both arms".to_owned(),
        }
    }
}

/// What the character makes of a way to attack, without situational effects.
#[derive(Debug)]
pub struct AttackValues<'a> {
    /// `None` without the skill where it can't be defaulted, and for what a launcher fires.
    pub pool: Option<DicePool<'a>>,
    /// Added to the weapon's own.
    pub accuracy: i32,
    /// Added to the weapon's own, `strength` aside.
    pub damage: i32,
    /// Of the limbs used.
    pub strength: i32,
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
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct Unarmed<'a> {
    /// The cyberlimb it is made with, e.g. "left arm"; `None` for the natural body.
    pub limb: Option<String>,
    pub damage: i32,
    pub ap: i32,
    pub kind: UnarmedKind,
    #[serde(skip)]
    pub pool: Option<DicePool<'a>>,
}

impl Gear {
    /// What a weapon in `host` can be held in, or an implanted one be put in; none where
    /// there is no choice.
    pub fn grips(&self, host: Option<&Gear>) -> &'static [Grip] {
        let held = self.weapons.iter().any(|w| w.accuracy.is_some());
        if !held || self.two_handed == Some(TwoHanded::Always) {
            return &[];
        }
        match host.and_then(|h| h.limb) {
            Some(_) if self.is_implant() => &[],
            _ if self.is_implant() => &[Grip::Left, Grip::Right],
            _ => &Grip::ALL,
        }
    }
}

impl Character {
    /// What the character can attack with, also what is built into a cyberlimb; each with
    /// what it is part of.
    pub fn weapons<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = (&'a GearPick, &'a Gear, Option<&'a GearPick>)> {
        let picks = self.gear.iter().flat_map(|p| p.hosted(None));
        let picks = picks.filter_map(|(p, host)| Some((p, p.gear(rules)?, host)));
        picks.filter(|(p, g, _)| !g.weapons.is_empty() && (!g.is_implant() || self.in_use(p)))
    }

    /// What such a weapon is held in without a choice.
    pub fn usual_grip(&self, gear: &Gear) -> Grip {
        match gear.two_handed {
            Some(_) => Grip::Both,
            None => self.main_hand.into(),
        }
    }

    fn striking(&self, rules: &Rules, pick: &GearPick, host: Option<&GearPick>) -> Striking {
        let gear = pick.gear(rules);
        // A built-in weapon is where its limb is.
        if gear.is_some_and(Gear::is_implant)
            && let Some((place, side)) = host.and_then(|h| h.spot(rules))
        {
            return Striking::Limb(place, side);
        }
        let usual = gear.map_or(self.main_hand.into(), |g| self.usual_grip(g));
        match pick.hand.unwrap_or(usual) {
            Grip::Left => Striking::Limb(LimbPlace::Arm, Some(Side::Left)),
            Grip::Right => Striking::Limb(LimbPlace::Arm, Some(Side::Right)),
            Grip::Both => Striking::BothArms,
        }
    }

    /// The Strength or Agility used: that of the limb, or the average of both arms, rounded
    /// up (Core p.455, GRW p.461). The body moves what is left of a partly natural limb.
    fn limb_part(
        &self,
        rules: &Rules,
        attribute: Attribute,
        striking: Striking,
    ) -> (BasePart, i32) {
        let body = self.part(rules, attribute);
        let own = |spot| {
            let mut limbs = self.working_limbs(rules);
            let full =
                limbs.find(|(p, l)| l.extent == LimbExtent::Full && p.spot(rules) == Some(spot));
            full.and_then(|(p, _)| p.limb_attribute(rules, attribute))
                .map(i32::from)
        };
        let value = match striking {
            Striking::Limb(place, side) => own((place, side)),
            Striking::BothArms => {
                let arms = Side::ALL.map(|side| own((LimbPlace::Arm, Some(side))));
                let cyber = arms.iter().any(Option::is_some);
                let sum: i32 = arms.iter().map(|arm| arm.unwrap_or(body.1)).sum();
                cyber.then_some((sum + 1) / 2)
            }
        };
        value.map_or(body, |n| (BasePart::LimbAttribute(attribute, striking), n))
    }

    fn is_off_hand(&self, rules: &Rules, striking: Striking) -> bool {
        let other = Striking::Limb(LimbPlace::Arm, Some(self.main_hand.other()));
        if striking != other {
            return false;
        }
        let mut ambidextrous = false;
        self.each_effect(rules, |effect, _| {
            ambidextrous |= matches!(effect, Effect::NoOffHand);
        });
        !ambidextrous
    }

    /// The dice, Accuracy and damage with `weapon` of `pick`, which is part of `host`.
    pub fn attack<'a>(
        &'a self,
        rules: &'a Rules,
        pick: &GearPick,
        host: Option<&GearPick>,
        weapon: &Weapon,
    ) -> AttackValues<'a> {
        // shortcut: an exotic weapon goes by its skill only where that is called like it, until
        // the pick of an exotic weapon names the skill.
        let name = display_name(rules, "gear", &pick.id);
        let detail = self.skills.iter().find_map(|p| {
            let detail = p.detail.as_deref().filter(|_| p.id == weapon.skill)?;
            (detail.trim().to_lowercase() == name.to_lowercase()).then_some(detail)
        });
        let striking = Some(self.striking(rules, pick, host));
        let attack = self.attack_with(rules, &weapon.skill, detail, Some(weapon), striking);
        AttackValues {
            pool: attack.pool.filter(|_| weapon.accuracy.is_some()),
            ..attack
        }
    }

    /// Without `striking` with the whole body.
    fn attack_with<'a>(
        &'a self,
        rules: &'a Rules,
        skill: &str,
        detail: Option<&str>,
        weapon: Option<&Weapon>,
        striking: Option<Striking>,
    ) -> AttackValues<'a> {
        let part = |attribute| match striking {
            Some(striking) => self.limb_part(rules, attribute, striking),
            None => self.part(rules, attribute),
        };
        let (_, strength) = part(Attribute::Strength);
        let Some(mut pool) = self.dice_pool(rules, skill, detail) else {
            return AttackValues {
                pool: None,
                accuracy: 0,
                damage: 0,
                strength,
            };
        };
        for base in &mut pool.base {
            if base.0 == BasePart::Attribute(Attribute::Agility) {
                *base = part(Attribute::Agility);
            }
        }
        if striking.is_some_and(|s| self.is_off_hand(rules, s)) {
            pool.base.push((BasePart::OffHand, OFF_HAND));
        }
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
        AttackValues {
            accuracy: sum(BonusKind::Limit),
            damage: sum(BonusKind::Damage),
            strength,
            pool: Some(pool),
        }
    }

    /// With the natural body (STR)S, then with each cyberarm and cyberleg (STR)P (Core p.168,
    /// p.456, GRW p.171, p.462). All are limited by the body's Physical limit.
    // shortcut: a character without a natural arm left still gets the body's attack, for kicks.
    pub fn unarmed<'a>(&'a self, rules: &'a Rules) -> Vec<Unarmed<'a>> {
        let stat = |wanted| self.modifier(rules, |stat, _| i32::from(*stat == wanted));
        let ap = stat(Stat::UnarmedAp);
        let either = stat(Stat::UnarmedEither) > 0;
        let attack = |striking: Option<Striking>, bones, physical| {
            let with = self.attack_with(rules, UNARMED_COMBAT, None, None, striking);
            Unarmed {
                limb: striking.map(Striking::name),
                damage: with.strength + with.damage + bones,
                ap,
                kind: match physical {
                    _ if either => UnarmedKind::Either,
                    true => UnarmedKind::Physical,
                    false => UnarmedKind::Stun,
                },
                pool: with.pool,
            }
        };
        let body = attack(
            None,
            stat(Stat::UnarmedDamage),
            stat(Stat::UnarmedPhysical) > 0,
        );
        let limbs = self.working_limbs(rules).filter_map(|(pick, limb)| {
            let (place, side) = pick.spot(rules).filter(|_| limb.place.is_sided())?;
            Some(attack(Some(Striking::Limb(place, side)), 0, true))
        });
        std::iter::once(body).chain(limbs).collect()
    }
}
