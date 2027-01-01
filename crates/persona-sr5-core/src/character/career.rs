//! What became of a character since creation: a log of what was earned and what it bought.

use serde::Deserializer;
use serde::de::Error as _;

use super::gear::total;
use super::*;
use crate::edit::attribute_start;
use crate::names::skill_label;
use crate::rules::StartingNuyen;

mod changes;
mod essence;
mod goods;
mod initiation;
mod training;

pub use changes::InPlay;
pub use essence::Toll;
pub use goods::{Trade, changed_part};

/// The time in play. The document stays the character as they are now.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Career {
    /// The character as creation left them.
    pub created: Box<Character>,
    /// The sum of the dice for the nuyen the primary lifestyle starts with; 0 until rolled.
    #[serde(
        default,
        rename = "starting-roll",
        skip_serializing_if = "model::is_zero"
    )]
    pub starting_roll: u8,
    /// Nuyen owed to a creditor for the rent of homes since lost.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub debt: u32,
    /// Oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub log: Vec<Entry>,
}

/// One thing that was bought, or without `advance` what came in or was lost.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// Below zero when paid. Kept as it was then: a price can hang on a quality that is gone.
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub karma: i32,
    /// Below zero when paid.
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub nuyen: i32,
    /// In another currency than nuyen, beside them or, for a price, in their place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub money: Option<Money>,
    /// Awarded, or below zero, given up.
    #[serde(default, rename = "street-cred", skip_serializing_if = "is_zero_i32")]
    pub street_cred: i32,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub notoriety: i32,
    #[serde(
        default,
        rename = "public-awareness",
        skip_serializing_if = "is_zero_i32"
    )]
    pub public_awareness: i32,
    /// Of the contact it is about: earned, or below zero, spent or owed.
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub chips: i32,
    /// How much more Essence the implants need since, below zero for less. It is only lost
    /// where they need more than ever before.
    #[serde(default, skip_serializing_if = "is_zero_essence")]
    pub essence: Essence,
    /// Essence lost by other means than implants, such as Essence Drain: no new implant can use
    /// it up.
    #[serde(
        default,
        rename = "essence-drained",
        deserialize_with = "drained",
        skip_serializing_if = "is_zero_essence"
    )]
    pub drained: Essence,
    /// Days it took to learn, as it was then; for spells and complex forms still to be divided
    /// by the hits of the test.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub training: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advance: Option<Advance>,
}

pub(super) fn is_zero_i32(n: &i32) -> bool {
    *n == 0
}

pub(super) fn is_zero_u32(n: &u32) -> bool {
    *n == 0
}

/// No file can give Essence back, or take more than there is.
fn drained<'de, D: Deserializer<'de>>(from: D) -> Result<Essence, D::Error> {
    let essence = Essence::deserialize(from)?;
    if (Essence::default()..=ESSENCE_MAX).contains(&essence) {
        return Ok(essence);
    }
    Err(D::Error::custom(tr!(
        "Essence lost: from 0 to {max}",
        max = ESSENCE_MAX
    )))
}

fn is_zero_essence(essence: &Essence) -> bool {
    *essence == Essence::default()
}

