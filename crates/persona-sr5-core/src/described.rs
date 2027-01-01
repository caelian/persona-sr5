//! What qualities, mentor spirits, powers and gear do, in words made from their effects.

use std::collections::BTreeMap;

use crate::character::{
    BonusTo, Character, FreePower, IMPROVED_ABILITY, MentorSide, Picked, QualityPick, SkillKey,
    Source, SourceBonus, WAY_DISCOUNT,
};
use crate::language::{decimal, in_sentence, nuyen};
use crate::names::*;
use crate::rules::{
    ANY_SPIRIT, AttributeKind, AttributeRef, Category, DamageBase, Dependency, Effect, LimitRef,
    MentorKind, MentorSpirit, MentorTest, PoolTarget, Quality, Rules, SkillRef, SkillSet, Stat,
    Trained, Way, Weapon,
};
use crate::tr;

/// What an effect does.
#[derive(Debug, PartialEq)]
struct Told {
    /// The condition it needs, or what about `to` it changes, such as the cost of learning.
    when: Option<String>,
    /// What it goes to; absent where the condition names it.
    to: Option<String>,
    /// How much, empty where the rest says it all.
    by: String,
}

impl Told {
    fn new(to: impl Into<String>, by: impl Into<String>) -> Self {
        Told {
            when: None,
            to: Some(to.into()),
            by: by.into(),
        }
    }

    fn about(what: &str, to: String, by: impl Into<String>) -> Self {
        Told {
            when: Some(what.into()),
            ..Told::new(to, by)
        }
    }

    /// "Noticing by sight" and "+2 dice"
    fn line(self) -> (String, String) {
        let label = match (self.when, self.to) {
            (Some(when), Some(to)) => format!("{when}: {to}"),
            (when, to) => when.or(to).unwrap_or_default(),
        };
        (label, self.by)
    }

    /// "Noticing by sight +2 dice"
    fn text(self) -> String {
        let (label, by) = self.line();
        format!("{label} {by}").trim_end().to_owned()
    }
}

/// What the bonus goes to, or its condition, and how much it is.
pub fn bonus_text(rules: &Rules, bonus: &SourceBonus) -> (String, String) {
    told_bonus(rules, bonus, None).line()
}

/// "Reaction +1", "Noticing by sight +2 dice"
pub fn bonus_texts(rules: &Rules, bonuses: &[SourceBonus]) -> Vec<String> {
    let bonuses = bonuses.iter();
    bonuses.map(|b| told_bonus(rules, b, None).text()).collect()
}

