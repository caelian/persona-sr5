use super::*;

/// The lowest Connection that Friends in High Places pays for (RF p.147, SL-DE p.126).
const HIGH_CONNECTION: u8 = 8;

impl Character {
    /// Karma spent and available, in play what the career's log says. At creation contacts
    /// cost only beyond the free Charisma allowance; negative qualities give Karma back.
    pub fn karma_budget(&self, rules: &Rules) -> (i64, i64) {
        if let Some(career) = &self.career {
            return career.karma_budget(rules);
        }
        let karma = self.karma(rules);
        let budget = self
            .level_rules(rules)
            .map_or(rules.point_buy.starting_karma, |l| l.starting_karma);
        let spent = i64::from(
            karma.metatype
                + karma.magic_type
                + karma.attributes
                + karma.spells
                + karma.complex_forms
                + karma.sprites
                + karma.power_points
                + karma.initiation
                + karma.magical_groups
                + karma.enhancements
                + karma.active_skills
                + karma.specializations
                + karma.knowledge
                + karma
                    .contacts
                    .saturating_sub(self.free_contact_karma(rules))
                + karma.positive_qualities
                + karma.foci
                + karma.gear,
        ) - i64::from(karma.negative_qualities)
            - i64::from(karma.swapped_spells);
        (spent, i64::from(budget))
    }

    /// Nuyen to spend: the Resources priority's and what Karma was turned into; in play what
    /// carried over and what came in since.
    pub fn nuyen(&self, rules: &Rules) -> u32 {
        if let Some(career) = &self.career {
            return career.nuyen(rules);
        }
        let resources = match &self.creation {
            Creation::PointBuy { .. } => 0,
            Creation::Priority { priorities, .. } | Creation::SumToTen { priorities, .. } => {
                let row = &rules.priority[&priorities.resources];
                self.creation.level().map_or(0, |l| row.resources[&l])
            }
        };
        resources
            + u32::from(self.gear_karma) * rules.creation.nuyen_per_karma
            + self.borrowed_nuyen(rules)
    }

    fn borrowed_nuyen(&self, rules: &Rules) -> u32 {
        self.stat_bonus(rules, Stat::BorrowedNuyen).max(0) as u32
    }

    /// Most Karma that may be turned into nuyen.
    pub fn gear_karma_max(&self, rules: &Rules) -> u8 {
        if self.borrowed_nuyen(rules) > 0 {
            return 0;
        }
        let usual = self
            .level_rules(rules)
            .map_or(rules.point_buy.gear_karma_max, |l| l.gear_karma_max);
        let raised = self.stat_bonus(rules, Stat::GearKarma).clamp(0, 255) as u8;
        usual.max(raised)
    }

    /// Connection and Loyalty that Charisma pays for.
    pub fn free_contact_karma(&self, rules: &Rules) -> u32 {
        let rate = self
            .level_rules(rules)
            .map_or(rules.point_buy.contact_karma_per_charisma, |l| {
                l.contact_karma_per_charisma
            });
        u32::from(self.natural(rules, Attribute::Charisma)) * u32::from(rate)
    }

    /// The free Karma for contacts of a high Connection alone.
    pub fn high_contact_karma(&self, rules: &Rules) -> u32 {
        let rate = self.stat_bonus(rules, Stat::HighContacts).max(0) as u32;
        u32::from(self.natural(rules, Attribute::Charisma)) * rate
    }

    /// Whether the free Karma for contacts of a high Connection pays for this one, and it alone.
    pub(crate) fn is_high_contact(&self, rules: &Rules, contact: &Contact) -> bool {
        contact.organization.is_none()
            && contact.connection >= HIGH_CONNECTION
            && self.high_contact_karma(rules) > 0
    }

    /// Knapsack items for attribute points: option `p` puts `p` points on the
    /// lowest ranks above the metatype minimum.
    pub(super) fn attribute_items(
        &self,
        rules: &Rules,
        attributes: &[Attribute],
    ) -> Vec<Vec<(usize, u32)>> {
        let metatype = rules.metatype(&self.metatype);
        attributes
            .iter()
            .map(|&a| {
                let min = metatype
                    .and_then(|m| m.attributes.get(a))
                    .map_or(0, |r| r.min);
                let rating = self.natural(rules, a).max(min);
                (0..=rating - min)
                    .map(|p| {
                        (
                            usize::from(p),
                            steps(min, min + p, rules.point_buy.attribute),
                        )
                    })
                    .collect()
            })
            .collect()
    }

