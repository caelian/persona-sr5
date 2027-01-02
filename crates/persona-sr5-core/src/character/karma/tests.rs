use super::*;
use crate::edit::new_character;
use crate::rules::shipped_rules;

impl Character {
    /// The same as `skill_plan`, by trying every set of groups.
    fn plan_by_trying_all(
        &self,
        rules: &Rules,
        points: u16,
        group_points: u16,
        free: Option<(&str, u8)>,
    ) -> SkillPlan {
        let rate = rules.point_buy.active_skill;
        let free_rating = |g: &str| free.filter(|&(f, _)| f == g).map_or(0, |(_, r)| r);
        let candidates = self.groups_to_buy(rules, free);
        let group_of = |pick: &SkillPick| {
            let skill = rules.skills.by_id(&pick.id)?;
            skill.group.as_deref().filter(|_| pick.detail.is_none())
        };

        let mut best = SkillPlan::default();
        for mask in 0..1u32 << candidates.len() {
            let bought: Vec<(&str, u8)> = (0..candidates.len())
                .filter(|i| mask & 1 << i != 0)
                .map(|i| candidates[i])
                .collect();
            let cost: u32 = bought
                .iter()
                .map(|&(g, r)| u32::from(r - free_rating(g)) * self.group_cost(rules, g).points)
                .sum();
            if cost > u32::from(group_points) {
                continue;
            }
            let mut value = 0;
            let items: Vec<Vec<(usize, u32)>> = self
                .skills
                .iter()
                .map(|pick| {
                    let cost = self.skill_cost(rules, &pick.id);
                    // Members of a bought or free group take no points (Core p.88, ruling A7).
                    if let Some(g) = group_of(pick) {
                        let bought = bought.iter().find(|&&(b, _)| b == g).map(|&(_, r)| r);
                        let base = bought.unwrap_or(free_rating(g));
                        if base > 0 {
                            value += cost.karma * steps(0, base, rate);
                            return vec![(0, 0)];
                        }
                    }
                    let specs = pick.specialization_count();
                    (0..=pick.rating)
                        .flat_map(|p| {
                            (0..=specs).map(move |q| {
                                let karma = cost.karma * steps(0, p, rate)
                                    + q as u32
                                        * u32::from(rules.point_buy.specialization)
                                        * cost.specializations;
                                let points = u32::from(p) * cost.points
                                    + q as u32 * cost.specialization_points;
                                (points as usize, karma)
                            })
                        })
                        .collect()
                })
                .collect();
            let (covered, options) = knapsack(&items, usize::from(points));
            if mask == 0 || value + covered > best.value {
                best = SkillPlan {
                    value: value + covered,
                    groups: bought.iter().map(|&(g, r)| (g.to_string(), r)).collect(),
                    points: self
                        .skills
                        .iter()
                        .zip(options)
                        .map(|(pick, o)| {
                            let specs = pick.specialization_count() + 1;
                            ((o / specs) as u8, (o % specs) as u8)
                        })
                        .collect(),
                };
            }
        }
        best
    }
}

/// Numbers that look random, the same in every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

/// Someone with `complete` whole groups and other skills, at ratings from 1 to 6.
fn skilled(rules: &Rules, dice: &mut Dice, complete: usize) -> Character {
    let mut groups: Vec<&str> = rules.skill_groups.iter().map(|g| &*g.id).collect();
    while groups.len() > complete {
        groups.remove(dice.below(groups.len() as u64) as usize);
    }
    let mut c = new_character(rules, None).unwrap();
    for skill in &rules.skills {
        let whole = skill.group.as_deref().is_some_and(|g| groups.contains(&g));
        if whole || dice.below(4) == 0 {
            let specializations = (0..dice.below(5).saturating_sub(2)).map(|n| n.to_string());
            c.skills.push(SkillPick {
                id: skill.id.clone(),
                rating: 1 + dice.below(6) as u8,
                custom_specializations: specializations.collect(),
                ..SkillPick::default()
            });
        }
    }
    for id in ["quality/uncouth", "quality/uneducated"] {
        if dice.below(3) == 0 {
            c.qualities.push(QualityPick {
                id: id.into(),
                ..QualityPick::default()
            });
        }
    }
    c
}

#[test]
fn skill_plans_are_those_of_trying_every_set_of_groups() {
    let rules = shipped_rules();
    let mut dice = Dice(5);
    let (mut bought, mut given) = (0, 0);
    for n in 0..60 {
        let c = skilled(&rules, &mut dice, n % 7);
        let free = [
            None,
            Some(("skill-group/sorcery", 2)),
            Some(("skill-group/conjuring", 4)),
        ];
        let free = free[dice.below(3) as usize];
        for row in rules.priority.values() {
            let (points, groups) = (row.skill_points, row.skill_group_points);
            let plan = c.skill_plan(&rules, points, groups, free);
            assert_eq!(
                plan,
                c.plan_by_trying_all(&rules, points, groups, free),
                "{c:?}"
            );
            bought += usize::from(plan.groups.len() > 1);
            given += usize::from(free.is_some());
        }
    }
    assert!(bought > 20 && given > 20, "{bought} {given}");
}

/// Trying every set of them froze the window for seconds.
#[test]
fn a_skill_plan_with_every_group() {
    let rules = shipped_rules();
    let all = rules.skill_groups.len();
    let c = skilled(&rules, &mut Dice(5), all);
    let plan = c.skill_plan(&rules, 0, 1000, None);
    assert_eq!(plan.groups.len(), all);
}