fn told_bonus(rules: &Rules, bonus: &SourceBonus, source: Option<Source>) -> Told {
    let by = match bonus.to {
        // There is no amount to it.
        BonusTo::Stat(
            Stat::NoWoundModifiers
            | Stat::UnarmedPhysical
            | Stat::UnarmedEither
            | Stat::SecondArms
            | Stat::ReducedToOne(_)
            | Stat::Wheelchair
            | Stat::Frail
            // Always by 1, which their texts say.
            | Stat::Stigma
            | Stat::LifestyleLevel
            | Stat::LightningReflexes
            | Stat::Erased,
        ) => String::new(),
        BonusTo::Stat(Stat::LifestyleCost | Stat::ClothingCost | Stat::VehicleCost) => {
            format!("{:+}%", bonus.by)
        }
        BonusTo::Stat(Stat::GearKarma) => tr!("{karma} Karma", karma = bonus.by),
        BonusTo::Stat(Stat::SalaryFactor) => format!("×{}", bonus.by),
        BonusTo::Stat(Stat::BorrowedNuyen | Stat::Salary) => nuyen(bonus.by.unsigned_abs()),
        BonusTo::Stat(Stat::Upkeep) => format!("+{}", nuyen(bonus.by.unsigned_abs())),
        _ => by_text(bonus.kind, bonus.by),
    };
    let condition = |id: &str| {
        let condition = rules.conditions.iter().find(|c| c.id == id);
        (
            display_name(rules, Category::Conditions, id),
            condition.is_some_and(|c| c.tests_open),
        )
    };
    let when = bonus.when.map(condition);
    let named = when.as_ref().is_some_and(|(_, open)| !open);
    let to = (!named).then(|| match &bonus.to {
        BonusTo::Attribute(a) => attribute_name(*a).into(),
        BonusTo::Limit(l) => tr!("{limit} limit", limit = limit_name(*l)),
        BonusTo::Stat(stat) => match stat {
            Stat::InitiativeDice => tr!("Initiative dice").into(),
            Stat::InitiativeBoost => tr!("Initiative Score for this Combat Turn").into(),
            Stat::HotSimDice => tr!("Initiative dice in hot-sim").into(),
            Stat::ConditionMonitors => tr!("Both condition monitors").into(),
            Stat::ReducedToOne(a) => tr!(
                "{attribute} is reduced to 1",
                attribute = attribute_name(*a)
            ),
            Stat::AllLimits => tr!("All limits").into(),
            // Drugs give it too: there it says what it doesn't add up with.
            Stat::HighPainTolerance if !matches!(source, Some(Source::Quality(_))) => {
                tr!("Damage ignored for wound modifiers (High Pain Tolerance)").into()
            }
            Stat::HighPainTolerance | Stat::WoundBoxesIgnored => {
                tr!("Damage ignored for wound modifiers").into()
            }
            Stat::WoundBoxesShared => {
                tr!("Damage ignored for wound modifiers, on either monitor").into()
            }
            Stat::FreeSpells => tr!("Free spells").into(),
            Stat::NoWoundModifiers => tr!("No wound modifiers").into(),
            Stat::BowStrength => tr!("Strength for the Rating of a bow").into(),
            Stat::ThrowingRange => tr!("Strength for throwing range").into(),
            Stat::UnarmedAp => tr!("Unarmed AP").into(),
            Stat::UnarmedDamage => tr!("Unarmed damage").into(),
            Stat::UnarmedPhysical => tr!("Unarmed attacks do Physical damage").into(),
            Stat::UnarmedEither => tr!("Unarmed attacks do Physical or Stun damage").into(),
            Stat::SpiritServices(spirit) => match chosen_spirit(rules, spirit, source) {
                Some(spirit) => tr!("Services of each spirit ({spirit})", spirit),
                None => tr!("Services of each spirit").into(),
            },
            Stat::FocusAddiction => tr!("Magic against focus addiction").into(),
            Stat::WeaponModifications => tr!("Points to modify one weapon").into(),
            Stat::ToxinPower => tr!("Power of toxins").into(),
            Stat::HiddenItems => tr!("Concealability of hidden items").into(),
            Stat::LifestyleCost => tr!("Lifestyle cost").into(),
            Stat::Stigma => {
                tr!("Counts as 1 social stigma; every 3 lower the Social limit by 1").into()
            }
            Stat::Upkeep => tr!("Monthly upkeep below a High lifestyle").into(),
            Stat::GearKarma => tr!("Most Karma to turn into nuyen at creation").into(),
            Stat::BorrowedNuyen => tr!("Nuyen at creation, but none for Karma").into(),
            Stat::HighContacts => {
                tr!("Free Karma per Charisma at creation for contacts of Connection 8 and up")
                    .into()
            }
            Stat::RestrictedGear => tr!("Items of Availability up to 24 at creation").into(),
            Stat::Matrix(a) => matrix_attribute_name(*a).into(),
            Stat::ProgramSlots => tr!("Programs at the same time").into(),
            Stat::Armor => tr!("Armor").into(),
            Stat::HardenedArmor => tr!("Hardened armor").into(),
            Stat::HardenedMysticArmor => tr!("Hardened mystic armor").into(),
            Stat::BiofeedbackFiltering => tr!("Biofeedback filtering").into(),
            Stat::Reach => tr!("Reach").into(),
            Stat::Notoriety => tr!("Notoriety").into(),
            Stat::PublicAwareness => tr!("Public Awareness").into(),
            Stat::Erased => tr!("Public Awareness never rises above 1").into(),
            Stat::Salary => tr!("Salary a month").into(),
            Stat::SalaryFactor => tr!("Salary of a day job").into(),
            Stat::Overflow => tr!("Overflow").into(),
            Stat::PhysicalMonitor => tr!("Physical monitor").into(),
            Stat::StunMonitor => tr!("Stun monitor").into(),
            Stat::LightningReflexes => {
                tr!("Initiative +1 and 1 more Initiative Die, unless anything else gives such dice")
                    .into()
            }
            Stat::Wheelchair => {
                tr!("Moves by wheelchair: walks Agility × 3 and runs Agility × 4 meters").into()
            }
            Stat::Frail => {
                tr!("Nothing raises a Physical attribute above its natural maximum").into()
            }
            Stat::Overclocking => tr!("One attribute of the cyberdeck, chosen there").into(),
            Stat::VehicleCost => tr!("Cost of vehicles without a rigger interface").into(),
            Stat::WalkRate => tr!("Walk rate").into(),
            Stat::RunRate => tr!("Run rate").into(),
            Stat::SprintPerHit => tr!("Sprint, per hit").into(),
            Stat::ClothingCost => tr!("Cost of clothing and armor").into(),
            Stat::SecondArms => tr!("A second pair of arms").into(),
            Stat::KickDamage => tr!("Kick damage").into(),
            Stat::AttributeMax(a) => {
                let chosen = source.and_then(|s| s.attribute());
                let attribute = match a {
                    AttributeRef::Fixed(a) => Some(*a),
                    AttributeRef::Chosen => chosen,
                };
                match attribute.map(attribute_name) {
                    Some(attribute) => tr!("Maximum of {attribute}", attribute),
                    None => tr!("Maximum of the chosen attribute").into(),
                }
            }
            Stat::SkillMax(skill) => match (skill, source.and_then(|s| s.skill_key())) {
                (SkillRef::Id(id), _) => {
                    tr!(
                        "Maximum of {skill}",
                        skill = display_name(rules, Category::Skills, id)
                    )
                }
                (_, Some(key)) => tr!("Maximum of {skill}", skill = skill_name(rules, &key)),
                _ => tr!("Maximum of the chosen skill").into(),
            },
            Stat::SustainFree => {
                tr!("Force or level of a spell or complex form sustained without penalty").into()
            }
            Stat::NativeLanguages => tr!("Native languages").into(),
            Stat::LifestyleLevel => tr!("Lifestyle costs as much as the next higher one").into(),
            Stat::WoundInterval => tr!("Boxes of damage for each wound modifier").into(),
            Stat::Limit(LimitRef::Chosen) => tr!("The chosen limit").into(),
            stat => format!("{stat:?}"),
        },
        BonusTo::Skill(key) => skill_name(rules, key),
        BonusTo::Pool(pool) => pool_name(rules, pool, source),
        // Without tests of its own it is for all.
        BonusTo::Situation if when.is_some() => tr!("All tests").into(),
        BonusTo::Situation => tr!("Situational").into(),
    });
    Told {
        when: when.map(|(name, _)| name),
        to,
        by,
    }
}

