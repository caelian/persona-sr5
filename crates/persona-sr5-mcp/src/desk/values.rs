//! What the picks of a character come to, for agents.

mod gear;
mod matrix;

use std::collections::BTreeMap;

use persona_sr5_core::character::{
    self, Bonus, BonusKind, Character, DicePool, KnowledgeKind, KnowledgePick, NATURAL,
    QualityPick, SkillKey,
};
use persona_sr5_core::described::{quality_label, quality_texts};
use persona_sr5_core::edit::{attribute_range, attribute_start};
use persona_sr5_core::names::{
    base_text, bonus_condition, bonus_source, by_name, fund_text, gear_detail, gear_label,
    initiative_text, knowledge_soft_name, lifestyle_label, limb_tests, picked_name, skill_label,
    source_label, sum_text, test_name,
};
use persona_sr5_core::rules::{
    Attribute, Category, LifestyleCategory, Limit, RUN_FASTER, Rules, Stat,
};
use serde_json::{Value, json};

const SPECIAL: [Attribute; 2] = [Attribute::Magic, Attribute::Resonance];

/// What is looked up by its name is in the order of the names, unlike in the document.
pub(super) fn values(rules: &Rules, c: &Character) -> Value {
    json!({
        "skillsofts": skillsofts(rules, c),
        "attributes": attributes(rules, c),
        "unarmed": gear::unarmed(rules, c),
        "natural-weapons": gear::natural_attacks(rules, c),
        "power-attacks": gear::power_attacks(rules, c),
        "hidden-items": c.hiding(rules).map(|(by, items)| {
            json!({ "concealability": by, "items": items })
        }),
        "gear": gear::gear(rules, c),
        "weapons": gear::weapons(rules, c),
        "toxins": gear::toxins(rules, c),
        "drugs": gear::drugs(rules, c),
        "addictions": gear::addictions(rules, c),
        "vehicles": gear::vehicles(rules, c),
        "qualities": qualities(rules, c),
        "foci": gear::foci(rules, c),
        "rigger-console": matrix::console(rules, c),
        "matrix": matrix::matrix(rules, c),
        "jumped-in": matrix::jumped_in(rules, c),
        "resonance": matrix::resonance(rules, c),
        "network": matrix::network(rules, c),
        "cyberlimbs": limbs(rules, c),
        "lifestyles": lifestyles(rules, c),
        "other-upkeep-a-month": upkeep(rules, c),
        "salary-a-month": c.salary(rules),
        "trust-fund-a-month": c.trust_fund(rules).map(|(fund, _)| fund_text(fund)),
        "drain-from-broken-strictures": c.stricture_drain(),
        "tests": tests(rules, c),
        "situational": situational(rules, c),
        "skills": skills(rules, c),
        "knowledge": knowledge(rules, c),
        "derived": derived(rules, c),
    })
}

fn attributes(rules: &Rules, c: &Character) -> Vec<Value> {
    NATURAL
        .into_iter()
        .chain(SPECIAL)
        .filter_map(|a| {
            let range = attribute_range(rules, c, a, attribute_start(rules, c, a)?);
            let value = json!({
                "attribute": a,
                "natural": c.natural(rules, a),
                "augmented": c.attribute(rules, a),
                "min": range.start(),
                "max": range.end(),
            });
            Some(value)
        })
        .collect()
}

fn skills(rules: &Rules, c: &Character) -> Vec<Value> {
    let skills = rules.skills.iter().flat_map(|skill| {
        c.skill_details(rules, skill)
            .into_iter()
            .filter_map(|detail| {
                let key = SkillKey::Active(&skill.id, detail.as_ref());
                let rating = c.rating_of(rules, key);
                let pool = c.dice_pool(rules, &skill.id, detail.as_ref())?;
                (rating > 0 || pool.skillsoft().is_some()).then(|| {
                    let name = skill_label(rules, &skill.id, detail.as_ref());
                    let value = json!({
                        "skill": name,
                        "rating": rating,
                        "software/activesoft": pool.skillsoft(),
                        "dice": pool_value(rules, &pool),
                    });
                    (name, value)
                })
            })
    });
    let skills = by_name(skills, |(name, _)| name.clone());
    skills.into_iter().map(|(_, value)| value).collect()
}

