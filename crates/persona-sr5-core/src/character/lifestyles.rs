use super::gear::total;
use super::*;
use crate::names::choice_name;
use crate::rules::{
    Entertainment, EntertainmentKind, LevelRange, Lifestyle, LifestyleCategory, LifestyleOption,
    OptionOn,
};

/// Paying for this many months at once buys a lifestyle for good (Core p.370, GRW p.375).
pub const PERMANENT_MONTHS: u8 = 100;

/// More of the cost for each person besides the first, in percent (Core p.371, GRW p.375).
const PERCENT_PER_PERSON: i64 = 10;

/// More of the cost for each raised level, in percent (Run Faster p.216, SL p.220).
const PERCENT_PER_LEVEL: i64 = 10;

/// Fatigue damage at the start of a session, and what each level of comforts takes off it (Run
/// Faster p.218, SL p.223).
const FATIGUE: i16 = 6;
const FATIGUE_PER_LEVEL: i16 = 2;

/// Up to this level of comforts, allergies make it worse (Run Faster p.218-219, SL p.223).
const ALLERGIES_UP_TO: i16 = 3;

/// The highest lifestyle that someone erased can keep for longer than a month (RF p.146, SL-DE
/// p.125).
const ERASED_LIFESTYLE_MAX: &str = "lifestyle/middle";

/// The zone and what help takes to arrive, by the level of the neighborhood (Run Faster p.220,
/// SL p.224).
fn zone(level: i16) -> (&'static str, &'static str) {
    match level {
        ..=0 => ("Z", tr!("2D6 hours")),
        1 => ("E", tr!("1D6 hours")),
        2 => ("D", tr!("1D6 × 12 minutes")),
        3 => ("C", tr!("1D6 × 10 minutes")),
        4 => ("B", tr!("1D6 × 5 minutes")),
        5 => ("A", tr!("2D6 + 3 minutes")),
        6 => ("AA", tr!("1D6 + 4 minutes")),
        7.. => ("AAA", tr!("1D6 minutes")),
    }
}

/// What a month's cost is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CostPart<'a> {
    /// The lifestyle by itself; the character may have to pay for a higher one.
    Lifestyle(&'a str),
    /// Levels raised with lifestyle points.
    Level(LifestyleCategory),
    Option(&'a str),
    Entertainment(&'a EntertainmentPick),
    /// For everyone who lives there besides the first.
    People,
    /// What the others pay.
    Others,
    /// What the character pays more than others.
    Own(Source<'a>),
    /// What the trust fund pays.
    TrustFund(Source<'a>),
}

/// What a lifestyle costs the character.
#[derive(Debug, PartialEq)]
pub struct LifestyleCost<'a> {
    /// Nuyen a month; together they are `month`.
    pub parts: Vec<(CostPart<'a>, i64)>,
    pub month: u32,
    /// For all months paid.
    pub total: u32,
}

/// A category of a home. Both can be off the scale with options that don't fit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CategoryLevel {
    pub level: i16,
    pub max: i16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LifestylePoints {
    pub spent: u32,
    pub available: u32,
}

/// How long security, fire and medical services take to come.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResponseTime {
    /// Of the neighborhood itself, "AA".
    pub zone: &'static str,
    /// "1D6 + 4 minutes".
    pub time: &'static str,
    /// 1D6 hours later than that.
    pub remote: bool,
}

/// The Stun damage to resist at the start of a session.
#[derive(Debug, PartialEq)]
pub struct Fatigue<'a> {
    pub damage: u8,
    /// What allergies add if the allergen is in the food or the surroundings.
    pub allergies: Vec<(Source<'a>, u8)>,
}

impl ResponseTime {
    /// "1D6 × 5 minutes + 1D6 hours".
    pub fn in_words(&self) -> String {
        let later = if self.remote { tr!(" + 1D6 hours") } else { "" };
        format!("{}{later}", self.time)
    }
}

impl Fatigue<'_> {
    /// What all allergies add together.
    pub fn from_allergies(&self) -> u8 {
        self.allergies.iter().map(|(_, more)| more).sum()
    }
}

impl EntertainmentPick {
    pub fn entertainment<'a>(&self, rules: &'a Rules) -> Option<&'a Entertainment> {
        rules.entertainments.iter().find(|e| e.id == self.id)
    }

    fn known_options<'a>(&self, rules: &'a Rules) -> impl Iterator<Item = &'a LifestyleOption> {
        self.options
            .iter()
            .filter_map(|id| lifestyle_option(rules, id))
    }
}

