use super::limbs::spot_name;
use super::*;
use crate::names::display_name;
use crate::rules::{Accuracy, Gear, LimbExtent, LimbPlace, TwoHanded, Weapon};

/// What everyone has (Core p.175, GRW p.177).
const FREE_RECOIL: i32 = 1;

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
    /// Added to the weapon's own, `aim` aside.
    pub accuracy: i32,
    /// More with the smartgun system or laser sight in use.
    pub aim: u8,
    /// `aim` with the smartlink the character lacks.
    pub aim_smartlinked: Option<u8>,
    /// Recoil Compensation, Strength included, without and with everything deployed; `None`
    /// for what isn't fired.
    pub recoil: Option<[i32; 2]>,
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
    /// Encumbrance lowers only the body's (ruling, user 2026-12-24).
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
        pick: &'a GearPick,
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
        let mut attack = self.attack_with(rules, &weapon.skill, detail, Some(weapon), striking);
        attack.pool = attack.pool.filter(|_| weapon.accuracy.is_some());
        let wifi = pick.gear(rules).filter(|_| self.wifi_on(rules, pick));
        attack.accuracy += wifi.map_or(0, |g| i32::from(g.wifi_accuracy));
        if weapon.modes.is_empty() {
            return attack;
        }
        // Strength / 3, rounded up (Core p.175, GRW p.177).
        let own = FREE_RECOIL + (attack.strength + 2) / 3;
        attack.recoil = Some(pick.recoil(rules, weapon).map(|n| own + n as i32));
        self.aim(rules, pick, &mut attack);
        attack
    }

    /// Adds what the smartgun system or laser sight on the weapon does. They never add up
    /// (Core p.432, GRW p.434), so a smartlink leaves the laser without use.
    fn aim<'a>(&'a self, rules: &'a Rules, weapon: &'a GearPick, attack: &mut AttackValues<'a>) {
        let smartgun = weapon.aim(rules, true);
        let link = smartgun.and_then(|_| self.smartlink(rules));
        let (source, dice) = match (smartgun, link) {
            (Some((system, aim)), Some((source, dice))) => {
                attack.aim = aim.accuracy;
                (source, if system.offline { 0 } else { dice })
            }
            _ => {
                attack.aim_smartlinked = smartgun.map(|(_, aim)| aim.accuracy);
                let Some((laser, aim)) = weapon.aim(rules, false) else {
                    return;
                };
                attack.aim = aim.accuracy;
                let source = Source::Gear {
                    pick: laser,
                    host: (!std::ptr::eq(laser, weapon)).then_some(weapon),
                    device: true,
                };
                (source, if laser.offline { 0 } else { aim.wifi_dice })
            }
        };
        if let Some(pool) = attack.pool.as_mut().filter(|_| dice > 0) {
            pool.bonuses.push(Bonus {
                kind: BonusKind::Dice,
                scope: Scope::All,
                when: None,
                by: dice.into(),
                source,
            });
        }
    }

    /// The best one worn or implanted, and the dice it gives.
    fn smartlink<'a>(&'a self, rules: &'a Rules) -> Option<(Source<'a>, u8)> {
        let links = self
            .worn_gear(rules)
            .into_iter()
            .filter_map(|(pick, host)| {
                let dice = pick.gear(rules)?.smartlink;
                let device = true;
                let source = Source::Gear { pick, host, device };
                (dice > 0).then_some((source, if pick.offline { 0 } else { dice }))
            });
        links.max_by_key(|(_, dice)| *dice)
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
        let mut attack = AttackValues {
            pool: None,
            accuracy: 0,
            aim: 0,
            aim_smartlinked: None,
            recoil: None,
            damage: 0,
            strength,
        };
        let special = weapon.map_or(&[][..], |w| &w.specializations);
        let Some(mut pool) = self.attack_pool(rules, skill, detail, special) else {
            return attack;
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
        attack.accuracy = sum(BonusKind::Limit);
        attack.damage = sum(BonusKind::Damage);
        attack.pool = Some(pool);
        attack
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