fn skillsofts(rules: &Rules, c: &Character) -> Value {
    let load = c.skillsoft_load(rules);
    let softs = by_name(c.skillsoft_knowledge(rules), |p| {
        knowledge_soft_name(rules, p)
    });
    let softs = softs.into_iter().map(|p| {
        json!({
            "soft": gear_label(rules, p),
            "detail": gear_detail(rules, p),
            "rating": p.rating,
            "dice": c.knowledge_soft_pool(rules, p).map(|pool| pool_value(rules, &pool)),
        })
    });
    json!({
        "ratings-running": load.map(|(used, _)| used),
        "ratings-max": load.map(|(_, max)| max),
        "knowledge": softs.collect::<Vec<_>>(),
    })
}

fn knowledge(rules: &Rules, c: &Character) -> Vec<Value> {
    // A native language needs no test, so it has no dice.
    let known = |k: &&KnowledgePick| picked_name(rules, Category::KnowledgeSkills, &k.name);
    let knowledge = KnowledgeKind::ALL.into_iter().flat_map(|kind| {
        let of_kind = c.knowledge.iter().filter(move |k| k.kind == kind);
        by_name(of_kind, known)
    });
    knowledge
        .map(|k| {
            let pool = c.knowledge_pool(rules, k);
            json!({
                "skill": known(&k),
                "kind": k.kind,
                "native": k.native,
                "rating": k.rating,
                "dice": pool.as_ref().map(|pool| pool_value(rules, pool)),
            })
        })
        .collect()
}

fn lifestyles(rules: &Rules, c: &Character) -> Vec<Value> {
    let advanced = c.rules.allows(RUN_FASTER);
    let lifestyles = c.lifestyles.iter().zip(c.lifestyle_costs(rules));
    lifestyles
        .map(|(pick, cost)| {
            let mut home = json!({
                "lifestyle": lifestyle_label(rules, pick),
                "nuyen-a-month": cost.month,
                "nuyen-in-all": cost.total,
            });
            if advanced {
                let points = c.lifestyle_points(rules, pick);
                let levels = LifestyleCategory::ALL.map(|category| {
                    let level = pick.level(rules, category);
                    (
                        category,
                        json!({
                            "level": level.level,
                            "maximum": level.max,
                        }),
                    )
                });
                let fatigue = c.fatigue(rules, pick);
                let response = pick.response_time(rules);
                home["levels"] = json!(BTreeMap::from(levels));
                if pick.comforts_change != 0 {
                    let now = pick.level_now(rules, LifestyleCategory::Comforts);
                    home["comforts-this-month"] = json!(now);
                }
                home["points-spent"] = json!(points.spent);
                home["points-available"] = json!(points.available);
                home["fatigue-stun-damage"] = json!(fatigue.damage);
                home["fatigue-more-from-allergies"] = json!(fatigue.from_allergies());
                home["zone"] = json!(response.zone);
                home["response-time"] = json!(response.in_words());
            }
            home
        })
        .collect()
}

/// A month, lifestyles aside.
fn upkeep(rules: &Rules, c: &Character) -> u32 {
    let upkeep = c.upkeep(rules);
    let upkeep: u32 = upkeep.iter().map(|(_, cost)| cost).sum();
    upkeep.saturating_add(c.group_dues(rules))
}

/// For tests with them in place of the body's, on which the `dice` of skills are based.
fn limbs(rules: &Rules, c: &Character) -> Vec<Value> {
    let limbs = limb_tests(rules, c).into_iter();
    limbs
        .map(|(name, test)| {
            json!({
                "limb": name,
                "strength": test.values[0],
                "strength-dice-change": test.dice[0],
                "agility": test.values[1],
                "agility-dice-change": test.dice[1],
            })
        })
        .collect()
}

fn qualities(rules: &Rules, c: &Character) -> Vec<Value> {
    // With `from` it comes with something else.
    let quality = |pick: &QualityPick, from: Option<String>| {
        let name = quality_label(rules, pick);
        let value = json!({
            "quality": name,
            "id": pick.id,
            "from": from,
            "does": quality_texts(rules, pick),
            "mentor": c.mentor_texts(rules, pick),
        });
        (name, value)
    };
    let granted = c.granted_qualities(rules).into_iter();
    let granted = granted.map(|g| quality(&g.as_pick(), Some(source_label(rules, g.by))));
    let qualities = c.qualities.iter().map(|pick| quality(pick, None));
    let qualities = by_name(qualities.chain(granted), |(name, _)| name.clone());
    qualities.into_iter().map(|(_, value)| value).collect()
}