/// The tests of a pool other than one skill's.
fn pool_name(rules: &Rules, pool: &PoolTarget, source: Option<Source>) -> String {
    let spirits = |id: &str| display_name(rules, Category::Spirits, id);
    match pool {
        PoolTarget::Test(test) => test_name(*test),
        PoolTarget::All => tr!("All tests").into(),
        PoolTarget::Actions => tr!("All actions").into(),
        PoolTarget::Attributes(kind) => match kind {
            AttributeKind::Physical => tr!("Tests with a Physical attribute").into(),
            AttributeKind::Mental => tr!("Tests with a Mental attribute").into(),
        },
        PoolTarget::Dependency => {
            let kind = match source {
                Some(Source::Quality(pick)) => pick.depends(rules),
                _ => None,
            };
            match kind {
                Some(Dependency::Psychological) => tr!("Tests with a Mental attribute").into(),
                Some(Dependency::Physiological) => tr!("Tests with a Physical attribute").into(),
                Some(Dependency::Both) => tr!("Tests with a Mental or Physical attribute").into(),
                None => tr!("Tests withdrawal affects").into(),
            }
        }
        PoolTarget::Attribute(a) => tr!("Tests with {attribute}", attribute = attribute_name(*a)),
        PoolTarget::AnyAttribute(any) => {
            let names: Vec<_> = any.iter().map(|a| attribute_name(*a)).collect();
            tr!(
                "Tests with {attribute}",
                attribute = names.join(tr!(" or "))
            )
        }
        PoolTarget::Knowledge => tr!("Knowledge skills").into(),
        PoolTarget::Language => tr!("Languages").into(),
        PoolTarget::Category(category) => skills_name(*category).into(),
        PoolTarget::SpellCategory(category) => spells_name(*category).into(),
        PoolTarget::ChosenSpells(skill) => {
            tr!(
                "{skill} (chosen spells)",
                skill = display_name(rules, Category::Skills, skill)
            )
        }
        PoolTarget::Spirit {
            skill,
            spirit,
            except,
        } => {
            let skill = display_name(rules, Category::Skills, skill);
            match spirit {
                Some(SkillRef::Id(id)) => format!("{skill} ({})", spirits(id)),
                Some(chosen) => match chosen_spirit(rules, chosen, source) {
                    Some(spirit) => format!("{skill} ({spirit})"),
                    None => tr!("{skill} (chosen spirit)", skill),
                },
                None => {
                    let except: Vec<_> = except.iter().map(|id| spirits(id)).collect();
                    tr!(
                        "{skill} (all but {spirits})",
                        skill,
                        spirits = except.join(", ")
                    )
                }
            }
        }
        PoolTarget::MatrixAction(SkillRef::Id(id)) => {
            display_name(rules, Category::MatrixActions, id)
        }
        PoolTarget::MatrixAction(SkillRef::Chosen) => {
            match source.and_then(|s| s.matrix_action()) {
                Some(id) => display_name(rules, Category::MatrixActions, id),
                None => tr!("The chosen Matrix action").into(),
            }
        }
        PoolTarget::Skill(SkillRef::Chosen) => tr!("The chosen skill").into(),
        PoolTarget::Skill(SkillRef::Id(id)) => display_name(rules, Category::Skills, id),
    }
}