    /// Skill and group points placed to save the most Karma at Priority rates.
    /// A group is bought at its lowest member's rating, only when every member is listed.
    /// `free` is the aspect group the magic priority gives, with its rating.
    pub(super) fn skill_plan(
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

        // Each skill with the group that may cover it.
        let skills: Vec<(&SkillPick, CostFactors, Option<&str>)> = self
            .skills
            .iter()
            .map(|pick| (pick, self.skill_cost(rules, &pick.id), group_of(pick)))
            .collect();
        // What points can cover of a skill whose group is given or bought at `base`.
        let options = |&(pick, cost, _): &(&SkillPick, CostFactors, _), base: u8| {
            // Members of a bought or free group take no points (Core p.88, ruling A7).
            if base > 0 {
                return vec![(0, cost.karma * steps(0, base, rate))];
            }
            (0..=pick.rating)
                .flat_map(|p| {
                    (0..=pick.specialization_count()).map(move |q| {
                        let karma = cost.karma * steps(0, p, rate)
                            + q as u32
                                * u32::from(rules.point_buy.specialization)
                                * cost.specializations;
                        let points =
                            u32::from(p) * cost.points + q as u32 * cost.specialization_points;
                        (points as usize, karma)
                    })
                })
                .collect()
        };

        // The most Karma covered by each number of group points and of skill points, with a bit
        // for each group bought for it. On a tie, a later group is rather not bought.
        type Covered = (u32, Reverse<u32>);
        let with = |row: &[Covered], group: Option<&str>, base: u8| {
            let members = skills.iter().filter(|(.., g)| *g == group);
            members.fold(row.to_vec(), |row, skill| {
                with_item(&row, &options(skill, base), |(value, groups), more| {
                    (value + more, groups)
                })
            })
        };
        let mut others: BTreeSet<Option<&str>> = skills.iter().map(|(.., g)| *g).collect();
        for (group, _) in &candidates {
            others.remove(&Some(*group));
        }
        let nothing = vec![(0, Reverse(0)); usize::from(points) + 1];
        let row = others.into_iter().fold(nothing, |row, group| {
            with(&row, group, group.map_or(0, free_rating))
        });
        let mut best = vec![row; usize::from(group_points) + 1];
        for (i, &(group, rating)) in candidates.iter().enumerate() {
            let free = free_rating(group);
            let price = u32::from(rating - free) * self.group_cost(rules, group).points;
            best = (0..best.len())
                .map(|budget| {
                    let apart = with(&best[budget], Some(group), free);
                    let Some(rest) = budget.checked_sub(price as usize) else {
                        return apart;
                    };
                    let bought = with(&best[rest], Some(group), rating)
                        .into_iter()
                        .map(|(value, Reverse(groups))| (value, Reverse(groups | 1 << i)));
                    apart
                        .into_iter()
                        .zip(bought)
                        .map(|(a, b)| a.max(b))
                        .collect()
                })
                .collect();
        }
        let (_, Reverse(groups)) = best[usize::from(group_points)][usize::from(points)];
        let bought: BTreeMap<&str, u8> = (0..candidates.len())
            .filter(|i| groups & 1 << i != 0)
            .map(|i| candidates[i])
            .collect();

        let items: Vec<_> = skills
            .iter()
            .map(|skill| {
                let base = skill.2.map_or(0, |g| {
                    bought.get(g).copied().unwrap_or_else(|| free_rating(g))
                });
                options(skill, base)
            })
            .collect();
        let (value, chosen) = knapsack(&items, usize::from(points));
        SkillPlan {
            value,
            groups: bought.iter().map(|(&g, &r)| (g.to_string(), r)).collect(),
            points: self
                .skills
                .iter()
                .zip(chosen)
                .map(|(pick, o)| {
                    let specs = pick.specialization_count() + 1;
                    ((o / specs) as u8, (o % specs) as u8)
                })
                .collect(),
        }
    }

