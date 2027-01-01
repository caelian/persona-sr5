use super::*;
use crate::rules::{Gear, Limb, LimbExtent, LimbPlace};

/// Strength and Agility of a cyberlimb as it is sold (Core p.456, GRW p.462).
pub(crate) const LIMB_ATTRIBUTE: u8 = 3;

/// What a cyberlimb has values of its own for.
pub const LIMB_ATTRIBUTES: [Attribute; 2] = [Attribute::Strength, Attribute::Agility];

/// Nuyen for each point above that; it also adds 1 to the availability.
pub(super) const CUSTOMIZING_COST: u32 = 5000;

/// What of the body a limb replaces.
pub(super) type Spot = (LimbPlace, Option<Side>);

/// What a test that is no attack is made with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TestLimbs<'a> {
    One(&'a GearPick),
    Arms([Side; 2]),
    Legs,
    WholeBody,
}

/// Strength and Agility for a test with these limbs in place of the body's.
#[derive(Debug, PartialEq)]
pub struct LimbTest<'a> {
    pub limbs: TestLimbs<'a>,
    /// Coordinates them carefully, so that the weakest one counts, not the average.
    pub careful: bool,
    /// In the order of `LIMB_ATTRIBUTES`.
    pub values: [i32; 2],
    /// What they change about the dice, which have the body's.
    pub dice: [i32; 2],
}

impl GearPick {
    /// `None` for what is no limb, and while its side is missing.
    pub(super) fn spot(&self, rules: &Rules) -> Option<Spot> {
        let place = self.gear(rules)?.limb?.place;
        (self.side.is_some() == place.is_sided()).then_some((place, self.side))
    }

    fn customized(&self) -> [(&'static str, Attribute, Option<u8>); 2] {
        [
            (tr!("strength"), Attribute::Strength, self.strength),
            (tr!("agility"), Attribute::Agility, self.agility),
        ]
    }

    /// The points a cyberlimb is customized by, Strength and Agility together.
    pub(super) fn customizing(&self, rules: &Rules) -> u32 {
        if self.gear(rules).is_none_or(|g| g.limb.is_none()) {
            return 0;
        }
        let points = |n: u8| u32::from(n.saturating_sub(LIMB_ATTRIBUTE));
        let values = self.customized().into_iter().filter_map(|(.., n)| n);
        values.map(points).sum()
    }

    /// The Strength or Agility a cyberlimb was bought with, before enhancements.
    pub fn limb_base(&self, attribute: Attribute) -> Option<u8> {
        let mut values = self.customized().into_iter();
        let (.., value) = values.find(|(_, a, _)| *a == attribute)?;
        Some(value.unwrap_or(LIMB_ATTRIBUTE))
    }

    /// The limb's own Strength or Agility, enhancements included. The usual +4 is no limit
    /// to it (GRW p.461).
    pub(super) fn limb_attribute(&self, rules: &Rules, attribute: Attribute) -> Option<u8> {
        self.gear(rules)?.limb?;
        let base = self.limb_base(attribute)?;
        let enhances = |p: &&GearPick| p.gear(rules).is_some_and(|g| g.enhances == Some(attribute));
        let enhancement = self.with.iter().find(enhances).and_then(|p| p.rating);
        Some(base.saturating_add(enhancement.unwrap_or(0)))
    }

    pub(super) fn limb_problems(&self, gear: &Gear) -> Vec<String> {
        let mut problems = Vec::new();
        let sided = gear.limb.is_some_and(|l| l.place.is_sided());
        match self.side {
            None if sided => problems.push(tr!("needs a side").to_owned()),
            Some(_) if !sided => problems.push(tr!("takes no side").to_owned()),
            _ => {}
        }
        for (name, _, value) in self.customized() {
            match value {
                Some(_) if gear.limb.is_none() => problems.push(tr!("takes no {name}", name)),
                Some(n) if n <= LIMB_ATTRIBUTE => {
                    problems.push(tr!(
                        "needs no {name} up to {usual}",
                        name,
                        usual = LIMB_ATTRIBUTE
                    ));
                }
                _ => {}
            }
        }
        problems
    }
}

pub(super) fn spot_name((place, side): Spot) -> String {
    match side {
        Some(side) => tr!("{side} {place}", side = side.name(), place = place.name()),
        None => place.name().to_owned(),
    }
}

/// Rounded up (Core p.48, GRW p.50).
pub(super) fn rounded_average(values: impl ExactSizeIterator<Item = i32>) -> i32 {
    let count = values.len() as i32;
    (values.sum::<i32>() + count - 1) / count
}

/// Cyberlimbs, Core p.455-457, GRW p.461-463.
impl Character {
    pub(crate) fn limbs<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = (&'a GearPick, Limb)> {
        self.implants(rules).filter_map(|(p, g)| Some((p, g.limb?)))
    }