fn skill_name(rules: &Rules, key: &SkillKey) -> String {
    match key {
        SkillKey::Active(id, detail) => skill_label(rules, id, *detail),
        SkillKey::Knowledge(name) => picked_name(rules, Category::KnowledgeSkills, name),
    }
}

/// The type of spirit meant; `None` for every one and while it is not chosen.
fn chosen_spirit(
    rules: &Rules,
    spirit: &SkillRef<String>,
    source: Option<Source>,
) -> Option<String> {
    let id = match spirit {
        SkillRef::Id(id) if id == ANY_SPIRIT => None,
        SkillRef::Id(id) => Some(id.as_str()),
        SkillRef::Chosen => source.and_then(|s| s.spirit()),
    };
    id.map(|id| display_name(rules, Category::Spirits, id))
}

/// "Engineering group".
pub fn group_name(rules: &Rules, id: &str) -> String {
    tr!(
        "{group} group",
        group = display_name(rules, Category::SkillGroups, id)
    )
}

/// "Artisan or Engineering group".
pub(crate) fn skills_text(rules: &Rules, sets: &[SkillSet]) -> String {
    let names: Vec<_> = sets
        .iter()
        .map(|set| match set {
            SkillSet::Skill(id) => display_name(rules, Category::Skills, id),
            SkillSet::Group(SkillRef::Id(id)) => group_name(rules, id),
            SkillSet::Category(category) => skills_name(*category).to_owned(),
            SkillSet::Group(SkillRef::Chosen) => tr!("The chosen skill group").into(),
            SkillSet::Reading => tr!("Knowledge skills that need reading").into(),
            SkillSet::All => tr!("Skills of every kind").into(),
            SkillSet::Knowledge(kinds) => {
                let kinds: Vec<_> = kinds.iter().map(|k| knowledge_kind_name(*k)).collect();
                tr!("Knowledge skills ({kinds})", kinds = kinds.join(", "))
            }
        })
        .collect();
    names.join(tr!(" or "))
}

/// What the effects of `source` add and grant. `skills` are those a skill still to be
/// chosen may be.
fn told(rules: &Rules, effects: &[Effect], source: Source, skills: &[SkillSet]) -> Vec<Told> {
    let all = effects.iter();
    all.flat_map(|effect| told_effect(rules, effect, source, skills))
        .collect()
}