/// What changed in play; a rating is one step, up to it.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Advance {
    Attribute {
        attribute: Attribute,
        /// Less what Essence loss and broken strictures took.
        rating: u8,
    },
    Skill {
        id: SkillId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        detail: Option<Picked>,
        rating: u8,
    },
    SkillGroup {
        id: String,
        rating: u8,
    },
    Knowledge {
        name: Picked,
        rating: u8,
    },
    Specialization {
        skill: SkillId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        detail: Option<Picked>,
        name: Picked,
    },
    KnowledgeSpecialization {
        knowledge: Picked,
        name: Picked,
    },
    Spell {
        pick: Formula,
    },
    Preparation {
        pick: Formula,
    },
    Ritual {
        pick: RitualPick,
    },
    Enchantment {
        id: String,
    },
    Enhancement {
        id: String,
    },
    ComplexForm {
        pick: ComplexFormPick,
    },
    /// One a mystic adept bought.
    PowerPoint {
        points: u8,
    },
    /// Up to this grade.
    Initiation {
        grade: u8,
        initiation: Initiation,
    },
    /// The bond to a magical group, by name. Joined without `before`, left without `after`.
    Group {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        before: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<String>,
        /// What broken strictures had taken when it was left: gone for good, but Karma raises it
        /// again.
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        lost: BTreeMap<Attribute, u8>,
    },
    /// Gained without `before`, gone without `after`.
    Quality {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        before: Option<Box<QualityPick>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<Box<QualityPick>>,
    },
    /// Met without `before`, lost without `after`.
    Contact {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        before: Option<Contact>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<Contact>,
    },
    /// Chips that came and went with a contact, until something else happened.
    Chips {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        role: Option<Picked>,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        name: String,
    },
    /// An item with all its parts, without what costs nothing, such as whether it is worn.
    /// Bought without `before`, gone without `after`.
    Gear {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        before: Option<Box<GearPick>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<Box<GearPick>>,
    },
    Lifestyle {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        before: Option<Box<LifestylePick>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<Box<LifestylePick>>,
    },
    /// A focus, bonded or not any more.
    Focus {
        id: String,
        force: u8,
        /// Of a qi focus.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        power: Option<Box<PowerPick>>,
        bonded: bool,
    },
    /// What a month brought.
    Income {
        from: Income,
    },
    /// What a month cost, or a debt.
    Bill {
        bill: Bill,
        paid: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(tag = "for", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Bill {
    Rent {
        /// The lifestyle.
        id: String,
        /// What the player calls the home.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        name: String,
    },
    /// What symbiotes need.
    Food,
    Dues {
        group: String,
    },
    /// Rent of earlier months.
    Debt,
}

/// What a quality pays every month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Income {
    /// Of the day job.
    Salary,
    /// What the trust fund leaves after the lifestyle it pays.
    TrustFund,
}

impl Career {
    pub fn new(created: Character) -> Self {
        Career {
            created: Box::new(created),
            starting_roll: 0,
            debt: 0,
            log: Vec::new(),
        }
    }

    /// Logs a bill, `paid` with this many nuyen or not at all.
    pub(crate) fn log_bill(&mut self, bill: Bill, paid: Option<u32>) {
        self.log.push(Entry {
            nuyen: signed(paid.unwrap_or(0), true),
            advance: Some(Advance::Bill {
                bill,
                paid: paid.is_some(),
            }),
            ..Entry::default()
        });
    }

    pub(crate) fn log_income(&mut self, from: Income, nuyen: u32) {
        self.log.push(Entry {
            nuyen: signed(nuyen, false),
            advance: Some(Advance::Income { from }),
            ..Entry::default()
        });
    }

    /// The Karma left from creation, up to what carries over.
    pub fn karma_carried(&self, rules: &Rules) -> i64 {
        let created = &self.created;
        let (spent, budget) = created.karma_budget(rules);
        // RF p.65 / SL-DE p.149: none carries over from point-buy.
        let carry = created
            .level_rules(rules)
            .map_or(0, |_| rules.creation.karma_carry_over_max);
        (budget - spent).min(carry.into())
    }

    /// The nuyen left from creation, up to what carries over.
    pub fn nuyen_carried(&self, rules: &Rules) -> i64 {
        let spent = i64::from(self.created.nuyen_spent(rules));
        let left = i64::from(self.created.nuyen(rules)) - spent;
        left.min(rules.creation.nuyen_carry_over_max.into())
    }

    /// What the primary lifestyle of creation rolls for nuyen to start with.
    pub fn starting_dice<'a>(&self, rules: &'a Rules) -> Option<&'a StartingNuyen> {
        let primary = self.created.lifestyles.first()?;
        Some(&primary.lifestyle(rules)?.starting_nuyen)
    }

    /// The nuyen rolled, on top of what carries over (Core p.95, GRW p.79).
    pub fn starting_nuyen(&self, rules: &Rules) -> u32 {
        let dice = self.starting_dice(rules);
        dice.map_or(0, |d| u32::from(self.starting_roll) * d.times)
    }

    /// All Karma ever earned, which spending and losses take nothing from (Core p.368,
    /// GRW p.371).
    pub fn karma_earned(&self) -> i64 {
        let rewards = self.log.iter().filter(|e| e.advance.is_none());
        rewards.map(|e| i64::from(e.karma.max(0))).sum()
    }

    /// Karma paid, and what there was to pay with: what carried over and what came in.
    pub(super) fn karma_budget(&self, rules: &Rules) -> (i64, i64) {
        let sum = |bought: bool| -> i64 {
            let entries = self.log.iter();
            let entries = entries.filter(|e| e.advance.is_some() == bought);
            entries.map(|e| i64::from(e.karma)).sum()
        };
        (-sum(true), self.karma_carried(rules) + sum(false))
    }

    /// What carried over, the starting nuyen and what came in, by rewards and sales.
    pub(super) fn nuyen(&self, rules: &Rules) -> u32 {
        let carried = u32::try_from(self.nuyen_carried(rules)).unwrap_or(0);
        let came_in = self.log.iter().filter(|e| e.nuyen > 0);
        total(came_in.map(|e| e.nuyen.unsigned_abs()))
            .saturating_add(carried)
            .saturating_add(self.starting_nuyen(rules))
    }

    /// What was paid or lost, and what creation spent too much by rules changed since.
    pub(super) fn nuyen_spent(&self, rules: &Rules) -> u32 {
        let owed = u32::try_from(-self.nuyen_carried(rules)).unwrap_or(0);
        let went = self.log.iter().filter(|e| e.nuyen < 0);
        total(went.map(|e| e.nuyen.unsigned_abs())).saturating_add(owed)
    }

    /// The rating left when the steps up to `rating` that `bought` stands for are given back.
    pub(crate) fn least(&self, mut rating: u8, bought: impl Fn(u8) -> Advance) -> u8 {
        while rating > 0 && self.has(&bought(rating)) {
            rating -= 1;
        }
        rating
    }

    fn has(&self, advance: &Advance) -> bool {
        self.log.iter().any(|e| e.advance.as_ref() == Some(advance))
    }

    /// The highest rating up to `most` the group was bought at as a group.
    pub(crate) fn group_bought(&self, rules: &Rules, group: &str, most: u8) -> u8 {
        let ratings = self.log.iter().filter_map(|e| match &e.advance {
            Some(Advance::SkillGroup { id, rating }) if id == group => Some(*rating),
            _ => None,
        });
        let ratings = ratings.chain([self.created.group_rating(rules, group)]);
        ratings.filter(|r| *r <= most).max().unwrap_or(0)
    }

    fn pay(&mut self, karma: u32, advance: Advance) {
        self.log.push(Entry {
            karma: signed(karma, true),
            advance: Some(advance),
            ..Entry::default()
        });
    }

    /// Drops the newest entry for it, and with it what was paid; whether there was one.
    fn take_back(&mut self, advance: &Advance) -> bool {
        let mut entries = self.log.iter();
        let newest = entries.rposition(|e| e.advance.as_ref() == Some(advance));
        newest.map(|i| self.log.remove(i)).is_some()
    }

    /// Pays for every step up beyond the ratings that are `free` at new rating x `rate`, or
    /// takes steps down back.
    fn rate(&mut self, free: u8, from: u8, to: u8, rate: u32, step: impl Fn(u8) -> Advance) {
        self.steps(free, from, to, |rating| u32::from(rating) * rate, step);
    }

    /// The same for steps with a `price` of their own.
    fn steps(
        &mut self,
        free: u8,
        from: u8,
        to: u8,
        price: impl Fn(u8) -> u32,
        step: impl Fn(u8) -> Advance,
    ) {
        for rating in from.max(free).saturating_add(1)..=to {
            self.pay(price(rating), step(rating));
        }
        for rating in (to.saturating_add(1)..=from).rev() {
            self.take_back(&step(rating));
        }
    }

    /// Pays `price` for everything new in a list that creation didn't give, and takes back
    /// what is gone from it.
    fn list<T: PartialEq>(
        &mut self,
        created: &[T],
        before: &[T],
        after: &[T],
        price: u32,
        advance: impl Fn(&T) -> Advance,
    ) {
        for gone in before.iter().filter(|b| !after.contains(b)) {
            self.take_back(&advance(gone));
        }
        let new = |a: &&T| !before.contains(a) && !created.contains(a);
        for new in after.iter().filter(new) {
            self.pay(price, advance(new));
        }
    }

    fn rename_knowledge(&mut self, old: &Picked, new: &Picked) {
        for entry in &mut self.log {
            if let Some(
                Advance::Knowledge { name, .. }
                | Advance::KnowledgeSpecialization {
                    knowledge: name, ..
                },
            ) = &mut entry.advance
                && name == old
            {
                name.clone_from(new);
            }
        }
    }
}