impl LifestylePick {
    /// The options of the home and of its assets.
    pub(crate) fn all_options(&self) -> impl Iterator<Item = &String> {
        let assets = self.entertainments.iter().flat_map(|e| &e.options);
        self.options.iter().chain(assets)
    }

    fn known_options<'a>(&self, rules: &'a Rules) -> impl Iterator<Item = &'a LifestyleOption> {
        self.options
            .iter()
            .filter_map(|id| lifestyle_option(rules, id))
    }

    /// Whether it comes with the home, for neither nuyen nor points.
    pub fn provides(&self, rules: &Rules, e: &Entertainment) -> bool {
        let lifestyle = self.lifestyle(rules);
        lifestyle.is_some_and(|l| l.provides.contains(&e.kind))
            || self
                .known_options(rules)
                .any(|o| o.provides.contains(&e.kind))
            || e.automatic && self.pays_for(rules, e)
    }

    /// Whether the lifestyle is high enough to pay for it (Hard Targets p.139).
    fn pays_for(&self, rules: &Rules, e: &Entertainment) -> bool {
        let from = e.free_from.as_ref();
        let from = from.and_then(|id| rules.lifestyles.iter().find(|l| l.id == *id));
        let lifestyles = from.zip(self.lifestyle(rules));
        lifestyles.is_some_and(|(from, lifestyle)| match from.special {
            true => from.id == lifestyle.id,
            false => lifestyle.tier >= from.tier,
        })
    }

    /// Whether nuyen alone can buy it: the lifestyle has to be as high as it asks for (Harte
    /// Ziele p.136; Hard Targets p.140 asks that of assets only).
    fn sells(&self, rules: &Rules, e: &Entertainment) -> bool {
        e.free_from.is_none() || self.pays_for(rules, e)
    }

    pub fn level(&self, rules: &Rules, category: LifestyleCategory) -> CategoryLevel {
        let range = self.lifestyle(rules).and_then(|l| l.levels.get(&category));
        let LevelRange(level, max) = range.copied().unwrap_or(LevelRange(0, 0));
        let change = |of: fn(&LifestyleOption) -> &BTreeMap<LifestyleCategory, i8>| {
            let changes = self
                .known_options(rules)
                .filter_map(|o| of(o).get(&category));
            changes.map(|n| i16::from(*n)).sum::<i16>()
        };
        let raised = self.raised.get(&category).copied().unwrap_or(0);
        CategoryLevel {
            level: i16::from(level) + change(|o| &o.levels) + i16::from(raised),
            max: i16::from(max) + change(|o| &o.maximums),
        }
    }

    /// The level with what this month changes.
    pub fn level_now(&self, rules: &Rules, category: LifestyleCategory) -> i16 {
        let change = match category {
            LifestyleCategory::Comforts => self.comforts_change,
            _ => 0,
        };
        (self.level(rules, category).level + i16::from(change)).max(0)
    }

    /// The points before options.
    fn starting_points(&self, rules: &Rules) -> i32 {
        self.lifestyle(rules).map_or(0, |l| {
            let rolled = if l.rolls_points { self.rolled } else { 0 };
            i32::from(l.points) + i32::from(rolled)
        })
    }

    /// The lifestyle points an entertainment takes.
    pub fn points_for(&self, rules: &Rules, pick: &EntertainmentPick) -> u8 {
        let entertainment = pick.entertainment(rules);
        let entertainment =
            entertainment.filter(|e| !pick.without_points && !self.provides(rules, e));
        entertainment.map_or(0, |e| pick.points.unwrap_or(e.points))
    }

    /// Nuyen a month; nothing for what the lifestyle pays for itself.
    pub fn entertainment_cost(&self, rules: &Rules, pick: &EntertainmentPick) -> u32 {
        let Some(e) = pick.entertainment(rules) else {
            return 0;
        };
        if self.provides(rules, e) {
            0
        } else if pick.without_points {
            let further = pick.points.unwrap_or(e.points).saturating_sub(e.points);
            e.cost + e.further_cost * u32::from(further)
        } else if self.pays_for(rules, e) {
            0
        } else {
            e.cost
        }
    }

    pub fn response_time(&self, rules: &Rules) -> ResponseTime {
        let level = self.level(rules, LifestyleCategory::Neighborhood).level;
        let shift = self.known_options(rules).map(|o| i16::from(o.response));
        ResponseTime {
            zone: zone(level).0,
            time: zone(level + shift.sum::<i16>()).1,
            remote: self.known_options(rules).any(|o| o.remote),
        }
    }

    pub fn lifestyle<'a>(&self, rules: &'a Rules) -> Option<&'a Lifestyle> {
        rules.lifestyles.iter().find(|l| l.id == self.id)
    }

    /// The months paid for.
    pub(crate) fn months_paid(&self) -> u8 {
        if self.permanent {
            PERMANENT_MONTHS
        } else {
            self.months
        }
    }
}