fn tests(rules: &Rules, c: &Character) -> Vec<Value> {
    let mut tests = Character::COMBAT_TESTS.to_vec();
    tests.extend(c.drain_tests(rules));
    tests.extend(c.attribute_tests(rules));
    tests
        .into_iter()
        .map(|test| {
            json!({
                "test": test_name(test),
                "threshold": c.test_threshold(rules, test),
                "limit": c.test_limit(rules, test),
                "dice": pool_value(rules, &c.test_pool(rules, test)),
            })
        })
        .collect()
}

fn situational(rules: &Rules, c: &Character) -> Vec<Value> {
    let situational = c.situational_dice(rules);
    situational.iter().map(|b| bonus_value(rules, b)).collect()
}

/// A test's dice, what they are made of and what their total leaves out.
fn pool_value(rules: &Rules, pool: &DicePool) -> Value {
    pool_beside(rules, pool, &[])
}

/// The same without what the values beside it have already, see `Bonus::is_counted`.
fn pool_beside(rules: &Rules, pool: &DicePool, counted: &[BonusKind]) -> Value {
    let in_total = pool.bonuses.iter().filter(|b| b.in_total());
    let mut value = made_of(rules, json!(pool.total()), sum_text(&pool.base), in_total);
    if let Some(sum) = pool.below_zero() {
        // What adds dice makes up for that first; Push the Limit adds to 0.
        value["below-zero"] = json!(sum);
    }
    let left_out = pool.bonuses.iter().filter(|b| !b.is_counted(counted));
    let left_out: Vec<_> = left_out.map(|b| bonus_value(rules, b)).collect();
    if !left_out.is_empty() {
        value["not-in-total"] = json!(left_out);
    }
    value
}

/// A value other than dice, what it is made of beside it.
fn explained(rules: &Rules, value: &character::Value) -> Value {
    explained_as(rules, json!(value.total()), value)
}

/// The same with the total written differently.
fn explained_as(rules: &Rules, total: Value, value: &character::Value) -> Value {
    made_of(rules, total, base_text(&value.base), &value.bonuses)
}

/// A total with its base, if it has one, and the bonuses it includes.
fn made_of<'a>(
    rules: &Rules,
    total: Value,
    base: String,
    bonuses: impl IntoIterator<Item = &'a Bonus<'a>>,
) -> Value {
    let mut value = json!({ "total": total });
    if !base.is_empty() {
        value["base"] = json!(base);
    }
    let bonuses = bonuses.into_iter();
    let bonuses = bonuses.map(|b| json!({ "by": b.by, "from": bonus_source(rules, b) }));
    let bonuses: Vec<_> = bonuses.collect();
    if !bonuses.is_empty() {
        value["in-total"] = json!(bonuses);
    }
    value
}

/// The derived values, those the app explains with what they are made of.
fn derived(rules: &Rules, c: &Character) -> Value {
    let d = c.derived(rules);
    let mut values = json!(d);
    values["initiative"] = json!(initiative_text(&d.initiative));
    values["astral-initiative"] = json!(d.astral_initiative.as_ref().map(initiative_text));
    let made_of = [
        ("initiative", c.initiative(rules)),
        ("physical-limit", c.limit(rules, Limit::Physical)),
        ("mental-limit", c.limit(rules, Limit::Mental)),
        ("social-limit", c.limit(rules, Limit::Social)),
        ("unlisted-limits", c.other_limits(rules)),
        ("physical-monitor", c.monitor(rules, Attribute::Body)),
        ("stun-monitor", c.monitor(rules, Attribute::Willpower)),
        ("overflow", c.overflow(rules)),
        ("armor", c.armor(rules)),
        (
            "hardened-mystic-armor",
            c.stat_value(rules, Stat::HardenedMysticArmor),
        ),
        ("reach", c.stat_value(rules, Stat::Reach)),
        (
            "biofeedback-filtering",
            c.stat_value(rules, Stat::BiofeedbackFiltering),
        ),
        (
            "wound-boxes-shared",
            c.stat_value(rules, Stat::WoundBoxesShared),
        ),
        ("street-cred", c.street_cred()),
        ("notoriety", c.notoriety(rules)),
        ("public-awareness", c.public_awareness(rules)),
    ];
    for (key, value) in made_of {
        values[key] = explained_as(rules, values[key].take(), &value);
    }
    values
}

fn bonus_value(rules: &Rules, bonus: &Bonus) -> Value {
    let mut value = json!({
        "by": bonus.by,
        "to": bonus.kind,
        "from": bonus_source(rules, bonus),
    });
    // Without one it always applies.
    if let Some(when) = bonus_condition(rules, bonus) {
        value["when"] = json!(when);
    }
    value
}