impl Character {
    /// What the step up to this rating of the skill costs in play.
    pub fn rank_price(&self, rules: &Rules, id: &SkillId, rating: u8) -> u32 {
        let rate = self.skill_cost(rules, id).karma * u32::from(rules.point_buy.active_skill);
        let skill = rules.skills.iter().find(|s| s.id == *id);
        self.discounted_rank(rules, rate, rating, |set, pick| {
            skill.is_some_and(|skill| covers(set, pick, skill))
        })
    }

    /// What a rank of the skill group costs in play: this times the new rating.
    pub fn group_rate(&self, rules: &Rules, id: &str) -> u32 {
        self.group_cost(rules, id).karma * u32::from(rules.point_buy.skill_group)
    }

    /// What the step up to this rating of the knowledge skill or language costs in play.
    pub fn knowledge_rank_price(&self, rules: &Rules, pick: &KnowledgePick, rating: u8) -> u32 {
        let rate = self.knowledge_cost(rules, pick).karma;
        let rate = rate * u32::from(rules.point_buy.knowledge_skill);
        self.discounted_rank(rules, rate, rating, |set, _| covers_knowledge(set, pick))
    }

    /// What another specialization of the skill costs in play.
    pub fn specialization_price(&self, rules: &Rules, id: &SkillId) -> u32 {
        self.skill_cost(rules, id)
            .specializations_karma(rules, 1, 0)
    }