pub fn lifestyle_option<'a>(rules: &'a Rules, id: &str) -> Option<&'a LifestyleOption> {
    rules.lifestyle_options.iter().find(|o| o.id == *id)
}

/// Rounded up.
fn share(amount: i64, of: i64) -> i64 {
    (amount + of - 1).div_euclid(of)
}

impl Character {
    /// Whether the character's books have the option or entertainment. What isn't from Core
    /// builds on Run Faster.
    pub fn has_home_entry(&self, rules: &Rules, category: Category, id: &str) -> bool {
        let advanced = self.rules.allows(RUN_FASTER);
        rules.entry_allowed(category, id, |book| advanced && self.rules.allows(book))
    }

    /// Options at most double the starting points (Run Faster p.216, SL p.220). With Hard
    /// Targets everyone who shares the home adds one, and both together at most triple them
    /// (p.140, HZ p.135). What takes points does so afterwards.
    pub fn lifestyle_points(&self, rules: &Rules, pick: &LifestylePick) -> LifestylePoints {
        let start = pick.starting_points(rules);
        let points = || {
            let options = pick
                .all_options()
                .filter_map(|id| lifestyle_option(rules, id));
            options.map(|o| i32::from(o.points))
        };
        let gained: i32 = points().filter(|n| *n > 0).sum();
        let lost: i32 = points().filter(|n| *n < 0).sum();
        let gained = if self.rules.allows(HARD_TARGETS) {
            (gained + i32::from(pick.people.max(1)) - 1).min(2 * start)
        } else {
            gained.min(start)
        };
        let entertainments = pick.entertainments.iter();
        let entertainments = entertainments.map(|e| u32::from(pick.points_for(rules, e)));
        let raised = pick.raised.values().map(|n| u32::from(*n));
        LifestylePoints {
            spent: entertainments.chain(raised).sum(),
            available: (start + gained + lost).max(0) as u32,
        }
    }

    /// Whether the character can buy it for the home without lifestyle points (Hard Targets
    /// p.140, HZ p.136).
    pub fn buys_without_points(
        &self,
        rules: &Rules,
        pick: &LifestylePick,
        e: &Entertainment,
    ) -> bool {
        self.rules.allows(HARD_TARGETS) && !pick.provides(rules, e) && pick.sells(rules, e)
    }