fn told_effect(rules: &Rules, effect: &Effect, source: Source, skills: &[SkillSet]) -> Vec<Told> {
    let set = |set: &SkillSet| match (set, source.group()) {
        (SkillSet::Group(SkillRef::Chosen), Some(id)) => group_name(rules, id),
        _ => skills_text(rules, std::slice::from_ref(set)),
    };
    let one = match effect {
        Effect::Grant {
            quality,
            detail,
            parts,
        } => {
            let parts = detail.iter().chain(parts.values());
            let parts: Vec<_> = parts
                .map(|p| in_sentence(&choice_name(rules, Category::Qualities, quality, p)))
                .collect();
            let name = display_name(rules, Category::Qualities, quality);
            Told::new(with_choice(name, &parts.join(", ")), tr!("granted"))
        }
        Effect::Choose { then, .. } => return told(rules, then, source, skills),
        Effect::Modify {
            stat: Stat::Limit(LimitRef::Chosen),
            by,
        } if !source.limits().is_empty() => {
            let limits = source.limits().iter().map(|(limit, levels)| {
                let by = by.at(None, &Default::default()) * i32::from(*levels);
                Told::new(
                    tr!("{limit} limit", limit = limit_name(*limit)),
                    format!("{by:+}"),
                )
            });
            return limits.collect();
        }
        Effect::CyberwareEssence(factor) => {
            Told::new(tr!("Essence cost of cyberware"), format!("×{factor}"))
        }
        Effect::NoBioware => Told::new(tr!("The body rejects bioware"), ""),
        Effect::NoOffHand => Told::new(tr!("No -2 dice for using the off hand"), ""),
        Effect::NoSpecialization => Told::new(tr!("No dice for specializations of this skill"), ""),
        Effect::Unaware(skills) => Told::about(tr!("Can't be used untrained"), set(skills), ""),
        Effect::ForbidSkills(skills) => Told::about(tr!("Can't be learned"), set(skills), ""),
        Effect::ForbidGroups(skills) => {
            Told::about(tr!("Can't be learned as a group"), set(skills), "")
        }
        Effect::Cost { skills, factor, .. } => {
            Told::about(tr!("Cost of learning"), set(skills), format!("×{factor}"))
        }
        Effect::RankDiscount {
            skills,
            from,
            to,
            karma,
        } => {
            let ranks = match to {
                Some(to) => tr!("Cost of each rank from {from} to {to} in play", from, to),
                None => tr!("Cost of each rank from {from} up in play", from),
            };
            let karma = format!("{:+}", -karma);
            Told::about(&ranks, set(skills), tr!("{karma} Karma", karma))
        }
        Effect::HalfPrice(kind) => Told::about(
            tr!("Cost of the ranks at creation, all together"),
            set(&SkillSet::Knowledge(vec![*kind])),
            "×½",
        ),
        Effect::TrustFund(funds) => {
            let Source::Quality(pick) = source else {
                return Vec::new();
            };
            let mut options = pick.parts.values();
            let Some(fund) = options.find_map(|option| funds.get(option)) else {
                return Vec::new();
            };
            let lifestyle = display_name(rules, Category::Lifestyles, &fund.lifestyle);
            Told::new(
                tr!("Each month the {lifestyle} lifestyle and", lifestyle),
                fund_text(fund),
            )
        }
        Effect::Training { of, percent } => {
            let of = match of {
                Trained::Ratings => tr!("Attributes and skills").to_owned(),
                Trained::Attributes(AttributeKind::Physical) => tr!("Physical attributes").into(),
                Trained::Attributes(AttributeKind::Mental) => tr!("Mental attributes").into(),
                Trained::Group(id) => group_name(rules, id),
                Trained::Languages => tr!("Languages").into(),
                Trained::Magic => tr!("Magic, magical skills and spells").into(),
            };
            Told::about(tr!("Training time"), of, format!("{percent:+}%"))
        }
        _ => {
            let Some(bonus) = SourceBonus::of(effect, source) else {
                return Vec::new();
            };
            let mut told = told_bonus(rules, &bonus, Some(source));
            let open = BonusTo::Pool(&PoolTarget::Skill(SkillRef::Chosen));
            if bonus.to == open && told.to.is_some() && !skills.is_empty() {
                let text = skills_text(rules, skills);
                let listed = skills.iter().all(|s| matches!(s, SkillSet::Skill(_)));
                // "Social skills" alone would read as all of them.
                told.to = Some(match listed {
                    true => text,
                    false => format!("{} ({text})", tr!("The chosen skill")),
                });
            }
            told
        }
    };
    vec![one]
}

/// What the effects of `source` go to and how much they are; see `told`.
pub fn effect_lines(
    rules: &Rules,
    effects: &[Effect],
    source: Source,
    skills: &[SkillSet],
) -> Vec<(String, String)> {
    let lines = told(rules, effects, source, skills).into_iter();
    let mut lines: Vec<_> = lines.map(Told::line).collect();
    // One condition may cover several skills.
    lines.dedup();
    lines
}

