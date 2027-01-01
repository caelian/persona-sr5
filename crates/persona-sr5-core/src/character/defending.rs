use super::*;
use crate::rules::{Accuracy, Weapon};

static DODGING: SkillId = SkillId::new("skill/gymnastics");
static BLOCKING: SkillId = SkillId::new("skill/unarmed-combat");
const PARRYING: [&str; 3] = ["skill/blades", "skill/clubs", "skill/exotic-melee-weapon"];

/// A way to defend for a price in Initiative (Core p.168, p.191-192, GRW p.170-171).
#[derive(Debug)]
pub struct Defending<'a> {
    pub way: DefenseWay<'a>,
    /// Of the Defense Test.
    pub pool: DicePool<'a>,
    /// What a skill brings to the test.
    pub limit: Option<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DefenseWay<'a> {
    Dodge,
    Block,
    /// With the weapon in hand, by its skill and, for an exotic one, the detail of that.
    Parry {
        weapon: &'a GearPick,
        skill: &'a SkillId,
        detail: Option<Picked>,
    },
    Full,
}

impl DefenseWay<'_> {
    /// Off the Initiative Score.
    pub fn price(&self) -> u8 {
        match self {
            DefenseWay::Full => 10,
            _ => 5,
        }
    }

    /// The skill that is added, with its detail.
    pub fn skill(&self) -> Option<(&SkillId, Option<&Picked>)> {
        match self {
            DefenseWay::Dodge => Some((&DODGING, None)),
            DefenseWay::Block => Some((&BLOCKING, None)),
            DefenseWay::Parry { skill, detail, .. } => Some((skill, detail.as_ref())),
            DefenseWay::Full => None,
        }
    }
}

impl Character {
    /// The ways the character has: those with a skill only where it is learned or comes from a
    /// skillsoft, as defaulting would add nothing.
    pub fn ways_to_defend<'a>(&'a self, rules: &'a Rules) -> Vec<Defending<'a>> {
        let physical = self.limit(rules, Limit::Physical).total();
        let mut ways: Vec<Defending> = [DefenseWay::Dodge, DefenseWay::Block]
            .into_iter()
            .filter_map(|way| self.defending(rules, way, physical))
            .collect();
        for (weapon, host, with) in self.melee_weapons(rules) {
            let way = DefenseWay::Parry {
                weapon,
                skill: &with.skill,
                detail: self.exotic_detail(rules, weapon),
            };
            let own = match with.accuracy {
                Some(Accuracy::Fixed(own)) => own,
                Some(Accuracy::Limit(_)) => physical,
                None => continue,
            };
            // The Accuracy, not the Physical limit (GRW p.170, p.189; Core p.191 has the latter).
            let more = self.attack(rules, weapon, host, with).accuracy;
            let limit = (i32::from(own) + more).clamp(0, u8::MAX.into()) as u8;
            // A weapon can have more than one way to attack.
            if ways.iter().all(|known| known.way != way) {
                ways.extend(self.defending(rules, way, limit));
            }
        }
        let mut pool = self.test_pool(rules, Test::Defense);
        pool.base.push(self.part(rules, Attribute::Willpower));
        ways.push(Defending {
            way: DefenseWay::Full,
            pool,
            limit: None,
        });
        ways
    }

    /// Those that are held, with what they are part of.
    fn melee_weapons<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = (&'a GearPick, Option<&'a GearPick>, &'a Weapon)> {
        let own = self.weapons(rules);
        let held = own.filter(|(pick, _, host)| self.carrier(rules, pick, *host).is_none());
        let ways = held.flat_map(|(pick, gear, host)| {
            let ways = gear.weapons.iter();
            ways.map(move |weapon| (pick, host, weapon))
        });
        ways.filter(|(_, _, weapon)| PARRYING.contains(&&*weapon.skill))
    }

    /// The Defense Test with the Rating of the skill, and with what helps that.
    fn defending<'a>(
        &'a self,
        rules: &'a Rules,
        way: DefenseWay<'a>,
        limit: u8,
    ) -> Option<Defending<'a>> {
        let (skill, detail) = way.skill()?;
        let parried = match &way {
            DefenseWay::Parry { weapon, .. } => Some(*weapon),
            _ => None,
        };
        let covered = match &way {
            DefenseWay::Block => vec!["blocking".to_owned()],
            DefenseWay::Parry { .. } => vec!["parrying".to_owned()],
            _ => Vec::new(),
        };
        let by_skill = self.defense_skill_pool(rules, skill, detail, &covered)?;
        let rated =
            |part: &&(BasePart, i32)| matches!(part.0, BasePart::Rating | BasePart::Skillsoft);
        let rating = *by_skill.base.iter().find(rated)?;
        let mut pool = self.test_pool(rules, Test::Defense);
        pool.base.push(rating);
        for bonus in by_skill.bonuses {
            let helps = match bonus.kind {
                BonusKind::Dice | BonusKind::Glitch => true,
                // Skillwires raise the Physical limit; Accuracy has its bonuses in it.
                BonusKind::Limit => {
                    parried.is_none() && matches!(bonus.source, Source::Gear { .. })
                }
                _ => false,
            };
            // What helps with everything is in both.
            let known = pool.bonuses.iter().any(|b| {
                (b.kind, b.scope, b.when, b.source)
                    == (bonus.kind, bonus.scope, bonus.when, bonus.source)
            });
            if helps && !known {
                pool.bonuses.push(bonus);
            }
        }
        // Core p.168, GRW p.170.
        pool.bonuses
            .extend(parried.and_then(|weapon| self.focus_bonus(weapon)));
        Some(Defending {
            way,
            pool,
            limit: Some(limit),
        })
    }
}