    /// What each lifestyle costs, in their order. All percentages are of the lifestyle's own
    /// cost and add up (ruling, user 2026-12-24). A team's surcharge is on the options too,
    /// then the cost is split; what the character pays more is on the own share only
    /// (Hard Targets p.139-140). Everyone has the assets, services and outings are the
    /// character's own.
    pub fn lifestyle_costs<'a>(&'a self, rules: &'a Rules) -> Vec<LifestyleCost<'a>> {
        let mut costs = self.costs_of_homes(rules, &self.lifestyles, 0);
        if let Some(place) = self.trust_home(rules)
            && let Some((_, source)) = self.trust_fund(rules)
        {
            // It pays each month as it comes, none in advance.
            let cost = &mut costs[place];
            let paid = (CostPart::TrustFund(source), -i64::from(cost.month));
            cost.parts.push(paid);
            cost.total -= cost.month.min(cost.total);
            cost.month = 0;
        }
        costs
    }

    /// What these lifestyles cost the character, with so many hits to lower the rent of one that
    /// has a test for it. That is taken off before the cost is split.
    pub(crate) fn costs_of_homes<'a>(
        &'a self,
        rules: &'a Rules,
        homes: &'a [LifestylePick],
        hits: u8,
    ) -> Vec<LifestyleCost<'a>> {
        let higher = self.stat_bonus(rules, Stat::LifestyleLevel);
        let surcharges = self.lifestyle_effects(rules, &Stat::LifestyleCost);
        let cost = |pick: &'a LifestylePick| {
            let Some(chosen) = pick.lifestyle(rules) else {
                return LifestyleCost {
                    parts: Vec::new(),
                    month: 0,
                    total: 0,
                };
            };
            let next = |l: &Lifestyle| {
                let next = l.next.as_ref()?;
                rules.lifestyles.iter().find(|l| l.id == *next)
            };
            // The highest one has none above it.
            let paid = (0..higher).fold(chosen, |l, _| next(l).unwrap_or(l));
            let base = i64::from(paid.cost);
            let options = pick
                .options
                .iter()
                .filter_map(|id| lifestyle_option(rules, id));
            let options = options.map(|o| {
                let adds = base * i64::from(o.percent) / 100 + i64::from(o.cost);
                (CostPart::Option(&o.id), adds)
            });
            let level_cost = chosen.level_cost.map(i64::from);
            let level_cost = level_cost.unwrap_or(base * PERCENT_PER_LEVEL / 100);
            let raised = pick.raised.iter();
            let raised = raised.map(|(c, n)| (CostPart::Level(*c), level_cost * i64::from(*n)));
            let of_kind = |shared: bool| {
                let picks = pick.entertainments.iter().filter(move |e| {
                    let kind = e.entertainment(rules).map(|e| e.kind);
                    (kind == Some(EntertainmentKind::Asset)) == shared
                });
                picks.flat_map(|e| {
                    let cost = i64::from(pick.entertainment_cost(rules, e));
                    let options = e.known_options(rules).map(move |o| {
                        let adds = cost * i64::from(o.percent) / 100 + i64::from(o.cost);
                        (CostPart::Option(&o.id), adds)
                    });
                    std::iter::once((CostPart::Entertainment(e), cost)).chain(options)
                })
            };
            let mut parts = vec![(CostPart::Lifestyle(&paid.id), base)];
            parts.extend(raised);
            parts.extend(of_kind(true));
            parts.extend(options);
            let people = i64::from(pick.people.max(1));
            let sum = |parts: &[(CostPart, i64)]| parts.iter().map(|(_, n)| n).sum::<i64>();
            let saved = i64::from(chosen.hit_saves) * i64::from(hits);
            parts[0].1 -= saved.min(sum(&parts).max(0));
            if people > 1 {
                let more = sum(&parts) * PERCENT_PER_PERSON * (people - 1);
                parts.push((CostPart::People, share(more, 100)));
                let all = sum(&parts);
                parts.push((CostPart::Others, share(all, people) - all));
            }
            let own = surcharges.iter();
            parts.extend(own.map(|(source, percent)| {
                let adds = share(base * i64::from(*percent), 100 * people);
                (CostPart::Own(*source), adds)
            }));
            parts.extend(of_kind(false));
            parts.retain(|(part, n)| *n != 0 || matches!(part, CostPart::Lifestyle(_)));
            let month = u32::try_from(sum(&parts).max(0)).unwrap_or(u32::MAX);
            LifestyleCost {
                parts,
                month,
                total: month.saturating_mul(pick.months_paid().into()),
            }
        };
        homes.iter().map(cost).collect()
    }

    /// The nuyen of all lifestyles, for all months paid.
    pub fn lifestyle_nuyen(&self, rules: &Rules) -> u32 {
        total(self.lifestyle_costs(rules).iter().map(|c| c.total))
    }

    /// What costs nuyen every month besides the lifestyles, such as the food of symbiotes. It
    /// belongs to no lifestyle, and any that is High or better covers it (Core p.460, GRW p.466;
    /// user 2026-12-24). A new character pays the first month.
    pub fn upkeep<'a>(&'a self, rules: &'a Rules) -> Vec<(Source<'a>, u32)> {
        let mut picks = self.lifestyles.iter().filter_map(|p| p.lifestyle(rules));
        if picks.any(|l| l.covers_upkeep) {
            return Vec::new();
        }
        let costs = self.lifestyle_effects(rules, &Stat::Upkeep).into_iter();
        costs.map(|(s, n)| (s, n.unsigned_abs())).collect()
    }

    /// What changes the stat, and by how much.
    fn lifestyle_effects<'a>(&'a self, rules: &'a Rules, wanted: &Stat) -> Vec<(Source<'a>, i32)> {
        let mut found = Vec::new();
        self.each_effect(rules, |effect, source| {
            if let Effect::Modify { stat, .. } = effect
                && stat == wanted
                && let Some(bonus) = SourceBonus::of(effect, source)
            {
                found.push((source, bonus.by));
            }
        });
        found
    }

    /// What the options and entertainments of the homes do, with how often it counts: the
    /// same in two homes is no better than in one.
    pub(super) fn home_effects<'a>(
        &self,
        rules: &'a Rules,
    ) -> Vec<(&'a [Effect], Source<'a>, usize)> {
        let mut most: BTreeMap<(Category, &str), usize> = BTreeMap::new();
        let mut places: Vec<(Category, Vec<&String>)> = Vec::new();
        for pick in &self.lifestyles {
            places.push((Category::LifestyleOptions, pick.options.iter().collect()));
            let assets = pick.entertainments.iter();
            places.extend(assets.map(|e| (Category::LifestyleOptions, e.options.iter().collect())));
            let ids = pick.entertainments.iter().map(|e| &e.id).collect();
            places.push((Category::Entertainments, ids));
        }
        for (category, ids) in &places {
            for id in ids {
                let times = ids.iter().filter(|other| *other == id).count();
                let most = most.entry((*category, id)).or_default();
                *most = times.max(*most);
            }
        }
        let options = rules.lifestyle_options.iter();
        let options = options.map(|o| (Category::LifestyleOptions, &*o.id, &*o.effects));
        let entertainments = rules.entertainments.iter();
        let entertainments =
            entertainments.map(|e| (Category::Entertainments, &*e.id, &*e.effects));
        let all = options.chain(entertainments);
        all.filter_map(|(category, id, effects)| {
            let times = *most.get(&(category, id))?;
            Some((effects, Source::entry(category, id), times))
        })
        .collect()
    }

    /// The damage to resist after resting in the home (Run Faster p.218-219, SL p.223).
    pub fn fatigue<'a>(&'a self, rules: &'a Rules, pick: &LifestylePick) -> Fatigue<'a> {
        let comforts = pick.level_now(rules, LifestyleCategory::Comforts);
        let mut allergies = Vec::new();
        if comforts <= ALLERGIES_UP_TO {
            let allergy = QualityId::new("quality/allergy");
            let picked = self.qualities.iter().filter(|q| q.id == allergy);
            let picked = picked.map(|q| (Source::Quality(q), &q.parts));
            let granted = self.granted_qualities(rules).into_iter();
            let granted = granted.filter(|g| *g.id == allergy);
            let granted = granted.map(|g| (g.by, g.parts));
            for (source, parts) in picked.chain(granted) {
                let part = |id: &str| parts.get(id).map(String::as_str);
                let severity = ["moderate", "severe", "extreme"]
                    .iter()
                    .position(|s| part("severity") == Some(s));
                // A level less for what is rarely met.
                let common = u8::from(part("prevalence") == Some("common"));
                let more = severity.map_or(0, |n| n as u8 + common);
                if more > 0 {
                    allergies.push((source, more));
                }
            }
        }
        Fatigue {
            damage: (FATIGUE - FATIGUE_PER_LEVEL * comforts).clamp(0, FATIGUE) as u8,
            allergies,
        }
    }

    /// What is wrong with the pick itself.
    pub(super) fn home_problems(&self, rules: &Rules, pick: &LifestylePick) -> Vec<String> {
        let name = tr!("lifestyle `{id}`", id = pick.id);
        let Some(lifestyle) = pick.lifestyle(rules) else {
            return vec![tr!("unknown {name}", name)];
        };
        let mut problems = Vec::new();
        if pick.months == 0 && !lifestyle.unused_is_free {
            problems.push(tr!("needs a month at least").to_owned());
        }
        if pick.people == 0 {
            problems.push(tr!("needs someone to live there").to_owned());
        }
        if !(1..=6).contains(&pick.rolled) {
            problems.push(tr!("needs a roll of 1 to 6").to_owned());
        }
        if !pick.raised.is_empty() && !self.rules.allows(RUN_FASTER) {
            problems.push(tr!(
                "raised levels: needs the book `{book}`",
                book = RUN_FASTER
            ));
        }
        option_problems(rules, &pick.options, false, &mut problems);
        let options = pick
            .all_options()
            .map(|id| (Category::LifestyleOptions, tr!("lifestyle option"), id));
        let entertainments = pick.entertainments.iter();
        let entertainments =
            entertainments.map(|e| (Category::Entertainments, tr!("entertainment"), &e.id));
        for (category, noun, id) in options.chain(entertainments) {
            let allowed = rules.entry_allowed(category, id, |book| self.rules.allows(book));
            if allowed && !self.has_home_entry(rules, category, id) {
                problems.push(tr!(
                    "{noun} `{id}`: needs the book `{book}`",
                    noun,
                    id,
                    book = RUN_FASTER
                ));
            }
        }
        for (i, e) in pick.entertainments.iter().enumerate() {
            let label = tr!("entertainment `{id}`", id = e.id);
            let Some(entertainment) = e.entertainment(rules) else {
                problems.push(tr!("unknown {label}", label));
                continue;
            };
            let earlier = &pick.entertainments[..i];
            if !entertainment.repeatable && earlier.iter().any(|other| other.id == e.id) {
                problems.push(tr!("{label} listed twice", label));
            }
            let least = entertainment.points;
            let most = entertainment.max_points.unwrap_or(least);
            if e.points.is_some_and(|n| !(least..=most).contains(&n)) {
                problems.push(tr!(
                    "{label}: takes {least} to {most} points",
                    label,
                    least,
                    most
                ));
            }
            if e.without_points && !self.rules.allows(HARD_TARGETS) {
                problems.push(tr!(
                    "{label} without points: needs the book `{book}`",
                    label,
                    book = HARD_TARGETS
                ));
            }
            option_problems(rules, &e.options, true, &mut problems);
        }
        problems.iter().map(|p| format!("{name}: {p}")).collect()
    }

    /// Why the home can't have the option, for all of it or for the asset `on`; whether it
    /// already has it makes no difference.
    pub fn option_problem(
        &self,
        rules: &Rules,
        pick: &LifestylePick,
        on: Option<&EntertainmentPick>,
        o: &LifestyleOption,
    ) -> Option<String> {
        let lifestyle = pick.lifestyle(rules)?;
        let advanced = self.rules.allows(RUN_FASTER);
        let fits = match o.on {
            OptionOn::Home => on.is_none(),
            OptionOn::Workplace | OptionOn::SmallAsset => on
                .and_then(|e| e.entertainment(rules))
                .is_some_and(|e| match o.on {
                    OptionOn::Workplace => e.workplace,
                    _ => e.kind == EntertainmentKind::Asset && e.points <= 2,
                }),
        };
        if !fits {
            return Some(tr!("is not for this").to_owned());
        }
        if lifestyle.included.contains(&o.id) {
            return Some(tr!("is part of the lifestyle already").to_owned());
        }
        // Core p.370; the advanced ones have them on the street too (Hard Targets p.142).
        if lifestyle.no_options && !advanced {
            return Some(tr!("not with lifestyle `{id}`", id = lifestyle.id));
        }
        if let Some(only) = o.only.as_ref().filter(|id| **id != pick.id) {
            return Some(tr!("only with lifestyle `{only}`", only));
        }
        // Run Faster p.224.
        if i32::from(o.points) + pick.starting_points(rules) < 0 {
            return Some(tr!(
                "needs {points} lifestyle points at the start",
                points = -o.points
            ));
        }
        if let Some(requires) = o.requires.as_ref()
            && !self.meets_requires(rules, Some(requires))
        {
            return Some(needed(rules, requires));
        }
        let homes = self.lifestyles.iter().filter(|_| o.excludes_everywhere);
        let mut had = homes.chain([pick]).flat_map(|p| &p.entertainments);
        if let Some(e) = had.find(|e| o.excludes.contains(&e.id)) {
            return Some(tr!("not with entertainment `{id}`", id = e.id));
        }
        let mut others = pick.options.iter();
        if let Some(id) = others.find(|id| o.excludes_options.contains(id)) {
            return Some(tr!("not with lifestyle option `{id}`", id));
        }
        // Run Faster p.216: no level below 0, nor above its maximum. Levels are raised before
        // the options count (Hard Targets p.139 and its samples), so those raised help.
        let mut with = pick.clone();
        if o.on == OptionOn::Home && !with.options.contains(&o.id) {
            with.options.push(o.id.clone());
        }
        let changed = o.levels.keys().chain(o.maximums.keys());
        let changed = changed.chain(o.needs_levels.keys());
        let low = changed.copied().find(|c| {
            let at = with.level(rules, *c);
            let raised = pick.raised.get(c).copied().unwrap_or(0);
            let least = o.needs_levels.get(c).copied().unwrap_or(0);
            at.level < i16::from(least) || at.max < at.level - i16::from(raised)
        });
        low.map(|c| tr!("{name} is too low for it", name = c.name()))
    }

    /// Why the home can't have the entertainment.
    pub fn entertainment_problem(
        &self,
        rules: &Rules,
        pick: &LifestylePick,
        e: &Entertainment,
    ) -> Option<String> {
        if pick.lifestyle(rules)?.without.contains(&e.kind) {
            return Some(tr!("not with lifestyle `{id}`", id = pick.id));
        }
        let needed = e.needs_lifestyle.as_ref();
        if let Some(id) = needed.filter(|id| self.lifestyles.iter().all(|p| p.id != **id)) {
            return Some(tr!("needs a lifestyle `{id}`, this one or another", id));
        }
        let elsewhere = self.lifestyles.iter().flat_map(|p| p.known_options(rules));
        let elsewhere = elsewhere.filter(|o| o.excludes_everywhere);
        let mut options = pick.known_options(rules).chain(elsewhere);
        let option = options.find(|o| o.excludes.contains(&e.id))?;
        Some(tr!("not with lifestyle option `{id}`", id = option.id))
    }

    /// What doesn't fit the home as it is now.
    fn home_report(&self, rules: &Rules, pick: &LifestylePick) -> Vec<String> {
        let mut problems = Vec::new();
        let mut misfits = |options: &[String], on: Option<&EntertainmentPick>| {
            let once: BTreeSet<_> = options.iter().collect();
            for o in once
                .into_iter()
                .filter_map(|id| lifestyle_option(rules, id))
            {
                if let Some(problem) = self.option_problem(rules, pick, on, o) {
                    problems.push(tr!("lifestyle option `{id}` {problem}", id = o.id, problem));
                }
            }
        };
        misfits(&pick.options, None);
        for e in &pick.entertainments {
            misfits(&e.options, Some(e));
        }
        for (e, entertainment) in pick
            .entertainments
            .iter()
            .filter_map(|e| Some((e, e.entertainment(rules)?)))
        {
            if let Some(problem) = self.entertainment_problem(rules, pick, entertainment) {
                problems.push(tr!("entertainment `{id}` {problem}", id = e.id, problem));
            }
            if entertainment.named && e.detail.is_empty() {
                problems.push(tr!("entertainment `{id}` needs a name", id = e.id));
            }
            if e.without_points
                && !pick.provides(rules, entertainment)
                && !pick.sells(rules, entertainment)
                && let Some(from) = &entertainment.free_from
            {
                problems.push(tr!(
                    "entertainment `{id}` takes points below lifestyle `{from}`",
                    id = e.id,
                    from
                ));
            }
        }
        for category in pick.raised.keys() {
            let CategoryLevel { level, max } = pick.level(rules, *category);
            if level > max {
                let name = category.name();
                problems.push(tr!("{name} {level}, at most {max}", name, level, max));
            }
        }
        let highest = rules.lifestyles.iter();
        let highest = highest.filter(|l| l.id == ERASED_LIFESTYLE_MAX);
        let above = |l: &Lifestyle| highest.clone().any(|max| l.tier > max.tier);
        if pick.lifestyle(rules).is_some_and(above)
            && pick.months_paid() > 1
            && self.stat_bonus(rules, Stat::Erased) > 0
        {
            problems.push(tr!("at most a month at a time for someone erased").into());
        }
        let LifestylePoints { spent, available } = self.lifestyle_points(rules, pick);
        if spent > available {
            problems.push(tr!(
                "{spent} lifestyle points spent, {available} available",
                spent,
                available
            ));
        }
        let name = tr!("lifestyle `{id}`", id = pick.id);
        problems.iter().map(|p| format!("{name}: {p}")).collect()
    }

    /// Everyone needs one (Core p.369, GRW p.372), even if it is only the street.
    pub(super) fn lifestyle_report(&self, rules: &Rules, report: &mut CreationReport) {
        if self.lifestyles.is_empty() {
            report
                .warnings
                .add(Area::Lifestyle, tr!("lifestyle: none chosen"));
        }
        let homes = self.lifestyles.iter();
        let problems = homes.flat_map(|p| self.home_report(rules, p));
        report.errors.add_all(Area::Lifestyle, problems);
    }
}