/// The same in one text each, "Running, Gymnastics +2 dice" for what gets the same.
fn effect_texts(
    rules: &Rules,
    effects: &[Effect],
    source: Source,
    skills: &[SkillSet],
) -> Vec<String> {
    let mut texts: Vec<Told> = Vec::new();
    for next in told(rules, effects, source, skills) {
        match texts.last_mut() {
            Some(last)
                if last.when == next.when
                    && last.by == next.by
                    && (next.when.is_some() || !next.by.is_empty()) =>
            {
                if let (Some(to), Some(more)) = (&mut last.to, next.to) {
                    *to = format!("{to}, {more}");
                }
            }
            _ => texts.push(next),
        }
    }
    texts.into_iter().map(Told::text).collect()
}

/// "Mentor Spirit (Raven)", "Exceptional Attribute (Agility)": the quality with what was chosen.
pub fn quality_label(rules: &Rules, pick: &QualityPick) -> String {
    let mentor = pick.mentor.as_ref();
    let mentor = mentor.map(|id| display_name(rules, Category::MentorSpirits, id));
    // Its advantage names the skill chosen for it.
    let choice = mentor.or_else(|| chosen(rules, pick)).unwrap_or_default();
    with_choice(source_label(rules, Source::Quality(pick)), &choice)
}

/// What the quality does with the choices made for it; that of its mentor is in `mentor_texts`.
pub fn quality_texts(rules: &Rules, pick: &QualityPick) -> Vec<String> {
    let quality = rules.qualities.iter().find(|q| q.id == pick.id);
    let effects = quality.map_or(&[][..], |q| &q.effects);
    let mut texts = effect_texts(rules, effects, Source::Quality(pick), &[]);
    if let Some(quality) = quality {
        texts.extend(way_texts(rules, quality));
        let powers = quality.way.iter().map(|way| way_powers(rules, way));
        let powers = powers.filter(|powers| !powers.is_empty());
        texts.extend(powers.map(|powers| {
            tr!(
                "Halves the cost of one level of a power, one per 2 Magic: {list}",
                list = powers.join(", ")
            )
        }));
        texts.extend(
            quality
                .weapon
                .iter()
                .filter_map(|w| natural_weapon(rules, w)),
        );
    }
    if let Some(text) = rules.text(Category::Qualities, &pick.id) {
        let detail = match &pick.detail {
            Some(Picked::Listed(id)) => Some(id),
            _ => None,
        };
        let chosen = pick.parts.values().chain(detail).chain(&pick.choices);
        let chosen = chosen.filter_map(|option| text.choice_notes.get(option));
        // What there is to choose from.
        if pick.choices.is_empty() && quality.is_some_and(|q| q.choices.is_some()) {
            for (option, notes) in &text.choice_notes {
                let name = pick.choice_label(rules, option);
                texts.extend(notes.iter().map(|note| format!("{name}: {note}")));
            }
        }
        texts.extend(chosen.chain([&text.notes]).flatten().cloned());
    }
    texts
}

/// What a Way does besides its effects and the powers it can discount.
pub fn way_texts(rules: &Rules, quality: &Quality) -> Vec<String> {
    let Some(way) = &quality.way else {
        return Vec::new();
    };
    let mentor = quality.mentor.map(|kind| match kind {
        MentorKind::Any => tr!("Brings a mentor spirit").to_owned(),
        MentorKind::Animal => tr!("Brings an animal mentor spirit").to_owned(),
    });
    let alphaware = way
        .standard_as_alphaware
        .then(|| tr!("Standard implants cost the Essence of alphaware").to_owned());
    let metamagics = way
        .keeps_metamagics
        .then(|| tr!("Keeps the metamagics learned on the Way before it").to_owned());
    let foci = way
        .foci
        .iter()
        .map(|id| display_name(rules, Category::Gear, id));
    let qi = (!way.qi_foci.is_empty()).then(|| {
        let ability = display_name(rules, Category::AdeptPowers, IMPROVED_ABILITY);
        tr!(
            "{focus} with {power}",
            focus = display_name(rules, Category::Gear, "focus/qi"),
            power = with_choice(ability, &skills_text(rules, &way.qi_foci))
        )
    });
    let bonding = foci.chain(qi).map(|focus| {
        tr!(
            "Cost of bonding: {focus} -{karma} Karma",
            focus,
            karma = WAY_DISCOUNT
        )
    });
    let kept = alphaware.into_iter().chain(metamagics);
    mentor.into_iter().chain(kept).chain(bonding).collect()
}

