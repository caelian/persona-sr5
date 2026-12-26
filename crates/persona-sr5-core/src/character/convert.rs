use super::*;

impl Character {
    /// Switches a point-buy character to Priority or Sum to Ten: picks the letters
    /// whose points cover the most of its Karma and writes those points. A magic
    /// type takes a letter that offers it at no more than its rating (value: the
    /// type's Karma and the free ranks), else E; free skills are left to the user.
    /// Resources pay for nuyen bought with Karma first, the rest stays bought.
    /// On a tie the better Resources letter wins. Other methods are left alone.
    pub fn convert_from_point_buy(&mut self, rules: &Rules, sum_to_ten: bool) {
        let Creation::PointBuy { level } = self.creation else {
            return;
        };
        self.split_groups(rules);
        let row = |l: Priority| &rules.priority[&l];
        let rate = rules.point_buy.attribute;
        let edge = self.attribute_items(rules, &[Attribute::Edge]);
        let natural: Vec<_> = NATURAL
            .into_iter()
            .filter(|&a| a != Attribute::Edge)
            .collect();
        let attributes = self.attribute_items(rules, &natural);
        let attribute =
            LETTERS.map(|l| knapsack(&attributes, usize::from(row(l).attribute_points)));

        let play_level = level.unwrap_or(Level::Standard);
        let gear = |l: Priority| {
            let covered = row(l).resources[&play_level] / rules.creation.nuyen_per_karma;
            covered.min(u32::from(self.gear_karma))
        };

        let lost = self.essence_loss(rules);
        let left = |rating: u8| rating.saturating_sub(lost);
        // (letter, value, magic attribute and its special-point items, free aspect group)
        let mut choices = Vec::new();
        let magic_items = |attribute, start: u8| -> (Attribute, Vec<(usize, u32)>) {
            // What Essence loss eats has to be bought too, but is worth nothing.
            let ranks = 0..=self
                .natural(rules, attribute)
                .saturating_add(lost)
                .saturating_sub(start);
            let items = ranks.map(|p| {
                let value = steps(left(start), left(start + p), rate);
                (usize::from(p), value)
            });
            (attribute, items.collect())
        };
        let kind = self
            .magic
            .as_ref()
            .and_then(|m| rules.magic_types.iter().find(|t| t.id == m.kind));
        if let (Some(magic), Some(kind)) = (&self.magic, kind) {
            let rating = self.natural(rules, kind.attribute);
            let karma = rules.point_buy.magic_type_karma.get(&kind.id);
            for l in LETTERS {
                let Some(option) = row(l).magic.get(&kind.id) else {
                    continue;
                };
                let free_group = option
                    .free_skill_groups
                    .as_ref()
                    .zip(magic.aspect.as_deref())
                    .filter(|(c, aspect)| c.groups.iter().any(|g| g == aspect))
                    .map(|(c, aspect)| (aspect, c.rating));
                // Free group ranks must not add to what the character has.
                let covered = free_group.is_none_or(|(g, r)| {
                    rules.members(g).all(|s| {
                        self.skills
                            .iter()
                            .any(|p| p.id == s.id && p.detail.is_none() && p.rating >= r)
                    })
                });
                if left(option.rating) > rating || !covered {
                    continue;
                }
                let value = karma.map_or(0, |&k| u32::from(k))
                    + steps(
                        left(rules.point_buy.magic_type_rating),
                        left(option.rating),
                        rate,
                    );
                let magic = magic_items(kind.attribute, option.rating);
                choices.push((l, value, Some(magic), free_group));
            }
        }
        if choices.is_empty() {
            // A drake without a magic type has Magic all the same.
            let drake = self.magic_start(rules).filter(|_| self.magic.is_none());
            let magic = drake.map(|(attribute, start)| magic_items(attribute, start));
            choices.push((Priority::E, 0, magic, None));
        }
        let special: Vec<_> = choices
            .iter()
            .map(|(_, _, magic, _)| {
                let mut items = edge.clone();
                items.extend(magic.iter().map(|(_, i)| i.clone()));
                LETTERS.map(|l| {
                    let points = row(l).special_attribute_points.get(&self.metatype)?;
                    Some(knapsack(&items, usize::from(*points)))
                })
            })
            .collect();
        let skill: Vec<_> = choices
            .iter()
            .map(|&(_, _, _, free)| {
                LETTERS.map(|l| {
                    let r = row(l);
                    self.skill_plan(rules, r.skill_points, r.skill_group_points, free)
                })
            })
            .collect();

        let mut best: Option<((u32, Reverse<Priority>), usize, Priorities)> = None;
        for (c, m, a, s) in (0..choices.len()).flat_map(|c| {
            LETTERS.into_iter().flat_map(move |m| {
                LETTERS
                    .into_iter()
                    .flat_map(move |a| LETTERS.into_iter().map(move |s| (c, m, a, s)))
            })
        }) {
            let (magic, magic_value, ..) = choices[c];
            let resources = if sum_to_ten {
                let cost: u8 = [m, a, s, magic]
                    .map(|l| row(l).sum_to_ten_cost)
                    .iter()
                    .sum();
                rules
                    .creation
                    .sum_to_ten_total
                    .checked_sub(cost)
                    .and_then(|rest| {
                        LETTERS
                            .into_iter()
                            .find(|&l| row(l).sum_to_ten_cost == rest)
                    })
            } else {
                let used = [m, a, s, magic];
                let distinct = BTreeSet::from(used).len() == used.len();
                LETTERS
                    .into_iter()
                    .find(|l| !used.contains(l))
                    .filter(|_| distinct)
            };
            let (Some(resources), Some((meta, _))) = (resources, &special[c][m as usize]) else {
                continue;
            };
            let value = magic_value
                + meta
                + attribute[a as usize].0
                + skill[c][s as usize].value
                + gear(resources);
            let key = (value, Reverse(resources));
            if best.as_ref().is_none_or(|(k, ..)| key > *k) {
                let priorities = Priorities {
                    metatype: m,
                    attributes: a,
                    magic,
                    skills: s,
                    resources,
                };
                best = Some((key, c, priorities));
            }
        }
        let Some((_, c, p)) = best else { return };
        let special = &special[c][p.metatype as usize];
        let magic = self.magic_start(rules).map(|(a, _)| a);
        let magic = magic.map(|a| (a, self.natural(rules, a)));
        self.gear_karma -= gear(p.resources) as u8;

        self.creation = match sum_to_ten {
            false => Creation::Priority {
                level,
                priorities: p,
            },
            true => Creation::SumToTen {
                level,
                priorities: p,
            },
        };
        let (_, special_points) = special.as_ref().expect("checked above");
        let special_attributes = [Attribute::Edge]
            .into_iter()
            .chain(choices[c].2.as_ref().map(|(a, _)| *a));
        let picks = natural
            .iter()
            .copied()
            .zip(&attribute[p.attributes as usize].1);
        self.attribute_points = picks
            .chain(special_attributes.zip(special_points))
            .filter(|(_, n)| **n > 0)
            .map(|(a, &n)| (a, n as u8))
            .collect();
        // Another start loses another part of its rating to the Essence.
        if let Some((attribute, rating)) = magic {
            self.set_natural(rules, attribute, rating);
        }
        let plan = &skill[c][p.skills as usize];
        self.skill_groups = plan.groups.iter().cloned().collect();
        for (pick, &(points, specialization_points)) in self.skills.iter_mut().zip(&plan.points) {
            pick.points = points;
            pick.specialization_points = specialization_points;
        }
        // Members at the group rating need no entry unless specialized.
        let in_group: Vec<_> = self
            .skills
            .iter()
            .map(|pick| {
                let skill = rules.skills.iter().find(|s| s.id == pick.id)?;
                let rating = self.group_rating(rules, skill.group.as_ref()?);
                (rating > 0).then_some(rating)
            })
            .collect();
        let mut in_group = in_group.into_iter();
        self.skills.retain(|pick| {
            let in_group = in_group.next().flatten();
            !(pick.detail.is_none()
                && in_group == Some(pick.rating)
                && pick.specializations.is_empty()
                && pick.custom_specializations.is_empty())
        });
    }
}