    /// The same for a knowledge skill or language.
    pub fn knowledge_specialization_price(&self, rules: &Rules, pick: &KnowledgePick) -> u32 {
        self.knowledge_cost(rules, pick)
            .specializations_karma(rules, 1, 0)
    }

    /// What every edit ends with, `before` being the character it was made on: during
    /// creation [`settle_groups`](Self::settle_groups), in play an entry in the log for all
    /// that was bought. An edit of the log itself says all there is to it.
    pub fn settle(&mut self, before: &Character, rules: &Rules) {
        self.settle_as(before, rules, InPlay::Edited);
    }

    /// Makes a change and settles it as what it was in play; nothing is left to settle then.
    pub fn change_in_play(
        &mut self,
        rules: &Rules,
        how: InPlay,
        change: impl FnOnce(&mut Character),
    ) {
        let before = self.clone();
        change(self);
        self.settle_as(&before, rules, how);
    }

    /// [`settle`](Self::settle) for a change that came about like this in play.
    pub fn settle_as(&mut self, before: &Character, rules: &Rules, how: InPlay) {
        self.settle_groups(rules);
        if before.career != self.career {
            return;
        }
        let Some(mut career) = self.career.take() else {
            return;
        };
        self.log_attributes(before, rules, &mut career);
        self.log_skills(before, rules, &mut career);
        self.log_knowledge(before, rules, &mut career);
        self.log_magic(before, rules, &mut career);
        self.log_qualities(before, rules, &mut career, how);
        self.log_contacts(before, rules, &mut career, how);
        self.log_groups(before, rules, &mut career, how);
        self.log_foci(before, rules, &mut career, how);
        self.log_goods(before, rules, &mut career, how);
        self.career = Some(career);
        self.mark_burnout_implants(before, rules);
        let need = self.implants_essence(rules);
        if let Some(career) = &mut self.career {
            career.log_essence(need, rules);
        }
        self.relive(rules);
    }

    /// Works out anew what hangs on the order of the log's entries.
    pub(crate) fn relive(&mut self, rules: &Rules) {
        self.relive_magic(rules);
        self.relive_physical(rules);
        self.log_training(rules);
    }

    /// The rating stored for the attribute, before [`rating_loss`](Self::rating_loss).
    fn stored(&self, rules: &Rules, attribute: Attribute) -> u8 {
        let stored = self.attributes.get(&attribute).copied();
        let stored = stored.or_else(|| attribute_start(rules, self, attribute));
        stored.unwrap_or(0)
    }

    fn log_attributes(&self, before: &Character, rules: &Rules, career: &mut Career) {
        for &attribute in self.attributes.keys() {
            // What the edit itself loses is no step down.
            let loss = before.rating_loss(rules, attribute);
            let [free, from, to] = [&*career.created, before, self]
                .map(|c| c.stored(rules, attribute).saturating_sub(loss));
            let rate = rules.point_buy.attribute.into();
            career.rate(free, from, to, rate, |rating| Advance::Attribute {
                attribute,
                rating,
            });
        }
    }