    /// The limbs that work: none does in dracoform.
    pub(crate) fn working_limbs<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = (&'a GearPick, Limb)> {
        self.limbs(rules).filter(|(p, _)| self.in_use(p))
    }

    /// The Strength or Agility of the limb as the body can stand it.
    pub fn limb_value(&self, rules: &Rules, pick: &GearPick, attribute: Attribute) -> Option<u8> {
        let value = pick.limb_attribute(rules, attribute)?;
        Some(self.frail(rules, attribute, value))
    }

    /// The value of the cyberlimb that replaces all of an arm, a leg or the like. What is left of
    /// a partly natural one is moved by the body.
    pub(super) fn full_limb(&self, rules: &Rules, attribute: Attribute, spot: Spot) -> Option<i32> {
        let mut limbs = self.working_limbs(rules);
        let (pick, _) =
            limbs.find(|(p, l)| l.extent == LimbExtent::Full && p.spot(rules) == Some(spot))?;
        self.limb_value(rules, pick, attribute).map(i32::from)
    }

    /// The values of each cyberlimb, then of those used together where one of them is cyber
    /// (Core p.455-456, GRW p.461).
    pub(crate) fn limb_tests<'a>(&'a self, rules: &'a Rules) -> Vec<LimbTest<'a>> {
        let body = LIMB_ATTRIBUTES.map(|a| self.part(rules, a).1);
        let test = |limbs, careful, values: [i32; 2]| LimbTest {
            limbs,
            careful,
            values,
            dice: [values[0] - body[0], values[1] - body[1]],
        };
        let single = self.working_limbs(rules).map(|(pick, _)| {
            let values =
                LIMB_ATTRIBUTES.map(|a| self.limb_value(rules, pick, a).unwrap_or(0).into());
            test(TestLimbs::One(pick), false, values)
        });
        let mut tests: Vec<_> = single.collect();
        let spots = |place| {
            let sides = self.sides(rules, place).iter();
            let sided = sides.map(|side| (place, Some(*side)));
            let single = (!place.is_sided()).then_some((place, None));
            sided.chain(single).collect::<Vec<Spot>>()
        };
        let (arms, legs) = (spots(LimbPlace::Arm), spots(LimbPlace::Leg));
        let body_places = rules.creation.whole_body.iter();
        let all = body_places.flat_map(|place| spots(*place)).collect();
        let mut together = vec![(TestLimbs::Arms(Side::FIRST), arms[..2].to_vec())];
        if arms.len() > 2 {
            together.push((TestLimbs::Arms(Side::SECOND), arms[2..].to_vec()));
        }
        together.extend([(TestLimbs::Legs, legs), (TestLimbs::WholeBody, all)]);
        for (limbs, spots) in together {
            let used = LIMB_ATTRIBUTES.map(|a| {
                let values = spots.iter().map(|spot| self.full_limb(rules, a, *spot));
                values.collect::<Vec<_>>()
            });
            if used[0].iter().all(Option::is_none) {
                continue;
            }
            let values = |i: usize| used[i].iter().map(move |n| n.unwrap_or(body[i]));
            let average = [0, 1].map(|i| rounded_average(values(i)));
            let weakest = [0, 1].map(|i| values(i).min().unwrap_or(0));
            let differs = weakest != average;
            tests.push(test(limbs, false, average));
            if differs {
                tests.push(test(limbs, true, weakest));
            }
        }
        tests
    }

    pub fn has_second_arms(&self, rules: &Rules) -> bool {
        self.stat_bonus(rules, Stat::SecondArms) > 0
    }

    /// The sides the character has something of the kind on. Each arm of a second pair can be
    /// replaced like the usual ones (ruling, user 2026-12-26).
    pub fn sides(&self, rules: &Rules, place: LimbPlace) -> &'static [Side] {
        match place {
            LimbPlace::Arm if self.has_second_arms(rules) => &Side::ALL,
            LimbPlace::Arm | LimbPlace::Leg => &Side::FIRST,
            LimbPlace::Torso | LimbPlace::Skull => &[],
        }
    }

