use super::limbs::spot_name;
use super::*;
use crate::rules::{
    Accuracy, Blast, Damage, DamageBase, FiringRange, Gear, LimbExtent, LimbPlace, SpecialDamage,
    TwoHanded, Weapon,
};

/// What everyone has (Core p.175, GRW p.177).
const FREE_RECOIL: i32 = 1;

const JUMPED_IN: &str = "condition/jumped-in";

const UNARMED_COMBAT: &str = "skill/unarmed-combat";

/// The condition a weapon meets or not by itself, whatever the situation.
const NON_EXPLOSIVE: &str = "condition/throwing-non-explosives";

/// Off the dice with the off hand (Core p.178, p.187, GRW p.179, p.188).
const OFF_HAND: i32 = -2;

/// Off the dice for each point of Strength below the Rating of a bow (Core p.423, GRW p.426).
const HEAVY_BOW: i32 = -3;

/// The limbs an attack is made with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Striking {
    Limb(LimbPlace, Option<Side>),
    /// Of one pair.
    BothArms([Side; 2]),
}

impl Striking {
    pub fn name(self) -> String {
        match self {
            Striking::Limb(place, side) => spot_name((place, side)),
            Striking::BothArms(Side::SECOND) => tr!("both second arms").to_owned(),
            Striking::BothArms(_) => tr!("both arms").to_owned(),
        }
    }
}

impl From<Grip> for Striking {
    fn from(grip: Grip) -> Self {
        match *grip.hands() {
            [left, right] => Striking::BothArms([left, right]),
            ref one => Striking::Limb(LimbPlace::Arm, one.first().copied()),
        }
    }
}

/// What the character makes of a way to attack, without situational effects.
#[derive(Debug)]
pub struct AttackValues<'a> {
    /// `None` without the skill where it can't be defaulted, and for what a launcher fires.
    pub pool: Option<DicePool<'a>>,
    /// What the character has the exotic skill of the weapon for; `None` also without it.
    pub detail: Option<String>,
    /// Added to the weapon's own, `aim` aside.
    pub accuracy: i32,
    /// More with the smartgun system or laser sight in use.
    pub aim: u8,
    /// `aim` with the smartlink the character lacks.
    pub aim_smartlinked: Option<u8>,
    /// Recoil Compensation, Strength included, without and with everything deployed; `None`
    /// for what isn't fired.
    pub recoil: Option<[i32; 2]>,
    /// More with tracers when firing more than one bullet.
    pub burst_accuracy: u8,
    /// With what is loaded, as are `ap`, `blast` and `range`; `None` for what does none, or
    /// for a launcher with nothing in it.
    pub damage: Option<Damage>,
    pub ap: i32,
    pub blast: Option<Blast>,
    /// In meters.
    pub range: Option<FiringRange>,
    /// The ammunition in it.
    pub loaded: Option<&'a GearPick>,
    /// What is in that, or in what is thrown.
    pub toxin: Option<ToxinValues<'a>>,
    /// What the character adds, in `damage` already, but without the Strength.
    pub damage_bonus: i32,
    /// Of the limbs used; 0 for what a vehicle carries.
    pub strength: i32,
    pub reach: i8,
    /// With a weapon that is not held.
    pub mounted: Option<Mounted>,
}

/// Who fires a weapon that a vehicle or a firing platform carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    /// The character, with Gunnery.
    Remote,
    ByHand,
    /// Its Pilot, with a Targeting autosoft.
    Itself,
}

/// How such a weapon is fired.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mounted {
    pub control: Control,
    /// Added to the limit while jumped in.
    pub jumped_in: i32,
    /// The limit with passive targeting, in place of the Accuracy.
    pub sensor: Option<u8>,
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
    /// The cyberlimb it is made with, e.g. "left arm", or a "kick" where that is any different;
    /// `None` for the natural body.
    pub limb: Option<String>,
    pub damage: i32,
    pub ap: i32,
    pub kind: UnarmedKind,
    #[serde(skip)]
    pub pool: Option<DicePool<'a>>,
}

impl Unarmed<'_> {
    /// Like `AttackValues::COUNTED`: the Physical limit is the character's own.
    pub const COUNTED: &'static [BonusKind] = &[BonusKind::Damage];
}