/// The powers a Way can discount.
pub fn way_powers(rules: &Rules, way: &Way) -> Vec<String> {
    let power = |id: &str| display_name(rules, Category::AdeptPowers, id);
    let listed = way.powers.iter().map(|p| {
        let limits = p.limits.iter();
        let limits = limits.map(|l| tr!("{limit} limit", limit = limit_name(*l)));
        let limits = limits.collect::<Vec<_>>().join(tr!(" or "));
        with_choice(power(&p.id), &(skills_text(rules, &p.skills) + &limits))
    });
    let except: Vec<_> = way.except.iter().map(|id| power(id)).collect();
    let except =
        (!except.is_empty()).then(|| tr!("Every power but {list}", list = except.join(", ")));
    let other = way
        .other_way
        .then(|| tr!("One power from another Way's list").to_owned());
    listed.chain(except).chain(other).collect()
}

/// "Natural weapon: STR + 1P, Reach -1 (Unarmed Combat)"
fn natural_weapon(rules: &Rules, weapon: &Weapon) -> Option<String> {
    let damage = weapon.damage.as_ref()?;
    let value = match damage.plus {
        Some(DamageBase::Strength) => tr!("STR + {damage}", damage = damage.value),
        _ => damage.value.to_string(),
    };
    let attack = attack_text(&value, weapon.ap.into(), weapon.reach.into());
    let skill = display_name(rules, Category::Skills, &weapon.skill);
    Some(tr!("Natural weapon: {attack} ({skill})", attack, skill))
}

/// "5P, AP -1, Reach +1", of a natural weapon.
pub fn attack_text(damage: &str, ap: i16, reach: i16) -> String {
    let ap = (ap != 0).then(|| tr!("AP {ap}", ap));
    let reach = (reach != 0).then(|| tr!("Reach {reach}", reach = format!("{reach:+}")));
    let parts = [Some(tr!("{damage}P", damage)), ap, reach];
    parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
}

impl Character {
    /// What the mentor of the pick does for this character.
    pub fn mentor_texts(&self, rules: &Rules, pick: &QualityPick) -> Vec<String> {
        let Some(mentor) = self.mentor(rules, pick) else {
            return Vec::new();
        };
        let powers = self.mentor_gifts(rules, pick);
        mentor_texts(rules, mentor, pick, self.mentor_sides(rules, pick), &powers)
    }
}

/// The advantages of the `sides`, and the disadvantage; `powers` are those of adepts.
pub fn mentor_texts(
    rules: &Rules,
    mentor: &MentorSpirit,
    pick: &QualityPick,
    sides: &[MentorSide],
    powers: &[FreePower],
) -> Vec<String> {
    let lines = |effects: &[Effect]| {
        let source = Source::Mentor(pick);
        effect_texts(rules, effects, source, &mentor.skill_choice).join("; ")
    };
    // The one taken, or all while it is open.
    let either = |choices: &BTreeMap<String, Vec<Effect>>, title, open| match pick
        .advantage
        .as_ref()
        .and_then(|id| choices.get(id))
    {
        Some(effects) => (title, lines(effects)),
        None => {
            let all: Vec<_> = choices.values().map(|effects| lines(effects)).collect();
            (open, all.join(tr!(" or ")))
        }
    };
    let mut parts = vec![
        (tr!("Advantage"), lines(&mentor.all)),
        either(
            &mentor.all_choice,
            tr!("Advantage"),
            tr!("Advantage, one of"),
        ),
    ];
    if sides.contains(&MentorSide::Magician) {
        parts.push((tr!("As magician"), lines(&mentor.magician)));
        let (title, open) = (tr!("As magician"), tr!("As magician, one of"));
        parts.push(either(&mentor.magician_choice, title, open));
    }
    if sides.contains(&MentorSide::Adept) {
        let powers = powers.iter().map(|free| {
            let (power, amount) = free_power(rules, free);
            format!("{power} ({amount})")
        });
        let powers: Vec<_> = powers.collect();
        // The same power twice, such as Dog's two senses.
        let powers = powers.chunk_by(|a, b| a == b).map(|same| match same.len() {
            1 => same[0].clone(),
            n => format!("{n} × {}", same[0]),
        });
        parts.push((tr!("As adept"), powers.collect::<Vec<_>>().join("; ")));
    }
    parts.push((tr!("Disadvantage"), lines(&mentor.disadvantage)));
    parts.retain(|(_, text)| !text.is_empty());
    let parts = parts
        .into_iter()
        .map(|(title, text)| format!("{title}: {text}"));
    // The test once, then all that calls for it.
    let test = mentor.test.iter().map(|test| {
        let when = test.when.iter();
        let when = when.map(|id| display_name(rules, Category::Conditions, id));
        let when = when.collect::<Vec<_>>().join(" · ");
        let (title, what) = (tr!("Disadvantage"), mentor_test_text(test));
        format!("{title}, {what}: {when}")
    });
    let notes = notes(rules, Category::MentorSpirits, &mentor.id)
        .iter()
        .cloned();
    parts.chain(test).chain(notes).collect()
}