    fn log_skills(&self, before: &Character, rules: &Rules, career: &mut Career) {
        for group in &rules.skill_groups {
            let id = &group.id;
            let to = self.group_rating(rules, id);
            let mut from = before.group_rating(rules, id);
            if to == from {
                continue;
            }
            if to > from {
                // Members raised one by one to the same rating are a group again.
                from = before.even_group(rules, id).unwrap_or(from).max(from);
            }
            let rate = self.group_rate(rules, id);
            let free = career.created.group_rating(rules, id);
            career.rate(free, from, to, rate, |rating| Advance::SkillGroup {
                id: id.clone(),
                rating,
            });
        }
        for skill in &rules.skills {
            let picks = before.skills.iter().chain(&self.skills);
            let picks = picks.filter(|p| p.id == skill.id && p.detail.is_some());
            let details: BTreeSet<_> = picks.map(|p| p.detail.as_ref()).collect();
            for detail in details.into_iter().chain([None]) {
                let rating = |c: &Character| c.skill_rating(rules, &skill.id, detail);
                let [created, from, to] = [&*career.created, before, self].map(rating);
                let special = |c: &Character| -> Vec<Picked> {
                    let mut picks = c.skills.iter();
                    let pick = picks.find(|p| p.id == skill.id && p.detail.as_ref() == detail);
                    pick.map_or(Vec::new(), SkillPick::specialties)
                };
                let [given, had, has] = [&*career.created, before, self].map(special);
                if from == to && had == has {
                    continue;
                }
                // That far the group has paid.
                let group = skill.group.as_ref().filter(|_| detail.is_none());
                let group = group.map_or(0, |g| self.group_rating(rules, g));
                career.steps(
                    created.max(group),
                    from,
                    to,
                    |rating| self.rank_price(rules, &skill.id, rating),
                    |rating| Advance::Skill {
                        id: skill.id.clone(),
                        detail: detail.cloned(),
                        rating,
                    },
                );
                let price = self.specialization_price(rules, &skill.id);
                career.list(&given, &had, &has, price, |name| Advance::Specialization {
                    skill: skill.id.clone(),
                    detail: detail.cloned(),
                    name: name.clone(),
                });
            }
        }
    }

    fn log_knowledge(&self, before: &Character, rules: &Rules, career: &mut Career) {
        let named = |c: &Character, name: &Picked| c.knowledge.iter().any(|k| k.name == *name);
        let mut known = before.knowledge.clone();
        for (old, new) in known.iter_mut().zip(&self.knowledge) {
            // In the same place, and each name only on one side: it was renamed.
            if !named(self, &old.name) && !named(before, &new.name) {
                career.rename_knowledge(&old.name, &new.name);
                old.name.clone_from(&new.name);
            }
        }
        let unrated = KnowledgePick::default();
        let gone = known.iter().filter(|k| !named(self, &k.name));
        let pairs = self.knowledge.iter().map(|k| {
            let old = known.iter().find(|b| b.name == k.name);
            (k, old.unwrap_or(&unrated), k)
        });
        let pairs = gone.map(|k| (k, k, &unrated)).chain(pairs);
        for (k, old, new) in pairs {
            if old == new {
                continue;
            }
            let [from, to] = [old, new].map(|k| k.rating.unwrap_or(0));
            let mut created = career.created.knowledge.iter();
            let created = created.find(|c| c.name == k.name).cloned();
            let created = created.unwrap_or_default();
            let free = created.rating.unwrap_or(0);
            let price = |rating| self.knowledge_rank_price(rules, k, rating);
            let step = |rating| Advance::Knowledge {
                name: k.name.clone(),
                rating,
            };
            let mut paid = from;
            if old.needs_reading != new.needs_reading {
                // The ranks bought so far were at the wrong price.
                paid = career.least(from, step);
                career.steps(free, from, paid, price, step);
            }
            career.steps(free, paid, to, price, step);
            let price = self.knowledge_specialization_price(rules, k);
            career.list(
                &created.specialties(),
                &old.specialties(),
                &new.specialties(),
                price,
                |name| Advance::KnowledgeSpecialization {
                    knowledge: k.name.clone(),
                    name: name.clone(),
                },
            );
        }
    }