    /// The groups that group points can buy, each at its lowest member's rating: those with every
    /// member listed, above the rating the `free` one has.
    fn groups_to_buy<'a>(&self, rules: &'a Rules, free: Option<(&str, u8)>) -> Vec<(&'a str, u8)> {
        let free_rating = |g: &str| free.filter(|&(f, _)| f == g).map_or(0, |(_, r)| r);
        rules
            .skill_groups
            .iter()
            .filter_map(|g| {
                let ratings: Option<Vec<u8>> = rules
                    .members(&g.id)
                    .map(|s| {
                        let pick = self
                            .skills
                            .iter()
                            .find(|p| p.id == s.id && p.detail.is_none());
                        pick.map(|p| p.rating)
                    })
                    .collect();
                let lowest = ratings?.into_iter().min()?;
                (lowest > free_rating(&g.id) && self.group_available(rules, &g.id))
                    .then_some((g.id.as_str(), lowest))
            })
            .collect()
    }

    /// Karma per line at the advancement rates (Core p.103-107). Ranks from points
    /// are free and come first. Unknown ids cost nothing; run `check` first.
    pub fn karma(&self, rules: &Rules) -> Karma {
        let rates = &rules.point_buy;
        let point_buy = matches!(self.creation, Creation::PointBuy { .. });
        let mut karma = Karma::default();
        if point_buy {
            karma.metatype = rates
                .metatype_karma
                .get(&self.metatype)
                .copied()
                .map_or(0, u32::from);
            karma.magic_type = self
                .magic
                .as_ref()
                .and_then(|m| rates.magic_type_karma.get(&m.kind))
                .map_or(0, |&k| u32::from(k));
        } else {
            let metatype = rules.metatype(&self.metatype);
            karma.metatype = metatype.map_or(0, |m| u32::from(m.priority_karma));
        }
        karma.gear = u32::from(self.gear_karma);
        let bonded = self.bonded_foci();
        karma.foci = bonded.map(|(p, n)| self.bonding_karma(rules, p) * n).sum();
        karma.spells = self.formula_karma(rules);
        let (free, _) = self.complex_form_limits(rules);
        let forms = self.magic.as_ref().map_or(0, |m| m.complex_forms.len());
        karma.complex_forms = u32::try_from(forms.saturating_sub(free)).unwrap_or(u32::MAX)
            * u32::from(rates.complex_form);
        let sprites = self.magic.iter().flat_map(|m| &m.sprites);
        let tasks: u32 = sprites.map(|s| u32::from(s.tasks)).sum();
        karma.sprites = tasks * u32::from(rates.sprite_task);
        karma.power_points = self
            .magic
            .as_ref()
            .and_then(|m| m.power_points)
            .map_or(0, |p| u32::from(p) * u32::from(rates.power_point));
        let grades = (1..=u8::MAX).zip(self.initiations());
        karma.initiation = grades.map(|(grade, i)| i.karma(rules, grade)).sum();
        karma.magical_groups = (self.magical_groups().iter())
            .map(|_| u32::from(rules.creation.group_bond))
            .sum();
        let enhancements = self.magic.iter().flat_map(|m| &m.enhancements);
        karma.enhancements = enhancements
            .map(|_| u32::from(Self::enhancement_price(rules)))
            .sum();

        for &attribute in self.attributes.keys() {
            karma.attributes += self.attribute_karma(rules, attribute);
        }

        for pick in &self.skills {
            let Some(skill) = rules.skills.by_id(&pick.id) else {
                continue;
            };
            let base = skill
                .group
                .as_ref()
                .map_or(0, |g| self.group_rating(rules, g))
                .max(self.free_skill_rating(rules, &pick.id));
            let cost = self.skill_cost(rules, &skill.id);
            // Point-buy pays for the members of a group together, below.
            if !(point_buy && skill.group.is_some() && pick.detail.is_none()) {
                karma.active_skills += cost.karma
                    * steps(
                        base.saturating_add(pick.points),
                        pick.rating,
                        rates.active_skill,
                    );
            }
            let specializations = pick.specialization_count();
            karma.specializations +=
                cost.specializations_karma(rules, specializations, pick.specialization_points);
        }
        if point_buy {
            let groups = rules.skill_groups.iter();
            let groups = groups.map(|g| self.cheapest_group(rules, &g.id).1);
            karma.active_skills += groups.sum::<u32>();
        }

        karma.knowledge = self.knowledge_ranks(rules, |k, cost| {
            cost.karma * steps(k.points, k.rating.unwrap_or(0), rates.knowledge_skill)
        });
        for k in self.knowledge.iter().filter(|k| !k.native) {
            let cost = self.knowledge_cost(rules, k);
            // Core p.107 / GRW p.106: the same for active, knowledge and language skills.
            karma.specializations += cost.specializations_karma(
                rules,
                k.specialization_count(),
                k.specialization_points,
            );
        }
        for contact in &self.contacts {
            let cost = contact.karma(rules);
            if contact.organization.is_some() {
                // RF p.177 / SL-DE p.181.
                karma.positive_qualities += cost;
            } else if !self.is_high_contact(rules, contact) {
                karma.contacts += cost;
            }
        }

        let mut mastery = 0;
        for pick in &self.qualities {
            let Some(quality) = rules.qualities.by_id(&pick.id) else {
                continue;
            };
            if self.quality_is_free(rules, pick) {
                continue;
            }
            let cost = self.quality_karma(quality, pick);
            if quality.mastery.is_some() {
                mastery += u32::from(cost);
            }
            match quality.kind {
                QualityKind::Positive => {
                    karma.positive_qualities += u32::from(cost);
                    if quality.drake.is_some() {
                        karma.drake = u32::from(cost);
                    }
                }
                QualityKind::Negative => karma.negative_qualities += u32::from(cost),
            }
        }
        karma.swapped_spells = self.swap_karma(rules).min(mastery);
        karma
    }

    /// The rating to buy the group at for its members' ratings to cost the least Karma, and what
    /// they all cost then. Point-buy creation only: RF p.64 says it works like Character
    /// Advancement, so a group is bought up to its lowest member at most, then members are
    /// raised alone. In play nothing is split again.
    pub(super) fn cheapest_group(&self, rules: &Rules, group: &str) -> (u8, u32) {
        let rates = &rules.point_buy;
        let members = rules.members(group).map(|s| {
            let rating = self.skill_rating(rules, &s.id, None);
            (rating, self.skill_cost(rules, &s.id).karma)
        });
        let members: Vec<(u8, u32)> = members.collect();
        let lowest = members.iter().map(|&(rating, _)| rating).min().unwrap_or(0);
        let most = if self.group_available(rules, group) {
            lowest
        } else {
            0
        };
        let factor = self.group_cost(rules, group).karma;
        let cost = |at: u8| -> u32 {
            let alone = members.iter();
            let alone = alone.map(|&(to, factor)| factor * steps(at, to, rates.active_skill));
            factor * steps(0, at, rates.skill_group) + alone.sum::<u32>()
        };
        let all = (0..=most).rev().map(|at| (at, cost(at)));
        all.min_by_key(|&(_, karma)| karma).unwrap_or_default()
    }

    /// The quality's listed Karma less what a drake still owes, plus another
    /// element's, free or not.
    pub fn quality_karma(&self, quality: &Quality, pick: &QualityPick) -> u16 {
        let magic = self.magic.as_ref();
        let is_aspected = magic.is_some_and(|m| m.kind == ASPECTED_MAGICIAN);
        let aspected = quality.mastery.as_ref().and_then(|m| m.aspected_karma);
        let aspected = aspected.filter(|_| is_aspected);
        let listed = aspected.or(quality.karma).unwrap_or_else(|| {
            let rated = pick
                .rating
                .and_then(|r| quality.ratings.get(usize::from(r).checked_sub(1)?));
            let parts = quality.chosen_options(&pick.parts).map(|o| o.karma).sum();
            rated.copied().unwrap_or(parts)
        });
        let drake = quality.drake.as_ref();
        let element = drake.filter(|d| pick.element.as_ref().is_some_and(|e| *e != d.element));
        listed.saturating_sub(u16::from(pick.owed)) + element.map_or(0, |d| d.element_karma)
    }

    /// Whether the tradition gives the picked quality for no Karma.
    pub fn quality_is_free(&self, rules: &Rules, pick: &QualityPick) -> bool {
        self.tradition(rules)
            .is_some_and(|t| t.free_qualities.contains(&pick.id))
            || self
                .free_mastery(rules)
                .is_some_and(|free| std::ptr::eq(free, pick))
    }

    /// The pick the tradition's free mastery quality covers: the dearest that fits.
    pub(super) fn free_mastery(&self, rules: &Rules) -> Option<&QualityPick> {
        let max = self.tradition(rules)?.free_mastery?;
        let cost = |pick: &QualityPick| {
            let quality = rules.qualities.by_id(&pick.id)?;
            quality.mastery.as_ref()?;
            Some(self.quality_karma(quality, pick)).filter(|cost| *cost <= max)
        };
        self.qualities
            .iter()
            .filter(|p| cost(p).is_some())
            .max_by_key(|p| cost(p))
    }

    /// Karma for one attribute's ranks above its start plus points. The start is
    /// the metatype minimum, or the magic type's rating for Magic and Resonance;
    /// Essence loss comes off before the Karma (ruling, user 2026-12-23).
    pub fn attribute_karma(&self, rules: &Rules, attribute: Attribute) -> u32 {
        let start = match self.magic_start(rules) {
            Some((a, start)) if a == attribute => Some(start),
            _ => rules
                .metatype(&self.metatype)
                .and_then(|m| m.attributes.get(attribute))
                .map(|range| range.min),
        };
        let Some(start) = start else { return 0 };
        let rating = self.natural(rules, attribute);
        let points = self.attribute_points.get(&attribute).copied().unwrap_or(0);
        let before_karma = start.saturating_add(points);
        steps(
            // In play more can be lost than creation gave.
            before_karma.saturating_sub(self.rating_loss(rules, attribute)),
            rating,
            rules.point_buy.attribute,
        )
    }

    /// The factors of the `cost` effects whose skill set `covers` is true for.
    fn cost(&self, rules: &Rules, covers: impl Fn(&SkillSet, Source) -> bool) -> CostFactors {
        let mut cost = CostFactors::ONE;
        self.each_effect(rules, |effect, pick| {
            if let Effect::Cost {
                skills,
                factor,
                skill_points,
                specializations,
            } = effect
                && covers(skills, pick)
            {
                let factor = u32::from(*factor);
                cost.karma *= factor;
                if *skill_points {
                    cost.points *= factor;
                }
                if *specializations {
                    cost.specializations *= factor;
                }
                if *skill_points && *specializations {
                    cost.specialization_points *= factor;
                }
            }
        });
        cost
    }

    /// A group costs more when any member does.
    pub(super) fn group_cost(&self, rules: &Rules, group: &str) -> CostFactors {
        self.cost(rules, |set, pick| {
            rules.members(group).any(|s| covers(set, pick, s))
        })
    }

    pub(super) fn knowledge_cost(&self, rules: &Rules, pick: &KnowledgePick) -> CostFactors {
        self.cost(rules, |set, _| covers_knowledge(set, pick))
    }

    /// Whether knowledge skills that need reading have a price of their own.
    pub(crate) fn reading_costs(&self, rules: &Rules) -> bool {
        let mut costs = false;
        self.each_effect(rules, |effect, _| {
            costs |= matches!(
                effect,
                Effect::Cost {
                    skills: SkillSet::Reading,
                    ..
                }
            );
        });
        costs
    }

    /// What the ranks of all knowledge skills and languages cost at creation, each its `price`.
    /// Half prices go by the sum of a kind (ruling, user 2026-12-31; RF p.145-150, SL-DE p.123-128).
    pub(super) fn knowledge_ranks(
        &self,
        rules: &Rules,
        price: impl Fn(&KnowledgePick, CostFactors) -> u32,
    ) -> u32 {
        let mut half = Vec::new();
        self.each_effect(rules, |effect, _| {
            if let Effect::HalfPrice(kind) = effect {
                half.push(*kind);
            }
        });
        let sums = KnowledgeKind::ALL.into_iter().map(|kind| {
            let picks = self.knowledge.iter().filter(|k| k.kind == kind);
            let sum: u32 = picks.map(|k| price(k, self.knowledge_cost(rules, k))).sum();
            match half.contains(&kind) {
                true => sum.div_ceil(2),
                false => sum,
            }
        });
        sums.sum()
    }

    pub(super) fn skill_cost(&self, rules: &Rules, id: &SkillId) -> CostFactors {
        rules.skills.by_id(id).map_or(CostFactors::ONE, |skill| {
            self.cost(rules, |set, pick| covers(set, pick, skill))
        })
    }

    /// What the step up to this rating costs in play, `rate` x rating less the discounts whose
    /// skill set `covers` is true for.
    pub(super) fn discounted_rank(
        &self,
        rules: &Rules,
        rate: u32,
        rating: u8,
        covers: impl Fn(&SkillSet, Source) -> bool,
    ) -> u32 {
        let mut discount = 0;
        self.each_effect(rules, |effect, pick| {
            if let Effect::RankDiscount {
                skills,
                from,
                to,
                karma,
            } = effect
                && (*from..=to.unwrap_or(u8::MAX)).contains(&rating)
                && covers(skills, pick)
            {
                discount += i32::from(*karma);
            }
        });
        (rate * u32::from(rating))
            .saturating_add_signed(-discount)
            .max(1)
    }
}