/// Unknown options, and those listed twice that can't be.
fn option_problems(rules: &Rules, ids: &[String], on_asset: bool, problems: &mut Vec<String>) {
    for (i, id) in ids.iter().enumerate() {
        match lifestyle_option(rules, id) {
            None => problems.push(tr!("unknown lifestyle option `{id}`", id)),
            Some(o) if (o.on != OptionOn::Home) != on_asset => {
                let place = if on_asset {
                    tr!("a whole home")
                } else {
                    tr!("an asset")
                };
                problems.push(tr!("lifestyle option `{id}` is for {place}", id, place));
            }
            Some(o) if !o.repeatable && ids[..i].contains(id) => {
                problems.push(tr!("lifestyle option `{id}` listed twice", id));
            }
            Some(_) => {}
        }
    }
}

/// What a lifestyle option requires.
fn needed(rules: &Rules, requires: &Requirement) -> String {
    match requires {
        Requirement::Not(not) => tr!("not with {what}", what = requirement(rules, not)),
        _ => tr!("needs {what}", what = requirement(rules, requires)),
    }
}

fn requirement(rules: &Rules, requires: &Requirement) -> String {
    match requires {
        Requirement::Any(any) => {
            let any: Vec<_> = any.iter().map(|r| requirement(rules, r)).collect();
            any.join(tr!(" or "))
        }
        Requirement::Gear(id) => format!("`{id}`"),
        Requirement::QualityOption { id, options } => {
            let options = options.iter();
            let options = options.map(|o| choice_name(rules, Category::Qualities, id, o));
            let options = options.collect::<Vec<_>>().join(tr!(" or "));
            tr!("quality `{id}` ({options})", id, options)
        }
        other => format!("{other:?}"),
    }
}