    fn log_magic(&self, before: &Character, rules: &Rules, career: &mut Career) {
        let none = Magic::default();
        let given = career.created.magic.clone().unwrap_or_default();
        let [old, new] = [before, self].map(|c| c.magic.as_ref().unwrap_or(&none));
        let rates = &rules.point_buy;
        let full = u32::from(rates.spell);
        let spell = self.spell_price(rules).into();
        career.list(&given.spells, &old.spells, &new.spells, spell, |pick| {
            Advance::Spell { pick: pick.clone() }
        });
        career.list(
            &given.preparations,
            &old.preparations,
            &new.preparations,
            full,
            |pick| Advance::Preparation { pick: pick.clone() },
        );
        career.list(&given.rituals, &old.rituals, &new.rituals, full, |pick| {
            Advance::Ritual { pick: pick.clone() }
        });
        career.list(
            &given.enchantments,
            &old.enchantments,
            &new.enchantments,
            full,
            |id| Advance::Enchantment { id: id.clone() },
        );
        career.list(
            &given.enhancements,
            &old.enhancements,
            &new.enhancements,
            Self::enhancement_price(rules).into(),
            |id| Advance::Enhancement { id: id.clone() },
        );
        let form = rates.complex_form.into();
        career.list(
            &given.complex_forms,
            &old.complex_forms,
            &new.complex_forms,
            form,
            |pick| Advance::ComplexForm { pick: pick.clone() },
        );
        let [free, from, to] = [&given, old, new].map(|m| m.power_points.unwrap_or(0));
        let price = u32::from(rules.creation.power_point_in_play);
        career.steps(
            free,
            from,
            to,
            |_| price,
            |points| Advance::PowerPoint { points },
        );
        career.log_initiations(before.initiations(), self.initiations(), rules);
    }

    /// The rating all members of the group are at, when it can be raised as a group: they
    /// have the same one and no specialization (Core p.89, p.129 / GRW p.73, p.129).
    pub(crate) fn even_group(&self, rules: &Rules, group: &str) -> Option<u8> {
        let mut members = rules.members(group);
        let rating = self.skill_rating(rules, &members.next()?.id, None);
        let even = members.all(|s| self.skill_rating(rules, &s.id, None) == rating);
        let special = self
            .skills
            .iter()
            .any(|p| p.specialization_count() > 0 && rules.members(group).any(|s| s.id == p.id));
        (even && !special).then_some(rating)
    }

    /// What was paid beyond what there is, and ratings below those creation gave.
    pub(super) fn career_report(&self, rules: &Rules, report: &mut CreationReport) {
        let Some(career) = &self.career else {
            return;
        };
        let errors = &mut report.errors;
        let created = &career.created;
        let below =
            |what: String, created: u8| tr!("{what}: below {created} from creation", what, created);
        for &attribute in created.attributes.keys() {
            let rating = created.stored(rules, attribute);
            if self.stored(rules, attribute) < rating {
                let what = attribute_name(attribute).to_owned();
                errors.add(Area::Attributes, below(what, rating));
            }
        }
        let plain = rules.skills.iter().map(|s| (&s.id, None));
        let detailed = created.skills.iter().filter(|p| p.detail.is_some());
        for (id, detail) in plain.chain(detailed.map(|p| (&p.id, p.detail.as_ref()))) {
            let [was, now] = [&**created, self].map(|c| c.skill_rating(rules, id, detail));
            if now < was {
                let what = skill_label(rules, id, detail);
                errors.add(Area::Skills, below(what, was));
            }
        }
        let points = |c: &Character| c.magic.as_ref().and_then(|m| m.power_points);
        let [was, now] = [&**created, self].map(|c| points(c).unwrap_or(0));
        if now < was {
            errors.add(Area::Powers, below(tr!("Power Points").to_owned(), was));
        } else if now > was && rules.creation.power_point_in_play == 0 {
            let problem = tr!(
                "power points: {points}, none for Karma beyond the {created} from creation",
                points = now,
                created = was
            );
            errors.add(Area::Powers, problem);
        }
        self.report_things(rules, created, errors);
        let roll = career.starting_roll;
        let dice = career.starting_dice(rules);
        if roll > 0 && !dice.is_some_and(|d| d.rolls().contains(&roll)) {
            let problem = tr!("starting nuyen: the dice can't roll {roll}", roll);
            errors.add(Area::Lifestyle, problem);
        }
        let (spent, budget) = self.karma_budget(rules);
        if spent > budget {
            errors.add(
                Area::Creation,
                tr!("Karma: {spent} spent, {budget} available", spent, budget),
            );
        }
    }
}