/// Karma spent per line; budgets and free pools are not applied.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct Karma {
    /// Point-buy only.
    pub metatype: u32,
    /// Point-buy only: the magic type's quality.
    pub magic_type: u32,
    pub attributes: u32,
    /// Spells, preparations, rituals and enchantments beyond the free ones.
    pub spells: u32,
    /// Complex forms beyond the free ones.
    pub complex_forms: u32,
    /// The tasks of registered sprites.
    pub sprites: u32,
    /// Power Points a mystic adept buys.
    pub power_points: u32,
    /// Every grade of initiation or submersion.
    pub initiation: u32,
    /// The bonds to them.
    pub magical_groups: u32,
    /// Those of adept powers.
    pub enhancements: u32,
    pub active_skills: u32,
    pub specializations: u32,
    /// Ranks above the pick's `points`.
    pub knowledge: u32,
    /// Connection + Loyalty of every contact, before the free CHA x 3.
    pub contacts: u32,
    pub positive_qualities: u32,
    /// For bonding them.
    pub foci: u32,
    /// Turned into nuyen.
    pub gear: u32,
    /// The Drake quality's part of `positive_qualities`, exempt from their cap.
    pub drake: u32,
    /// Karma gained.
    pub negative_qualities: u32,
    /// Karma from swapped spells the mastery qualities use up.
    pub swapped_spells: u32,
}