/// What the mentor does for followers of either side.
pub fn mentor_overview(rules: &Rules, id: &str) -> Vec<String> {
    let Some(mentor) = rules.mentor_spirits.iter().find(|m| m.id == id) else {
        return Vec::new();
    };
    let gifts = mentor.adept.iter();
    let gifts: Vec<_> = gifts
        .map(|gift| FreePower::new(&gift.power, gift))
        .collect();
    let sides = [MentorSide::Magician, MentorSide::Adept];
    mentor_texts(rules, mentor, &QualityPick::default(), &sides, &gifts)
}

/// A free adept power and "free, level 2".
pub fn free_power(rules: &Rules, free: &FreePower) -> (String, String) {
    let entry = free.entry;
    let attribute = entry.attribute.map(|a| attribute_name(a).to_owned());
    let choice = attribute.unwrap_or_else(|| skills_text(rules, &entry.skills));
    let names = free.powers.iter().map(|id| {
        let name = display_name(rules, Category::AdeptPowers, id);
        let mut powers = rules.adept_powers.iter();
        let chooses = powers.any(|p| p.id == **id && p.choice.is_some());
        match chooses {
            true => with_choice(name, &choice),
            false => name,
        }
    });
    let names: Vec<_> = names.collect();
    let amount = match (entry.points, entry.level) {
        (Some(points), _) => tr!("free for {points} PP", points = decimal(points)),
        (None, Some(level)) => tr!("free, level {level}", level),
        (None, None) => tr!("free").into(),
    };
    (names.join(tr!(" or ")), amount)
}

/// "Charisma + Willpower (3) test"
pub fn mentor_test_text(test: &MentorTest) -> String {
    let [a, b] = test.attributes;
    let threshold = test.threshold.map_or(String::new(), |n| format!(" ({n})"));
    tr!(
        "{a} + {b}{threshold} test",
        a = attribute_name(a),
        b = attribute_name(b),
        threshold
    )
}

/// The pick's typed choice, by name.
pub fn chosen(rules: &Rules, pick: &QualityPick) -> Option<String> {
    let name = |category: Category, id: &Option<String>| {
        let id = id.as_ref()?;
        Some(display_name(rules, category, id))
    };
    let skill = pick.skill.as_ref();
    pick.attribute
        .map(|a| attribute_name(a).to_owned())
        .or_else(|| {
            let limits = pick.limits.keys().map(|l| limit_name(*l));
            let limits = limits.collect::<Vec<_>>().join(", ");
            (!limits.is_empty()).then_some(limits)
        })
        .or_else(|| skill.map(|id| skill_label(rules, id, pick.detail.as_ref())))
        .or_else(|| {
            let knowledge = pick.knowledge.as_ref()?;
            Some(picked_name(rules, Category::KnowledgeSkills, knowledge))
        })
        .or_else(|| name(Category::SkillGroups, &pick.group))
        .or_else(|| name(Category::MatrixActions, &pick.matrix_action))
        .or_else(|| name(Category::Spirits, &pick.spirit))
        .or_else(|| pick.hand.map(|hand| capitalized(hand.name())))
        .or_else(|| {
            let names = pick.choices.iter().map(|id| pick.choice_label(rules, id));
            let names = names.collect::<Vec<_>>().join(", ");
            (!names.is_empty()).then_some(names)
        })
}

#[cfg(test)]
mod tests;