    /// The place of the limb, e.g. "second left arm", where the character has none.
    pub(crate) fn place_missing(&self, rules: &Rules, pick: &GearPick) -> Option<String> {
        let spot = pick.spot(rules)?;
        let missing = |side| !self.sides(rules, spot.0).contains(&side);
        spot.1.is_some_and(missing).then(|| spot_name(spot))
    }

    /// The side a new limb of the kind goes to: the first one still free, left when none is.
    pub fn side_for(&self, rules: &Rules, gear: &Gear) -> Option<Side> {
        let place = gear.limb?.place;
        let taken = |side| {
            self.limbs(rules)
                .any(|(p, _)| p.spot(rules) == Some((place, side)))
        };
        let mut sides = self.sides(rules, place).iter().copied();
        let free = sides.find(|side| !taken(Some(*side)));
        place.is_sided().then(|| free.unwrap_or(Side::Left))
    }

    /// The place of the limb, e.g. "left arm", when another one is there: a hand and a lower
    /// arm are never on the same arm.
    pub(crate) fn place_taken(&self, rules: &Rules, pick: &GearPick) -> Option<String> {
        let spot = pick.spot(rules)?;
        let taken = self.limbs(rules).any(|(p, _)| p.spot(rules) == Some(spot));
        taken.then(|| spot_name(spot))
    }

    pub(super) fn limb_place_problems(&self, rules: &Rules) -> Vec<Problem> {
        let mut problems = Vec::new();
        let mut taken = Vec::new();
        for (pick, _) in self.limbs(rules) {
            let Some(spot) = pick.spot(rules) else {
                continue;
            };
            if taken.contains(&spot) {
                let problem = tr!("the {place} is replaced already", place = spot_name(spot));
                problems.push(Problem::of_item(&pick.id, problem));
            }
            taken.push(spot);
        }
        // Each has its own parts.
        for (pick, _) in self.limbs(rules).filter(|(p, _)| p.quantity > 1) {
            problems.push(Problem::of_item(&pick.id, tr!("one entry for each limb")));
        }
        problems
    }

    /// The Physical boxes they give together: half ones add up, and what is left of one is
    /// rounded up like everything without a rule of its own (Core p.48, GRW p.50;
    /// ruling, user 2026-12-23).
    pub(super) fn limb_boxes(&self, rules: &Rules) -> i32 {
        let limbs = self.working_limbs(rules);
        let halves: i32 = limbs.map(|(_, l)| l.extent.half_boxes()).sum();
        (halves + 1) / 2
    }

    /// What works only in both legs, with the Rating the two have in common.
    fn jacks(&self, rules: &Rules) -> (Vec<&GearPick>, bool) {
        let parts = self.gear.iter().flat_map(|p| &p.with);
        let both = |p: &&GearPick| p.gear(rules).is_some_and(|g| g.both_legs);
        let jacks: Vec<_> = parts.filter(both).collect();
        let work = matches!(jacks[..], [a, b] if a.rating == b.rating);
        (jacks, work)
    }

    /// Whether the part is the one of the working pair that stands for both.
    pub(super) fn jacks_count(&self, rules: &Rules, pick: &GearPick) -> bool {
        let (jacks, work) = self.jacks(rules);
        work && std::ptr::eq(jacks[0], pick)
    }

    /// Whether what the item does with WiFi counts; a pair needs it in both legs.
    pub(super) fn wifi_on(&self, rules: &Rules, pick: &GearPick) -> bool {
        let pair = pick.gear(rules).is_some_and(|g| g.both_legs);
        !pick.offline && !(pair && self.jacks(rules).0.iter().any(|p| p.offline))
    }

    pub(super) fn limb_report(&self, rules: &Rules, report: &mut CreationReport) {
        for (pick, _) in self.limbs(rules) {
            if let Some(place) = self.place_missing(rules, pick) {
                let problem = Problem::of_item(&pick.id, tr!("there is no {place}", place));
                report.errors.push(problem);
            }
            for (name, attribute, value) in pick.customized() {
                let max = self.attribute_max(rules, attribute).unwrap_or(0);
                if let Some(value) = value.filter(|n| *n > max) {
                    let problem = Problem::of_item(
                        &pick.id,
                        tr!("{name} {value}, at most {max}", name, value, max),
                    );
                    report.errors.push(problem);
                }
            }
        }
        if let (jacks, false) = self.jacks(rules)
            && let Some(jack) = jacks.first()
        {
            let problem = Problem::of_item(&jack.id, tr!("needs the same rating in both legs"));
            report.errors.push(problem);
        }
    }
}