/// What `cost` effects multiply: Karma and points (skill, group or knowledge)
/// for ranks, Karma and skill points for specializations.
#[derive(Debug, Clone, Copy)]
pub(super) struct CostFactors {
    pub(super) karma: u32,
    pub(super) points: u32,
    specializations: u32,
    pub(super) specialization_points: u32,
}

impl CostFactors {
    const ONE: CostFactors = CostFactors {
        karma: 1,
        points: 1,
        specializations: 1,
        specialization_points: 1,
    };

    /// Karma for the `bought` specializations points don't pay for.
    pub(super) fn specializations_karma(self, rules: &Rules, bought: usize, points: u8) -> u32 {
        (bought as u32).saturating_sub(points.into())
            * u32::from(rules.point_buy.specialization)
            * self.specializations
    }
}

/// Where `Character::skill_plan` puts the points, and the Karma they cover.
#[derive(Debug, Default, PartialEq)]
pub(super) struct SkillPlan {
    pub(super) value: u32,
    /// Group id -> rating bought with group points.
    pub(super) groups: Vec<(String, u8)>,
    /// (points, specialization points) per entry of `Character::skills`.
    pub(super) points: Vec<(u8, u8)>,
}

/// Multiple-choice knapsack: one (cost, value) option per item, total cost at
/// most `budget`. Each item's first option must cost nothing. Returns the best
/// value and the chosen option index per item.
pub(super) fn knapsack(items: &[Vec<(usize, u32)>], budget: usize) -> (u32, Vec<usize>) {
    let mut best = vec![vec![0; budget + 1]];
    for options in items {
        let prev = best.last().expect("starts non-empty");
        let row = with_item(prev, options, |value, more| value + more);
        best.push(row);
    }
    let mut b = budget;
    let mut picks = vec![0; items.len()];
    for (i, options) in items.iter().enumerate().rev() {
        let o = options
            .iter()
            .position(|&(cost, value)| cost <= b && best[i][b - cost] + value == best[i + 1][b])
            .expect("the first option always fits");
        picks[i] = o;
        b -= options[o].0;
    }
    (best[items.len()][budget], picks)
}

/// The best for each budget with one more item, from the best without it.
fn with_item<T: Copy + Ord>(
    before: &[T],
    options: &[(usize, u32)],
    plus: impl Fn(T, u32) -> T,
) -> Vec<T> {
    (0..before.len())
        .map(|budget| {
            let fitting = options.iter().filter(|(cost, _)| *cost <= budget);
            fitting
                .map(|&(cost, value)| plus(before[budget - cost], value))
                .max()
                .expect("the first option costs nothing")
        })
        .collect()
}

/// Raising `from` to `to` at new rating x `rate` per step.
pub(super) fn steps(from: u8, to: u8, rate: u16) -> u32 {
    (u32::from(from) + 1..=u32::from(to)).sum::<u32>() * u32::from(rate)
}

#[cfg(test)]
mod tests;