impl Gear {
    /// What a weapon in `host` can be held in, or an implanted one be put in, by a character
    /// with a second pair of arms; none where there is no choice.
    pub fn grips(&self, host: Option<&Gear>) -> &'static [Grip] {
        let held = self.weapons.iter().any(|w| w.accuracy.is_some());
        let mounted = self.vehicle.is_some() || host.is_some_and(|h| h.weapon_mount.is_some());
        if !held || mounted {
            return &[];
        }
        match host.and_then(|h| h.limb) {
            Some(_) if self.is_implant() => &[],
            _ if self.is_implant() => &Grip::ONE,
            _ if self.two_handed == Some(TwoHanded::Always) => &Grip::TWO,
            _ => &Grip::ALL,
        }
    }
}

impl<'a> AttackValues<'a> {
    /// The kinds of bonuses its values have already, for `Bonus::is_counted`.
    pub const COUNTED: &'static [BonusKind] = &[BonusKind::Limit, BonusKind::Damage];

    /// With what the pool's bonuses add, before what depends on the item.
    fn new(pool: Option<DicePool<'a>>, strength: i32, weapon: Option<&Weapon>) -> Self {
        let mut attack = AttackValues {
            pool: None,
            detail: None,
            accuracy: 0,
            aim: 0,
            aim_smartlinked: None,
            recoil: None,
            burst_accuracy: 0,
            damage: None,
            ap: 0,
            blast: None,
            range: None,
            loaded: None,
            toxin: None,
            damage_bonus: 0,
            strength,
            reach: weapon.map_or(0, |w| w.reach),
            mounted: None,
        };
        let Some(mut pool) = pool else {
            return attack;
        };
        let non_explosive = weapon.is_some_and(|w| w.blast.is_none());
        // Known from the weapon, so it is no matter of the situation any more.
        for bonus in &mut pool.bonuses {
            bonus.when = bonus
                .when
                .filter(|w| !(non_explosive && *w == NON_EXPLOSIVE));
        }
        let fixed = weapon.is_some_and(|w| matches!(w.accuracy, Some(Accuracy::Fixed(_))));
        // Skillwires raise the inherent limits, not what a weapon has instead (Core p.455).
        let inherent =
            |b: &Bonus| b.kind == BonusKind::Limit && matches!(b.source, Source::Gear { .. });
        let sum = |kind| {
            let counted = pool.bonuses.iter();
            let counted =
                counted.filter(|b| b.kind == kind && b.is_general() && !(fixed && inherent(b)));
            counted.map(|b| b.by).sum()
        };
        attack.accuracy = sum(BonusKind::Limit);
        attack.damage_bonus = sum(BonusKind::Damage);
        attack.pool = Some(pool);
        attack
    }

    /// Its damage, or that of the toxin where only that does any.
    pub fn dealt(&self) -> Option<Damage> {
        self.damage.or_else(|| self.toxin?.damage())
    }
}

impl DicePool<'_> {
    /// For what nobody can jump into, or doesn't at the moment.
    pub(super) fn leave_out_jumping_in(&mut self) {
        self.bonuses.retain(|b| b.when != Some(JUMPED_IN));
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

    /// The main hand of the first choice; one of a second pair of arms stands for that of the
    /// first pair while there is no second.
    pub fn first_main_hand(&self, rules: &Rules) -> Side {
        match self.main_hand {
            hand if self.has_second_arms(rules) => hand,
            hand => hand.first(),
        }
    }

    /// The hands without a penalty (Core p.71, GRW p.83): with two arms Ambidextrous leaves no
    /// other, with more it is one more for each time (RF p.118, SL-DE p.95), which the player
    /// chooses (ruling, user 2026-12-26).
    fn main_hands(&self, rules: &Rules) -> Vec<Side> {
        let main = self.first_main_hand(rules);
        let named = self.has_second_arms(rules);
        let mut hands = vec![main];
        self.each_effect(rules, |effect, source| {
            if matches!(effect, Effect::NoOffHand) {
                hands.extend(match source {
                    Source::Quality(pick) if named => pick.hand,
                    _ => Some(main.other()),
                });
            }
        });
        hands
    }

    /// The hands Ambidextrous can still make main hands of, with a second pair of arms.
    pub fn off_hands(&self, rules: &Rules) -> Vec<Side> {
        let main = self.main_hands(rules);
        let hands = self.sides(rules, LimbPlace::Arm).iter().copied();
        hands.filter(|hand| !main.contains(hand)).collect()
    }

    /// What is wrong with the hand of the Ambidextrous at `i`.
    pub(super) fn hand_problem(&self, rules: &Rules, i: usize) -> Option<&'static str> {
        let pick = &self.qualities[i];
        if !self.has_second_arms(rules) {
            let again = self.qualities[..i].iter().any(|p| p.id == pick.id);
            return again.then_some(tr!("only once without a second pair of arms"));
        }
        match pick.hand {
            None => Some(tr!("needs a hand")),
            Some(hand) => (hand == self.main_hand).then_some(tr!("names the main hand")),
        }
    }

    /// [`Gear::grips`] with the arms the character has.
    pub fn grips(&self, rules: &Rules, gear: &Gear, host: Option<&Gear>) -> Vec<Grip> {
        let grips = gear.grips(host).iter().copied();
        let grips: Vec<_> = grips.filter(|g| self.has_hands(rules, *g)).collect();
        if grips.len() > 1 { grips } else { Vec::new() }
    }

    fn has_hands(&self, rules: &Rules, grip: Grip) -> bool {
        let sides = self.sides(rules, LimbPlace::Arm);
        grip.hands().iter().all(|hand| sides.contains(hand))
    }

    /// What such a weapon is held in without a choice.
    pub fn usual_grip(&self, rules: &Rules, gear: &Gear) -> Grip {
        let main = self.first_main_hand(rules);
        match gear.two_handed {
            Some(_) => Grip::both(main),
            None => main.into(),
        }
    }

    /// What the weapon is held in.
    pub fn grip(&self, rules: &Rules, pick: &GearPick, gear: &Gear) -> Grip {
        let chosen = pick.hand.filter(|grip| self.has_hands(rules, *grip));
        chosen.unwrap_or_else(|| self.usual_grip(rules, gear))
    }

    fn striking(&self, rules: &Rules, pick: &GearPick, host: Option<&GearPick>) -> Striking {
        let gear = pick.gear(rules);
        // A built-in weapon is where its limb is.
        if gear.is_some_and(Gear::is_implant)
            && let Some((place, side)) = host.and_then(|h| h.spot(rules))
        {
            return Striking::Limb(place, side);
        }
        let main = || self.first_main_hand(rules).into();
        gear.map_or_else(main, |g| self.grip(rules, pick, g)).into()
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
            Striking::BothArms(pair) => {
                let arms = pair.map(|side| own((LimbPlace::Arm, Some(side))));
                let cyber = arms.iter().any(Option::is_some);
                let sum: i32 = arms.iter().map(|arm| arm.unwrap_or(body.1)).sum();
                cyber.then_some((sum + 1) / 2)
            }
        };
        value.map_or(body, |n| (BasePart::LimbAttribute(attribute, striking), n))
    }

    /// What changes all limits is in the inherent ones already.
    fn accuracy_change(&self, rules: &Rules, weapon: &Weapon) -> i32 {
        match weapon.accuracy {
            Some(Accuracy::Fixed(_)) => self.stat_bonus(rules, Stat::AllLimits),
            _ => 0,
        }
    }

    fn is_off_hand(&self, rules: &Rules, striking: Striking) -> bool {
        let hands = match &striking {
            Striking::Limb(LimbPlace::Arm, side) => side.as_slice(),
            Striking::Limb(..) => return false,
            Striking::BothArms(pair) => pair,
        };
        // Also with two off hands: the penalty is for attacks without the main hand (GRW p.187).
        !self.main_hands(rules).iter().any(|h| hands.contains(h))
    }

    /// The detail of the exotic skill that the weapon `pick` is used with: the one the pick
    /// names, or else the one called like the weapon.
    pub fn exotic_detail(&self, rules: &Rules, pick: &GearPick) -> Option<String> {
        let known = self.skill_details(rules, pick.gear(rules)?.exotic_skill(rules)?);
        let same = |d: &String| match &pick.detail {
            Some(named) => d.trim().to_lowercase() == named.trim().to_lowercase(),
            None => rules.is_named("gear", &pick.id, d),
        };
        known.into_iter().flatten().find(same)
    }

    /// The dice, Accuracy and damage with `weapon` of `pick`, which is part of `host`; by remote
    /// control for what a vehicle carries.
    pub fn attack<'a>(
        &'a self,
        rules: &'a Rules,
        pick: &'a GearPick,
        host: Option<&GearPick>,
        weapon: &Weapon,
    ) -> AttackValues<'a> {
        if let Some(carrier) = self.carrier(rules, pick, host) {
            return self.mounted_attack(rules, pick, carrier, weapon, false);
        }
        let exotic = weapon.exotic_skill(rules);
        let detail = exotic.and_then(|_| self.exotic_detail(rules, pick));
        let striking = Some(self.striking(rules, pick, host));
        let mut attack = self.attack_with(
            rules,
            &weapon.skill,
            detail.as_deref(),
            Some(weapon),
            striking,
        );
        attack.detail = detail;
        self.load(rules, Some(pick), weapon, &mut attack);
        attack.pool = attack.pool.filter(|_| weapon.accuracy.is_some());
        let wifi = pick.gear(rules).filter(|_| self.wifi_on(rules, pick));
        attack.accuracy += wifi.map_or(0, |g| i32::from(g.wifi_accuracy));
        self.focus_dice(pick, &mut attack);
        if !weapon.modes.is_empty() {
            // Strength / 3, rounded up (Core p.175, GRW p.177).
            let own = FREE_RECOIL + (attack.strength + 2) / 3;
            attack.recoil = Some(pick.recoil(rules, weapon).map(|n| own + n as i32));
            self.aim(rules, pick, &mut attack);
        }
        pick.modify(weapon, &mut attack);
        attack
    }

    /// The same by hand, for a vehicle's weapon that can be fired like that.
    pub fn attack_by_hand<'a>(
        &'a self,
        rules: &'a Rules,
        pick: &'a GearPick,
        host: Option<&GearPick>,
        weapon: &Weapon,
    ) -> Option<AttackValues<'a>> {
        let carrier = self.carrier(rules, pick, host)?;
        let by_hand = host?.is_manual(rules, carrier);
        by_hand.then(|| self.mounted_attack(rules, pick, carrier, weapon, true))
    }

    /// Core p.175, p.183, GRW p.177, p.186.
    fn mounted_attack<'a>(
        &'a self,
        rules: &'a Rules,
        pick: &'a GearPick,
        carrier: &GearPick,
        weapon: &Weapon,
        by_hand: bool,
    ) -> AttackValues<'a> {
        let mut pool = self.gunnery_pool(rules, weapon, by_hand);
        let mut jumped_in = 0;
        if let Some(pool) = &mut pool {
            if by_hand || !carrier.is_rigged(rules) {
                pool.leave_out_jumping_in();
            }
            if by_hand {
                let grip = Grip::both(self.first_main_hand(rules));
                self.use_limbs(rules, pool, grip.into());
            }
            let limits = pool.bonuses.iter();
            let limits = limits.filter(|b| b.kind == BonusKind::Limit && b.when == Some(JUMPED_IN));
            jumped_in = limits.map(|b| b.by).sum();
        }
        let mut attack = AttackValues::new(pool, 0, Some(weapon));
        attack.accuracy += self.accuracy_change(rules, weapon);
        self.load(rules, Some(pick), weapon, &mut attack);
        let fired = !weapon.modes.is_empty();
        if fired {
            // What is deployed or put to a shoulder is of no use there.
            let [own, _] = pick.recoil(rules, weapon).map(|n| n as i32);
            let body = carrier.vehicle(rules).map_or(0, |v| i32::from(v.body));
            attack.recoil = Some([body + own; 2]);
            self.aim(rules, pick, &mut attack);
        }
        let sensor = carrier.sensor(rules).filter(|_| fired && !by_hand);
        let sensor = sensor.map(|n| self.gear_limit(rules, n));
        let control = if by_hand {
            Control::ByHand
        } else {
            Control::Remote
        };
        attack.mounted = Some(Mounted {
            control,
            jumped_in,
            sensor,
        });
        pick.modify(weapon, &mut attack);
        attack
    }

    /// The same by its vehicle's Pilot (Core p.183, GRW p.186) or that of the firing platform it is
    /// on (Core p.433, GRW p.435); `None` without a Targeting autosoft for it.
    pub fn attack_by_itself<'a>(
        &'a self,
        rules: &'a Rules,
        pick: &'a GearPick,
        host: Option<&GearPick>,
        weapon: &Weapon,
    ) -> Option<AttackValues<'a>> {
        let carrier = self.carrier(rules, pick, host);
        let platform = pick.platform(rules);
        let by = carrier.or(platform)?;
        let pool = self.targeting_pool(rules, by, &pick.id)?;
        let mut attack = AttackValues::new(Some(pool), 0, Some(weapon));
        self.load(rules, Some(pick), weapon, &mut attack);
        let fired = !weapon.modes.is_empty();
        let [own, _] = pick.recoil(rules, weapon).map(|n| n as i32);
        if carrier.is_none() {
            // It fires smartguns only, with their Accuracy (ruling, user 2026-12-25).
            let (_, aim) = pick.aim(rules, true).filter(|_| fired)?;
            attack.aim = aim.accuracy;
            attack.burst_accuracy = 0;
            let support = by.gear(rules)?.recoil_at(by.rating);
            attack.recoil = Some([own + support as i32; 2]);
        } else if fired {
            let body = by.vehicle(rules).map_or(0, |v| i32::from(v.body));
            attack.recoil = Some([body + own; 2]);
        }
        attack.mounted = Some(Mounted {
            control: Control::Itself,
            jumped_in: 0,
            sensor: by.sensor(rules).filter(|_| fired),
        });
        Some(attack)
    }

    /// Puts the Agility of the limbs used into the pool.
    fn use_limbs(&self, rules: &Rules, pool: &mut DicePool, striking: Striking) {
        for base in &mut pool.base {
            if base.0 == BasePart::Attribute(Attribute::Agility) {
                *base = self.limb_part(rules, Attribute::Agility, striking);
            }
        }
    }

    /// Adds the Force of the weapon focus it is (Core p.320, GRW p.319).
    fn focus_dice<'a>(&'a self, weapon: &'a GearPick, attack: &mut AttackValues<'a>) {
        if let Some(pool) = &mut attack.pool {
            pool.bonuses.extend(self.focus_bonus(weapon));
        }
    }

    pub(super) fn focus_bonus<'a>(&'a self, weapon: &'a GearPick) -> Option<Bonus<'a>> {
        let focus = weapon.with.iter().find(|p| p.bonded && self.in_use(p))?;
        Some(Bonus {
            kind: BonusKind::Dice,
            scope: Scope::All,
            when: None,
            by: focus.rating.unwrap_or(0).into(),
            source: Source::Gear {
                pick: focus,
                host: Some(weapon),
                device: true,
            },
        })
    }

    /// The character's ammunition for the weapon, each kind once for every substance in it, at
    /// its best Rating.
    pub fn ammo_for<'a>(&'a self, rules: &Rules, weapon: &Weapon) -> Vec<&'a GearPick> {
        let mut kinds: Vec<&GearPick> = Vec::new();
        for ammo in &self.gear {
            if !ammo
                .gear(rules)
                .is_some_and(|g| weapon.fires(g, ammo.class))
            {
                continue;
            }
            let kind = Loaded::with(rules, ammo);
            match kinds.iter_mut().find(|a| Loaded::with(rules, a) == kind) {
                Some(kind) if kind.rating < ammo.rating => *kind = ammo,
                Some(_) => {}
                None => kinds.push(ammo),
            }
        }
        kinds
    }

    /// The ammunition in `weapon` of `pick`, as long as the character has any of it.
    pub fn loaded<'a>(
        &'a self,
        rules: &Rules,
        pick: &GearPick,
        weapon: &Weapon,
    ) -> Option<&'a GearPick> {
        let ammo = self.ammo_for(rules, weapon);
        let kinds = || ammo.iter().map(|a| (*a, Loaded::with(rules, a)));
        let same = |kind: &Loaded| {
            let mut loaded = pick.loaded.iter();
            loaded.any(|l| (&l.id, l.class) == (&kind.id, kind.class))
        };
        let exact = kinds().find(|(_, kind)| pick.loaded.contains(kind));
        let found = exact.or_else(|| kinds().find(|(_, kind)| same(kind)));
        found.map(|(ammo, _)| ammo)
    }

    /// Adds damage and range, which depend on what is loaded; without a `pick` for what is no
    /// item of the character.
    fn load<'a>(
        &'a self,
        rules: &'a Rules,
        pick: Option<&GearPick>,
        weapon: &Weapon,
        attack: &mut AttackValues<'a>,
    ) {
        let rating = pick.and_then(|p| p.rating);
        attack.loaded = pick.and_then(|p| self.loaded(rules, p, weapon));
        let used = attack.loaded.or(pick);
        attack.toxin = used.and_then(|p| self.toxin(rules, p));
        let ammo = attack.loaded.and_then(|a| a.gear(rules));
        let load = ammo.and_then(|g| g.load);
        // A grenade or rocket brings its own damage.
        let fired = ammo.and_then(|g| g.weapons.first());
        let from = fired.unwrap_or(weapon);
        let stat = |wanted| self.stat_bonus(rules, wanted);
        let mut pull = attack.strength;
        if weapon
            .damage
            .is_some_and(|d| d.plus == Some(DamageBase::Rating))
        {
            let bow = i32::from(rating.unwrap_or(0));
            let missing = bow - pull - stat(Stat::BowStrength);
            if let Some(pool) = attack.pool.as_mut().filter(|_| missing > 0) {
                pool.base.push((BasePart::HeavyBow, HEAVY_BOW * missing));
            }
            let arrow = attack.loaded.and_then(|a| a.rating);
            pull = pull.min(bow).min(arrow.map_or(bow, i32::from));
        } else {
            pull += stat(Stat::ThrowingRange);
        }
        attack.ap = from.ap_at(rating).into();
        attack.blast = from.blast;
        attack.damage = from.damage.map(|own| {
            let plus = match own.plus {
                Some(DamageBase::Strength) => attack.strength,
                Some(DamageBase::Rating) => pull,
                None => 0,
            };
            let value = i32::from(own.value) + plus + attack.damage_bonus;
            Damage {
                value: value.clamp(0, 255) as u8,
                plus: None,
                ..own
            }
        });
        let load = load.filter(|_| !weapon.only_flechettes());
        if let Some(load) = load {
            if let Some(damage) = &mut attack.damage {
                damage.value = damage.value.saturating_add_signed(load.damage);
                damage.stun |= load.stun;
                damage.special = load.special.or(damage.special);
            }
            let own = if load.flat_ap { 0 } else { attack.ap };
            attack.ap = own + i32::from(load.ap);
            attack.burst_accuracy = load.burst_accuracy;
        }
        let flechettes = load.is_some_and(|l| l.special == Some(SpecialDamage::Flechette));
        let range = weapon.flechette_range.filter(|_| flechettes);
        let range = range.or(weapon.range);
        attack.range = range.map(|r| r.at(pull.max(0) as u32));
    }

    /// Adds what the smartgun system or laser sight on the weapon does. They never add up
    /// (Core p.432, GRW p.434), so a smartlink leaves the laser without use.
    fn aim<'a>(&'a self, rules: &'a Rules, weapon: &'a GearPick, attack: &mut AttackValues<'a>) {
        let smartgun = weapon.aim(rules, true);
        let link = smartgun.and_then(|_| self.smartlink(rules));
        let (source, dice) = match (smartgun, link) {
            (Some((system, aim)), Some((source, dice))) => {
                attack.aim = aim.accuracy;
                // Tracers help only without (Core p.434, GRW p.437).
                attack.burst_accuracy = 0;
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
    pub(super) fn smartlink<'a>(&'a self, rules: &'a Rules) -> Option<(Source<'a>, u8)> {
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
        let (_, strength) = match striking {
            Some(striking) => self.limb_part(rules, Attribute::Strength, striking),
            None => self.part(rules, Attribute::Strength),
        };
        let special = weapon.map_or(&[][..], |w| &w.specializations);
        let mut pool = self.attack_pool(rules, skill, detail, special);
        if let (Some(pool), Some(striking)) = (&mut pool, striking) {
            self.use_limbs(rules, pool, striking);
            if self.is_off_hand(rules, striking) {
                pool.base.push((BasePart::OffHand, OFF_HAND));
            }
        }
        let mut attack = AttackValues::new(pool, strength, weapon);
        attack.accuracy += weapon.map_or(0, |w| self.accuracy_change(rules, w));
        attack
    }

    /// The attacks powers allow with whatever is at hand.
    pub fn power_attacks<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = (&'a PowerPick, &'a Weapon, AttackValues<'a>)> {
        let powers = self.active_powers(rules).into_iter();
        powers.filter_map(|power| {
            let weapon = power.pick.power(rules)?.weapon.as_ref()?;
            let striking = Grip::from(self.first_main_hand(rules)).into();
            let mut attack =
                self.attack_with(rules, &weapon.skill, None, Some(weapon), Some(striking));
            self.load(rules, None, weapon, &mut attack);
            Some((power.pick, weapon, attack))
        })
    }

    /// The attacks with the natural weapons of picked and granted qualities, each with the
    /// quality.
    pub fn natural_attacks<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = (&'a Quality, &'a Weapon, AttackValues<'a>)> {
        let ids = self.quality_ids(rules);
        let has = move |q: &&Quality| ids.contains(&*q.id);
        rules.qualities.iter().filter(has).filter_map(|quality| {
            let weapon = quality.weapon.as_ref()?;
            let exotic = weapon.exotic_skill(rules);
            let known = exotic.map_or(Vec::new(), |s| self.skill_details(rules, s));
            let mut known = known.into_iter().flatten();
            // The books name the skill for Goring Horns "Horns".
            let detail = known.find(|d| rules.quality_name_ends_in(&quality.id, d));
            let skill = &weapon.skill;
            let mut attack = self.attack_with(rules, skill, detail.as_deref(), Some(weapon), None);
            attack.detail = detail;
            self.load(rules, None, weapon, &mut attack);
            Some((quality, weapon, attack))
        })
    }

    /// With the natural body (STR)S, then with each cyberarm and cyberleg (STR)P (Core p.168,
    /// p.456, GRW p.171, p.462). All are limited by the body's Physical limit.
    // shortcut: a character without a natural arm left still gets the body's attack, for kicks.
    pub fn unarmed<'a>(&'a self, rules: &'a Rules) -> Vec<Unarmed<'a>> {
        let stat = |wanted| self.stat_bonus(rules, wanted);
        let ap = stat(Stat::UnarmedAp);
        let either = stat(Stat::UnarmedEither) > 0;
        let kick = stat(Stat::KickDamage);
        let attack = |striking: Option<Striking>, more, physical| {
            let with = self.attack_with(rules, UNARMED_COMBAT, None, None, striking);
            Unarmed {
                limb: striking.map(Striking::name),
                damage: with.strength + with.damage_bonus + more,
                ap,
                kind: match physical {
                    _ if either => UnarmedKind::Either,
                    true => UnarmedKind::Physical,
                    false => UnarmedKind::Stun,
                },
                pool: with.pool,
            }
        };
        let natural = |more| {
            attack(
                None,
                stat(Stat::UnarmedDamage) + more,
                stat(Stat::UnarmedPhysical) > 0,
            )
        };
        let body = natural(0);
        let kick = (kick > 0).then(|| Unarmed {
            limb: Some(tr!("kick").to_owned()),
            ..natural(kick)
        });
        let limbs = self.working_limbs(rules).filter_map(|(pick, limb)| {
            let (place, side) = pick.spot(rules).filter(|_| limb.place.is_sided())?;
            Some(attack(Some(Striking::Limb(place, side)), 0, true))
        });
        std::iter::once(body).chain(kick).chain(limbs).collect()
    }
}
