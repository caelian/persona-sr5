//! The character as a play sheet needs it, in the terms of the app: finished values and texts,
//! nothing about how they look. This is what a layout can use; every field has its name there.

use super::archetype::archetype;
use super::drugs::{drug_notes, habit_text, taken_title};
use super::gear::{Drug, Focus, Owned, Roll, driver_rolls, own_rolls};
use super::matrix::{Devices, Matrix};
use super::profile::{Home, Identity, Reputation};
use super::rule_cards::RuleCards;
use super::spirits::Spirits;
use super::*;
use persona_sr5_core::character::{
    BasePart, Defending, DefenseWay, Formula as CharacterFormula, Unarmed,
};
use persona_sr5_core::rules::{
    ComplexForm as MatrixForm, SkillLimit, SpellAttack, SpellDuration, SpellType,
    Sprite as CharacterSprite, Test as CharacterTest,
};
use std::collections::BTreeSet;

#[derive(Debug, Serialize)]
pub(super) struct Sheet {
    name: String,
    metatype: String,
    /// "Magician", "Technomancer"
    kind: Option<String>,
    /// What kind of runner it is, a guess: "samurai", "infiltrator", "face", "decker", "rigger",
    /// "mage", "shaman", "adept" or "technomancer".
    archetype: &'static str,
    /// The values as they are now; for a drake those of their metahuman form.
    form: Form,
    dracoform: Option<Dracoform>,
    weapons: Vec<Weapon>,
    /// By category, only the trained ones.
    skills: Vec<Group<Skill>>,
    /// The others the character can roll, by defaulting, also without any dice left.
    untrained: Vec<Group<Skill>>,
    /// Knowledge and languages.
    knowledge: Vec<Group<Knowledge>>,
    tradition: Option<Tradition>,
    spirits: Option<Spirits>,
    mentors: Vec<Listed>,
    spells: Vec<Group<SpellFormula>>,
    preparations: Vec<Group<SpellFormula>>,
    /// What the codes of the spells and preparations mean, by column.
    spell_codes: Vec<Line>,
    /// What to consider for the spells and preparations: by category, for all of them first.
    spell_rules: Vec<Group<Listed>>,
    /// Of these the ones for spells of all categories: what their types and ranges mean.
    casting_terms: Option<Listed>,
    rituals: Vec<Formula>,
    /// What their keywords mean.
    ritual_rules: Vec<Listed>,
    enchantments: Vec<Listed>,
    /// What each initiate grade gave.
    initiations: Vec<Listed>,
    powers: Vec<Power>,
    enhancements: Vec<Listed>,
    groups: Vec<Listed>,
    complex_forms: Vec<ComplexForm>,
    /// What their codes mean, by column.
    form_codes: Vec<Line>,
    sprites: Vec<Sprite>,
    resonance_actions: Vec<Action>,
    /// `None` without a persona.
    matrix: Option<Matrix>,
    devices: Devices,
    positive_qualities: Vec<Quality>,
    negative_qualities: Vec<Quality>,
    armor: Vec<Armor>,
    implants: Vec<Implant>,
    vehicles: Vec<Vehicle>,
    /// What has no place of its own, by category.
    gear: Vec<Group<Item>>,
    /// The same again, by what it takes at the table: foci, also those in weapons, drugs, what is
    /// used up, and the rest below broad headings. Identities are not in it.
    foci: Vec<Focus>,
    drugs: Vec<Drug>,
    supplies: Vec<Owned>,
    equipment: Vec<Group<Owned>>,
    lifestyles: Vec<Lifestyle>,
    /// What else has to be paid.
    upkeep: Vec<Line>,
    nuyen_left: String,
    karma_left: i64,
    /// All that was earned, once in play.
    career_karma: Option<i64>,
    contacts: Vec<Contact>,
    reputation: Reputation,
    /// The real SINs, then the fake ones with their licenses.
    identities: Vec<Identity>,
    /// The lifestyles again with what they are like, and what else costs nuyen a month.
    homes: Vec<Home>,
    expenses: Vec<Line>,
    rules: RuleCards,
}

#[derive(Debug, Serialize)]
pub(super) struct Line {
    pub(super) label: String,
    pub(super) value: String,
}

#[derive(Debug, Serialize)]
pub(super) struct Group<T> {
    title: String,
    entries: Vec<T>,
}

/// A name with its page and what there is to say about it.
#[derive(Debug, Serialize)]
pub(super) struct Listed {
    pub(super) name: String,
    /// "SR5 p. 283"
    source: Option<String>,
    remarks: Vec<String>,
}

#[derive(Debug, PartialEq, Serialize)]
pub(super) struct Dice {
    pub(super) total: i32,
    /// What changes them only sometimes.
    pub(super) remarks: Vec<String>,
}

#[derive(Debug, PartialEq, Serialize)]
pub(super) struct Test {
    pub(super) label: String,
    pub(super) dice: Dice,
    /// What the dice are made of: "REA + INT + 2".
    pub(super) made: String,
    pub(super) limit: Option<u8>,
}

/// A way to move.
#[derive(Debug, Serialize)]
struct Movement {
    label: String,
    /// In meters: "12 / 24".
    rate: String,
    /// Meters per hit.
    hit: u8,
}

/// What changes with the form of a drake.
#[derive(Debug, Serialize)]
struct Form {
    attributes: Vec<AttributeValue>,
    /// Edge, and Magic or Resonance.
    special_attributes: Vec<AttributeValue>,
    essence: String,
    initiative: String,
    /// Only with Magic.
    astral_initiative: Option<String>,
    armor: String,
    /// Defense, the resistances, Drain.
    combat_tests: Vec<Test>,
    /// The Defense test for a price in Initiative.
    defenses: Vec<Test>,
    /// Against spells that are resisted, and the dice of Counterspelling to share out, if any.
    spell_defense: Vec<Test>,
    counterspelling: i32,
    /// Composure, Memory and the like.
    attribute_tests: Vec<Test>,
    /// Reach and the like.
    combat_values: Vec<Line>,
    limits: Vec<Line>,
    /// In meters.
    walk: String,
    /// Meters per hit.
    sprint: u8,
    run: String,
    movement: Vec<Movement>,
    /// In kg.
    lift: String,
    carry: String,
    physical_monitor: Vec<MonitorBox>,
    overflow: u8,
    stun_monitor: Vec<MonitorBox>,
    /// Boxes of either monitor whose wound modifiers are ignored, as the player likes.
    compensators: u8,
    wound_modifier: String,
    edge: u8,
    /// What changes dice in ways no single value shows.
    situational: Vec<String>,
}

#[derive(Debug, Serialize)]
struct AttributeValue {
    /// "Agility"
    name: String,
    /// "AGI"
    short: String,
    natural: u8,
    value: u8,
}

#[derive(Debug, Serialize)]
struct MonitorBox {
    /// Without a wound modifier.
    ignored: bool,
    /// The dice lost from this box on, where it changes.
    modifier: Option<String>,
}

#[derive(Debug, Serialize)]
struct Dracoform {
    form: Form,
    powers: Vec<String>,
    /// Shifting and the attacks.
    moves: Vec<Line>,
}

#[derive(Debug, Serialize)]
struct Weapon {
    name: String,
    skill: Option<String>,
    /// Which way it is used where there are several.
    usage: Option<String>,
    /// Another way to fire what a vehicle or a platform carries; all but dice, accuracy and
    /// recoil compensation is as in the way before.
    control: Option<&'static str>,
    /// With values of its own nonetheless.
    differs: bool,
    dice: Option<Dice>,
    accuracy: Option<String>,
    damage: Option<String>,
    ap: i32,
    modes: Option<String>,
    recoil: Option<String>,
    ammo: Option<String>,
    range: Option<String>,
    reach: i8,
    blast: Option<String>,
    loaded: Option<String>,
    /// What the toxin in it is and does.
    toxin: Vec<String>,
    /// What else changes the limit.
    limits: Vec<String>,
    /// Concealability and modifications.
    item: Vec<String>,
    /// The vehicle, with its first way only, like the parts.
    on: Option<String>,
    parts: Option<String>,
}

#[derive(Debug, Serialize)]
struct Skill {
    /// Without the language, such as "perception".
    id: String,
    name: String,
    attribute: String,
    rating: i32,
    /// A number, or what gives it: "Acc", "Force".
    limit: String,
    /// Without Edge.
    skillsoft: bool,
    dice: Dice,
}

#[derive(Debug, Serialize)]
struct Knowledge {
    name: String,
    /// `None` for a native language.
    rating: Option<u8>,
    /// `None` for languages, which have none in print.
    limit: Option<u8>,
    dice: Option<Dice>,
}

#[derive(Debug, Serialize)]
struct Tradition {
    #[serde(flatten)]
    listed: Listed,
    /// Drain and spirits.
    lines: Vec<Line>,
}

/// A ritual, or what is the same of a spell.
#[derive(Debug, Serialize)]
struct Formula {
    name: String,
    keywords: Option<String>,
    /// Those that none of its rules is about.
    other_keywords: Option<String>,
    /// What its keywords, type and range mean, but for `Sheet::casting_terms`.
    rules: Vec<String>,
    dice: Option<Dice>,
    source: Option<String>,
}

/// The codes of a spell in words.
#[derive(Debug, Serialize)]
struct SpellWords {
    r#type: &'static str,
    /// "Line of sight (Area)"
    range: String,
    damage: Option<String>,
    duration: String,
    /// "Force - 3"
    drain: String,
}

/// A spell or preparation.
#[derive(Debug, Serialize)]
struct SpellFormula {
    #[serde(flatten)]
    formula: Formula,
    /// The codes the books print, as are the range and the duration.
    r#type: &'static str,
    range: String,
    /// "F + net hits P, AP -F"
    damage: Option<String>,
    remarks: Vec<String>,
    duration: &'static str,
    /// "F - 3"
    drain: String,
    words: SpellWords,
}

#[derive(Debug, Serialize)]
struct ComplexForm {
    #[serde(flatten)]
    listed: Listed,
    /// To thread it.
    dice: Option<Dice>,
    target: String,
    /// The code the books print, as is the Fading.
    duration: &'static str,
    /// "L - 3"
    fading: String,
}

/// A registered sprite.
#[derive(Debug, Serialize)]
struct Sprite {
    name: String,
    source: Option<String>,
    level: u8,
    tasks: u8,
    /// Attack, Sleaze, Data Processing and Firewall.
    attributes: Vec<u8>,
    initiative: String,
    /// For all its skills and powers.
    dice: u8,
    /// Boxes.
    monitor: i32,
    skills: Vec<String>,
    /// Each with its test and what it does.
    powers: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Action {
    #[serde(flatten)]
    listed: Listed,
    /// "Software + RES [Level]"
    test: String,
    dice: Option<Dice>,
    /// A number or "Level".
    limit: String,
}

#[derive(Debug, Serialize)]
struct Power {
    #[serde(flatten)]
    listed: Listed,
    /// Power Points, or how it is paid for instead.
    cost: Option<String>,
    /// Has to be used, others always work.
    activated: bool,
    bonuses: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Quality {
    #[serde(flatten)]
    listed: Listed,
    /// Comes with the metatype.
    metatype: bool,
}

#[derive(Debug, PartialEq, Serialize)]
pub(super) struct Item {
    pub(super) name: String,
    source: Option<String>,
    parts: Option<String>,
    /// The parts one by one, and what is built in.
    fitted: Vec<String>,
    /// What it can do, unless that is among the notes; not the usual things of a commlink.
    features: Vec<String>,
    /// What the toxin or drug it is or holds is and does, and what it defends with as a slave.
    pub(super) notes: Vec<String>,
    /// Of a drug that was taken, or what holds it.
    taken: Option<String>,
    /// Not worn, or switched off.
    pub(super) stowed: bool,
    bonded: bool,
    wifi_off: bool,
}

#[derive(Debug, Serialize)]
struct Armor {
    #[serde(flatten)]
    item: Item,
    armor: Option<String>,
}

#[derive(Debug, Serialize)]
struct Implant {
    #[serde(flatten)]
    item: Item,
    grade: String,
    essence: String,
    /// Those of a cyberlimb.
    attributes: Vec<Line>,
}

#[derive(Debug, Serialize)]
struct Vehicle {
    #[serde(flatten)]
    item: Item,
    quantity: u8,
    skill: String,
    dice: Option<Dice>,
    handling: String,
    speed: String,
    acceleration: u8,
    body: u8,
    armor: u8,
    soak: u8,
    pilot: u8,
    sensor: Option<u8>,
    seats: Option<u8>,
    /// Boxes of the monitor of each.
    monitor: u8,
    by_itself: Vec<String>,
    drone: bool,
    /// What the character rolls with it, and what it rolls itself.
    driver: Vec<Roll>,
    itself: Vec<Roll>,
    /// What changes these, and what is missing.
    remarks: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Lifestyle {
    name: String,
    paid: String,
    options: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Contact {
    name: String,
    connection: u8,
    loyalty: u8,
}

pub(super) fn line(label: impl Into<String>, value: impl ToString) -> Line {
    Line {
        label: label.into(),
        value: value.to_string(),
    }
}

/// `None` for an empty group.
pub(super) fn group<T>(title: impl Into<String>, entries: Vec<T>) -> Option<Group<T>> {
    let title = title.into();
    (!entries.is_empty()).then_some(Group { title, entries })
}

/// "SR5 p. 283"
fn source(rules: &Rules, category: &str, id: &str) -> Option<String> {
    page_reference(rules, category, id, |book| &book.code)
}

/// A code as the books print it (Core p.282) and what it stands for: "S = Self". One without
/// a meaning stands for itself.
type Code = &'static str;

fn code(code: Code) -> &'static str {
    code.split_once(" = ").map_or(code, |(short, _)| short)
}

fn type_code(spell: &Spell) -> Code {
    match spell.kind {
        SpellType::Physical => tr!("P = Physical spell"),
        SpellType::Mana => tr!("M = Mana spell"),
    }
}

fn range_codes(spell: &Spell) -> Vec<Code> {
    let area = tr!("(A) = Area");
    let sight = tr!("LOS = Line of sight");
    let caster = tr!("S = Self");
    match spell.range {
        SpellRange::Touch => vec![tr!("T = Touch")],
        SpellRange::LineOfSight => vec![sight],
        SpellRange::LineOfSightArea => vec![sight, area],
        SpellRange::Caster => vec![caster],
        SpellRange::CasterArea => vec![caster, area],
        SpellRange::Special => vec![tr!("Special")],
    }
}

fn duration_code(duration: SpellDuration) -> Code {
    match duration {
        SpellDuration::Instant => tr!("I = Instant"),
        SpellDuration::Sustained => tr!("S = Sustained"),
        SpellDuration::Permanent => tr!("P = Permanent"),
        SpellDuration::Special => tr!("Special"),
    }
}

fn force_code() -> Code {
    tr!("F = Force")
}

fn level_code() -> Code {
    tr!("L = Level")
}

/// "F + net hits P, AP -F"; `force` is how the Force is written.
fn damage_code(spell: &Spell, force: &str) -> Option<String> {
    let damage = spell_damage(spell, force)?;
    Some(match spell_ap(spell, force) {
        Some(_) if spell.ignores_armor => tr!("{damage}, no armor", damage),
        Some(ap) => tr!("{damage}, AP {ap}", damage, ap),
        None => damage,
    })
}

fn spell_words(spell: &Spell, drain: i8) -> SpellWords {
    let long = |code: Code| code.split_once(" = ").map_or(code, |(_, long)| long);
    let range: Vec<_> = range_codes(spell).into_iter().map(long).collect();
    SpellWords {
        r#type: long(type_code(spell)),
        range: match range[..] {
            [from, area] => format!("{from} ({area})"),
            _ => range.concat(),
        },
        damage: damage_code(spell, tr!("Force")),
        duration: duration_text(spell.duration),
        drain: level_text(tr!("Force"), drain),
    }
}

/// What the codes of a column mean, each once.
fn legend(label: &str, codes: impl Iterator<Item = Code>) -> Option<Line> {
    let used: BTreeSet<_> = codes.filter(|c| c.contains(" = ")).collect();
    let value = used.into_iter().collect::<Vec<_>>().join(", ");
    (!value.is_empty()).then(|| line(label, value))
}

fn form_codes(forms: &[&MatrixForm]) -> Vec<Line> {
    let durations = forms.iter().map(|f| duration_code(f.duration));
    let level = forms.iter().map(|_| level_code());
    let lines = [
        legend(tr!("Duration"), durations),
        legend(tr!("Fading"), level),
    ];
    lines.into_iter().flatten().collect()
}

/// Only the codes the spells use.
fn spell_codes(spells: &[&Spell]) -> Vec<Line> {
    let spells = || spells.iter().copied();
    let damage = spells().filter_map(|s| match s.damage? {
        SpellDamage::Physical => Some(tr!("P = Physical")),
        SpellDamage::Stun => Some(tr!("S = Stun")),
        SpellDamage::Special => None,
    });
    let force = spells().map(|_| force_code());
    [
        legend(tr!("Type"), spells().map(type_code)),
        legend(tr!("Range"), spells().flat_map(range_codes)),
        legend(tr!("Damage"), damage),
        legend(tr!("Duration"), spells().map(|s| duration_code(s.duration))),
        legend(tr!("Drain"), force),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn spell_rules(rules: &Rules, spells: &[&Spell]) -> Vec<Group<Listed>> {
    let categories = std::iter::once(None).chain(SpellCategory::ALL.map(Some));
    let groups = categories.filter_map(|category| {
        let title = category.map_or(tr!("All spells"), category_title);
        let entries = rules_that(rules, |rule| {
            rule.category == category && spells.iter().any(|spell| rule.applies_to(spell))
        });
        group(title, entries)
    });
    groups.collect()
}

fn rules_that(rules: &Rules, applies: impl Fn(&SpellRule) -> bool) -> Vec<Listed> {
    let applying = rules.spell_rules.iter().filter(|rule| applies(rule));
    applying
        .map(|rule| listed(rules, "spell-rules", &rule.id))
        .collect()
}

/// "Direct: Against Body if Physical ..." of the rules that apply.
fn told_rules(rules: &Rules, applies: impl Fn(&SpellRule) -> bool) -> Vec<String> {
    let applying = rules.spell_rules.iter().filter(|rule| applies(rule));
    let told = applying.map(|rule| {
        let name = rule_name(rules, rule);
        let text = notes(rules, "spell-rules", &rule.id).join("; ");
        // One of a keyword with only some ranges, beside that of the keyword alone.
        match rule.keyword.is_some() && !rule.ranges.is_empty() {
            true => format!("{name}, {}: {text}", tr!("area")),
            false => format!("{name}: {text}"),
        }
    });
    told.collect()
}

fn casting_terms(rules: &Rules, spells: &[&Spell]) -> Option<Listed> {
    let applies = |rule: &SpellRule| {
        rule.category.is_none() && spells.iter().any(|spell| rule.applies_to(spell))
    };
    let first = rules.spell_rules.iter().find(|rule| applies(rule))?;
    Some(Listed {
        name: tr!("Terms").into(),
        source: source(rules, "spell-rules", &first.id),
        remarks: told_rules(rules, applies),
    })
}

/// The keywords that no rule is about.
fn other_keywords(
    rules: &Rules,
    keywords: &[String],
    applies: impl Fn(&SpellRule) -> bool,
) -> Option<String> {
    let explained = |keyword: &String| {
        let mut rules = rules.spell_rules.iter();
        rules.any(|rule| applies(rule) && rule.explains(keyword))
    };
    let others: Vec<_> = keywords.iter().filter(|k| !explained(k)).cloned().collect();
    keyword_text(rules, &others, applies)
}

pub(super) fn listed(rules: &Rules, category: &str, id: &str) -> Listed {
    Listed {
        name: display_name(rules, category, id),
        source: source(rules, category, id),
        remarks: notes(rules, category, id).to_vec(),
    }
}

/// The mentor with what calls for its test, and what follows from that.
fn mentor(rules: &Rules, mentor: &MentorSpirit) -> Listed {
    let mut listed = listed(rules, "mentor-spirits", &mentor.id);
    if let Some(test) = &mentor.test {
        let what = mentor_test_text(test);
        let when = test.when.iter();
        let when = when.map(|id| format!("{what}: {}", display_name(rules, "conditions", id)));
        listed.remarks.extend(when);
    }
    listed
}

pub(super) fn dice(rules: &Rules, pool: &DicePool) -> Dice {
    dice_beside(rules, pool, &[])
}

/// The same without what the values beside it have already, see `Bonus::is_counted`.
pub(super) fn dice_beside(rules: &Rules, pool: &DicePool, counted: &[BonusKind]) -> Dice {
    Dice {
        total: pool.total(),
        remarks: left_out(rules, &pool.bonuses, counted),
    }
}

impl Sheet {
    pub(super) fn of(rules: &Rules, character: &Character) -> Sheet {
        let form = Form::of(rules, character);
        let magic = character.magic.as_ref();
        let formulae = |skill: &str, picks: Option<&Vec<CharacterFormula>>| {
            let picks = picks.map_or(&[][..], Vec::as_slice);
            let groups = SpellCategory::ALL.into_iter().filter_map(|category| {
                let pool = character.spell_pool(rules, skill, category);
                let entries = picks.iter().filter_map(|f| {
                    let mut spells = rules.spells.iter();
                    let spell = spells.find(|s| s.id == f.id && s.category == category)?;
                    let drain = match skill {
                        "skill/spellcasting" => character.spellcasting_drain(rules, spell),
                        _ => character.preparation_drain(spell),
                    };
                    Some(SpellFormula {
                        formula: Formula {
                            name: formula_label(rules, f),
                            keywords: keyword_text(rules, &spell.keywords, |rule| {
                                rule.applies_to(spell)
                            }),
                            other_keywords: other_keywords(rules, &spell.keywords, |rule| {
                                rule.applies_to(spell)
                            }),
                            rules: told_rules(rules, |rule| {
                                rule.category.is_some() && rule.applies_to(spell)
                            }),
                            dice: pool.as_ref().map(|pool| dice(rules, pool)),
                            source: source(rules, "spells", &f.id),
                        },
                        r#type: code(type_code(spell)),
                        range: range_codes(spell)
                            .into_iter()
                            .map(code)
                            .collect::<Vec<_>>()
                            .join(" "),
                        damage: damage_code(spell, code(force_code())),
                        remarks: notes(rules, "spells", &f.id).to_vec(),
                        duration: code(duration_code(spell.duration)),
                        drain: level_text(code(force_code()), drain),
                        words: spell_words(spell, drain),
                    })
                });
                group(category_title(category), entries.collect())
            });
            groups.collect()
        };
        let cast = magic
            .iter()
            .flat_map(|m| m.spells.iter().chain(&m.preparations));
        let cast = cast.filter_map(|f| rules.spells.iter().find(|s| s.id == f.id));
        let cast: Vec<_> = cast.collect();
        let known = character.rituals(rules);
        let performed = known
            .iter()
            .filter_map(|p| rules.rituals.iter().find(|r| r.id == p.id));
        let performed: Vec<_> = performed.collect();
        let rituals = known.iter().map(|pick| {
            let pool = character.dice_pool(rules, "skill/ritual-spellcasting", None);
            let ritual = rules.rituals.iter().find(|r| r.id == pick.id);
            Formula {
                name: ritual_label(rules, pick),
                keywords: ritual.and_then(|r| {
                    keyword_text(rules, &r.keywords, |rule| rule.applies_to_ritual(r))
                }),
                other_keywords: ritual.and_then(|r| {
                    other_keywords(rules, &r.keywords, |rule| rule.applies_to_ritual(r))
                }),
                rules: ritual.map_or(Vec::new(), |r| {
                    told_rules(rules, |rule| rule.applies_to_ritual(r))
                }),
                dice: pool.as_ref().map(|pool| dice(rules, pool)),
                source: source(rules, "rituals", &pick.id),
            }
        });
        let techniques = |category: &str, ids: Option<&Vec<String>>| {
            let ids = ids.into_iter().flatten();
            ids.map(|id| listed(rules, category, id)).collect()
        };
        let initiations = (1..)
            .zip(character.initiations())
            .map(|(grade, i): (u8, _)| {
                let metamagic = listed(rules, "metamagics", &i.metamagic);
                Listed {
                    name: format!("{grade}: {}", metamagic.name),
                    ..metamagic
                }
            });
        let forms = magic.iter().flat_map(|m| &m.complex_forms);
        let forms = forms.filter_map(|pick| {
            let mut forms = rules.complex_forms.iter();
            Some((pick, forms.find(|f| f.id == pick.id)?))
        });
        let forms: Vec<_> = forms.collect();
        let threaded: Vec<_> = forms.iter().map(|(_, form)| *form).collect();
        let forms = forms.iter().map(|(pick, form)| ComplexForm {
            listed: Listed {
                name: form_label(rules, pick),
                ..listed(rules, "complex-forms", &pick.id)
            },
            dice: character
                .threading_pool(rules, &pick.id)
                .map(|pool| dice(rules, &pool)),
            target: target_text(form.target).into(),
            duration: code(duration_code(form.duration)),
            fading: level_text(code(level_code()), form.fading),
        });
        // Their Level is the Resonance, which others don't have.
        let level = character.sprite_level(rules);
        let sprites = magic.iter().flat_map(|m| &m.sprites).filter(|_| level > 0);
        let sprites = sprites.filter_map(|pick| {
            let sprite = pick.sprite(rules)?;
            let skills = sprite.skills.iter();
            Some(Sprite {
                name: display_name(rules, "sprites", &pick.id),
                source: source(rules, "sprites", &pick.id),
                level,
                tasks: pick.tasks,
                attributes: MatrixAttribute::ALL
                    .map(|a| sprite.attribute(a, level))
                    .into(),
                initiative: initiative_text(&sprite.initiative(level)),
                dice: CharacterSprite::dice(level),
                monitor: CharacterSprite::monitor(level),
                skills: skills.map(|id| display_name(rules, "skills", id)).collect(),
                powers: sprite_power_lines(rules, sprite, level),
            })
        });
        let actions = character
            .living_persona(rules)
            .map(|_| resonance_tests(rules));
        let actions = actions.into_iter().flatten().map(|(_, id, test)| Action {
            listed: listed(rules, "resonance-actions", id),
            test: resonance_test_text(rules, test),
            dice: character
                .resonance_pool(rules, id)
                .map(|pool| dice(rules, &pool)),
            limit: test.limit.map_or(tr!("Level").into(), |limit| {
                character.limit(rules, limit).total().to_string()
            }),
        });
        let mentors = character.qualities.iter();
        let mentors = mentors.filter_map(|pick| character.mentor(rules, pick));
        let (spent, budget) = character.karma_budget(rules);
        let upkeep = upkeep(rules, character).into_iter();
        let contacts = character.contacts.iter().map(|contact| Contact {
            name: contact.name.clone(),
            connection: contact.connection,
            loyalty: contact.loyalty,
        });
        let groups = character.magical_groups().iter().map(|group| Listed {
            name: group.name.clone(),
            source: None,
            remarks: group_lines(character, group),
        });
        Sheet {
            name: match character.name.trim() {
                "" => tr!("Unnamed").into(),
                name => name.into(),
            },
            metatype: display_name(rules, "metatypes", &character.metatype),
            kind: magic.map(|m| display_name(rules, "magic-types", &m.kind)),
            archetype: archetype(rules, character),
            dracoform: dracoform(rules, character),
            weapons: weapons(rules, character),
            skills: skills(rules, character, true),
            untrained: skills(rules, character, false),
            knowledge: knowledge(rules, character),
            tradition: character.tradition(rules).map(|tradition| {
                let lines = tradition_lines(rules, tradition).into_iter();
                let lines = lines.chain(further_spirits(rules, character));
                Tradition {
                    listed: listed(rules, "traditions", &tradition.id),
                    lines: lines.map(|(label, value)| line(label, value)).collect(),
                }
            }),
            spirits: Spirits::of(rules, character),
            mentors: mentors.map(|m| mentor(rules, m)).collect(),
            spells: formulae("skill/spellcasting", magic.map(|m| &m.spells)),
            preparations: formulae("skill/alchemy", magic.map(|m| &m.preparations)),
            spell_codes: spell_codes(&cast),
            spell_rules: spell_rules(rules, &cast),
            casting_terms: casting_terms(rules, &cast),
            rituals: rituals.collect(),
            ritual_rules: rules_that(rules, |rule| {
                performed
                    .iter()
                    .any(|ritual| rule.applies_to_ritual(ritual))
            }),
            enchantments: techniques("enchantments", magic.map(|m| &m.enchantments)),
            initiations: initiations.collect(),
            powers: powers(rules, character),
            enhancements: techniques("enhancements", magic.map(|m| &m.enhancements)),
            groups: groups.collect(),
            complex_forms: forms.collect(),
            form_codes: form_codes(&threaded),
            sprites: sprites.collect(),
            resonance_actions: actions.collect(),
            matrix: Matrix::of(rules, character),
            devices: Devices::of(rules, character),
            positive_qualities: qualities(rules, character, QualityKind::Positive),
            negative_qualities: qualities(rules, character, QualityKind::Negative),
            armor: armor(rules, character),
            implants: implants(rules, character),
            vehicles: vehicles(rules, character),
            gear: other_gear(rules, character),
            foci: gear::foci(rules, character),
            drugs: gear::drugs(rules, character),
            supplies: gear::supplies(rules, character),
            equipment: gear::equipment(rules, character),
            lifestyles: lifestyles(rules, character),
            upkeep: upkeep
                .map(|(label, cost)| line(label, nuyen(cost)))
                .collect(),
            nuyen_left: signed_nuyen(nuyen_left(rules, character)),
            karma_left: budget - spent,
            career_karma: character.career.as_ref().map(|c| c.karma_earned()),
            contacts: contacts.collect(),
            reputation: Reputation::of(rules, character),
            identities: profile::identities(rules, character),
            homes: profile::homes(rules, character),
            expenses: profile::expenses(rules, character),
            rules: RuleCards::of(rules, character),
            form,
        }
    }
}

impl Form {
    fn of(rules: &Rules, character: &Character) -> Form {
        let d = character.derived(rules);
        let value = |attribute| AttributeValue {
            name: attribute_name(attribute).to_owned(),
            short: abbreviation(attribute),
            natural: character.natural(rules, attribute),
            value: character.attribute(rules, attribute),
        };
        let special = [Attribute::Edge, Attribute::Magic, Attribute::Resonance];
        let (special, attributes): (Vec<_>, Vec<_>) = NATURAL
            .into_iter()
            .chain([Attribute::Magic, Attribute::Resonance])
            .filter(|a| NATURAL.contains(a) || character.attributes.contains_key(a))
            .partition(|a| special.contains(a));
        let pool = |label: &str, pool: &DicePool| Test {
            label: label.to_owned(),
            dice: dice(rules, pool),
            made: made_of(pool, None),
            limit: None,
        };
        let combat = combat_tests(rules, character);
        let others = attribute_tests(rules, character).into_iter();
        let extras = combat_extras().into_iter().filter_map(|(label, stat)| {
            let value = character.stat_value(rules, stat).total();
            (value > 0).then(|| line(label, value))
        });
        let limits = [Limit::Physical, Limit::Mental, Limit::Social];
        let limits = limits.map(|limit| {
            let value = character.limit(rules, limit).total();
            line(limit_name(limit), value)
        });
        let other = d.unlisted_limits;
        let other = (other != 0).then(|| line(tr!("Unlisted"), format!("{other:+}")));
        let monitor = |count: u8| {
            let boxes = wound_boxes(count, &d).into_iter();
            let boxes = boxes.map(|b| MonitorBox {
                ignored: matches!(b, WoundBox::Ignored),
                modifier: match b {
                    WoundBox::Step(by) => Some(format!("-{by}")),
                    _ => None,
                },
            });
            boxes.collect()
        };
        Form {
            attributes: attributes.into_iter().map(value).collect(),
            special_attributes: special.into_iter().map(value).collect(),
            essence: character.essence(rules).to_string(),
            initiative: initiative_text(&d.initiative),
            astral_initiative: d.astral_initiative.as_ref().map(initiative_text),
            armor: armor_text(&d),
            combat_tests: combat.map(|(label, dice)| pool(&label, &dice)).collect(),
            attribute_tests: others.map(|(label, dice)| pool(&label, &dice)).collect(),
            defenses: defenses(rules, character),
            spell_defense: spell_defense(rules, character),
            counterspelling: character.spell_defense(rules),
            combat_values: extras.collect(),
            limits: limits.into_iter().chain(other).collect(),
            walk: d.walk.to_string(),
            sprint: d.sprint_per_hit,
            run: d.run.to_string(),
            movement: vec![
                Movement {
                    label: tr!("Walk / run").into(),
                    rate: format!("{} / {}", d.walk, d.run),
                    hit: d.sprint_per_hit,
                },
                Movement {
                    label: tr!("Swim").into(),
                    rate: d.swim.to_string(),
                    hit: d.swim_per_hit,
                },
            ],
            lift: d.lift.to_string(),
            carry: d.carry.to_string(),
            physical_monitor: monitor(d.physical_monitor),
            overflow: d.overflow,
            stun_monitor: monitor(d.stun_monitor),
            compensators: d.wound_boxes_shared,
            wound_modifier: wound_text(&d),
            edge: character.attribute(rules, Attribute::Edge),
            situational: left_out(rules, &character.situational_dice(rules), &[]),
        }
    }
}

/// The parts of a pool, and the dice that something else adds: "REA + INT + Blades + 2". `skill`
/// is the one whose Rating is in it.
pub(super) fn made_of(pool: &DicePool, skill: Option<&str>) -> String {
    let parts = pool.base.iter().filter_map(|(part, n)| {
        let name = match part {
            BasePart::Attribute(attribute) => abbreviation(*attribute),
            BasePart::Armor => tr!("Armor").into(),
            BasePart::DeviceRating => tr!("Device Rating").into(),
            BasePart::Matrix(attribute) => matrix_attribute_name(*attribute).into(),
            BasePart::Rating | BasePart::Skillsoft => skill?.to_owned(),
            _ => return None,
        };
        Some((name, *n))
    });
    let (names, dice): (Vec<_>, Vec<i32>) = parts.unzip();
    let text = names.join(" + ");
    match pool.total() - dice.into_iter().sum::<i32>() {
        0 => text,
        less @ ..0 => format!("{text} - {}", -less),
        more => format!("{text} + {more}"),
    }
}

/// The ways to defend for a price in Initiative, a Parry with all the weapons it is the same for.
fn defenses(rules: &Rules, character: &Character) -> Vec<Test> {
    let mut all: Vec<(Test, u8, Vec<String>)> = Vec::new();
    for Defending { way, pool, limit } in character.ways_to_defend(rules) {
        let skill = way.skill();
        let skill = skill.map(|(id, detail)| skill_label(rules, id, detail));
        let test = Test {
            label: match way {
                DefenseWay::Dodge => tr!("Dodge").into(),
                DefenseWay::Block => tr!("Block").into(),
                DefenseWay::Parry { .. } => tr!("Parry").into(),
                DefenseWay::Full => tr!("Full Defense").into(),
            },
            dice: dice(rules, &pool),
            made: made_of(&pool, skill.as_deref()),
            limit,
        };
        let weapon = match way {
            DefenseWay::Parry { weapon, .. } => Some(item_name(rules, weapon)),
            DefenseWay::Block => Some(tr!("empty hands").into()),
            _ => None,
        };
        match all.iter_mut().find(|(other, ..)| *other == test) {
            Some((.., weapons)) => weapons.extend(weapon.filter(|w| !weapons.contains(w))),
            None => all.push((test, way.price(), weapon.into_iter().collect())),
        }
    }
    let told = all.into_iter().map(|(mut test, price, weapons)| {
        let weapons = weapons.join(", ");
        let told = match (test.limit, weapons.as_str()) {
            (None, _) => tr!(
                "-{price} Initiative Score, for the whole Combat Turn",
                price
            ),
            (_, "") => tr!("-{price} Initiative Score, for one melee attack", price),
            _ => tr!(
                "-{price} Initiative Score, for one melee attack, with {weapons}",
                price,
                weapons
            ),
        };
        test.dice.remarks.insert(0, told);
        test
    });
    told.collect()
}

/// What resists the spells that need no Defense test.
fn spell_defense(rules: &Rules, character: &Character) -> Vec<Test> {
    let tests = SpellAttack::ALL.map(CharacterTest::Spell).into_iter();
    let tests = tests.map(|test| {
        let pool = character.test_pool(rules, test);
        let attributes = pool.base.iter().filter_map(|(part, _)| match part {
            BasePart::Attribute(attribute) => Some(abbreviation(*attribute)),
            _ => None,
        });
        Test {
            label: test_name(test).to_owned(),
            dice: dice(rules, &pool),
            made: attributes.collect::<Vec<_>>().join(" + "),
            limit: None,
        }
    });
    tests.collect()
}

/// The character again, as it is while shifted.
fn dracoform(rules: &Rules, character: &Character) -> Option<Dracoform> {
    let (pick, drake) = character.drake(rules)?;
    // Its values assume valid references.
    if !character.check(rules).is_empty() {
        return None;
    }
    let form = character.dracoform(rules)?;
    let element = drake_element(rules, pick, drake);
    let moves =
        std::iter::once(shift_text(rules, &form)).chain(drake_moves(rules, &form, &element));
    let powers = form.drake_powers(rules).into_iter();
    let powers = powers.map(|(power, times)| {
        let name = display_name(rules, "drake-powers", &power.id);
        times_text(name, times.into())
    });
    Some(Dracoform {
        powers: powers.collect(),
        moves: moves.map(|(label, value)| line(label, value)).collect(),
        form: Form::of(rules, &form),
    })
}

impl Weapon {
    /// Without what is about the item, not a way to use it.
    fn of(rules: &Rules, name: String, way: WeaponWay) -> Weapon {
        let filled = |text: String| (!text.is_empty()).then_some(text);
        Weapon {
            name,
            skill: Some(way.skill),
            usage: way.usage,
            control: control_title(way.control),
            differs: way.differs,
            dice: way.pool.map(|pool| dice_beside(rules, &pool, way.counted)),
            accuracy: way.accuracy,
            damage: way.damage,
            ap: way.ap,
            modes: filled(way.modes),
            recoil: way.recoil,
            ammo: filled(way.ammo),
            range: way.range,
            reach: way.reach,
            blast: way.blast,
            loaded: way.loaded,
            toxin: way.toxin,
            limits: way.limits,
            item: Vec::new(),
            on: None,
            parts: None,
        }
    }
}

fn weapons(rules: &Rules, character: &Character) -> Vec<Weapon> {
    let picks = character.weapons(rules);
    let ways = picks.flat_map(|(pick, gear, host)| {
        let carrier = character.carrier(rules, pick, host);
        let on = carrier.filter(|v| !std::ptr::eq(*v, pick));
        let platforms = pick.with.iter();
        let platforms = platforms.flat_map(|p| autopilot_texts(rules, character, p));
        let mut platforms: Vec<_> = platforms.collect();
        let ways = weapon_ways(rules, character, pick, gear, host).enumerate();
        ways.map(move |(i, way)| {
            let mut weapon = Weapon::of(rules, item_name(rules, pick), way);
            // The rest goes with the first way.
            weapon.limits.append(&mut platforms);
            if i == 0 {
                weapon.item.extend(concealability_text(rules, pick));
                weapon.item.extend(modifications_text(pick));
                weapon.item.extend(slave_note(rules, character, pick));
                weapon.on = on.map(|v| gear_label(rules, v));
                weapon.parts = parts_text(rules, pick);
            }
            weapon
        })
    });
    let itemless = itemless_ways(rules, character);
    let itemless = itemless.map(|(name, way)| Weapon::of(rules, name, way));
    let unarmed = character.unarmed(rules).into_iter();
    let unarmed = unarmed.map(|attack| Weapon {
        name: tr!("Unarmed").into(),
        skill: None,
        usage: attack.limb.as_deref().map(capitalized),
        control: None,
        differs: false,
        dice: attack
            .pool
            .as_ref()
            .map(|pool| dice_beside(rules, pool, Unarmed::COUNTED)),
        accuracy: Some(tr!("Physical limit").into()),
        damage: Some(unarmed_damage(&attack)),
        ap: attack.ap,
        modes: None,
        recoil: None,
        ammo: None,
        range: None,
        reach: 0,
        blast: None,
        loaded: None,
        toxin: Vec::new(),
        limits: Vec::new(),
        item: Vec::new(),
        on: None,
        parts: None,
    });
    ways.chain(itemless).chain(unarmed).collect()
}

pub(super) fn times_text(name: String, times: u32) -> String {
    match times {
        1 => name,
        n => format!("{name} × {n}"),
    }
}

/// "Fake SIN 4: Jane Doe × 2"
fn item_name(rules: &Rules, pick: &GearPick) -> String {
    times_text(item_label(rules, pick), pick.amount(rules))
}

/// The same without the amount.
pub(super) fn item_label(rules: &Rules, pick: &GearPick) -> String {
    let source = Source::Gear {
        pick,
        host: None,
        device: true,
    };
    let mut name = source_label(rules, source);
    // That of an exotic weapon is with the skill.
    if let Some(detail) = gear_detail(rules, pick).filter(|_| pick.names_detail(rules)) {
        name += &format!(": {detail}");
    }
    name
}

/// "Smartgun", "Gas-Vent 2 (…)"
fn part_texts(rules: &Rules, parts: &[GearPick]) -> Vec<String> {
    let parts = parts.iter().map(|part| {
        let inner = part_texts(rules, &part.with).join(", ");
        match inner.is_empty() {
            true => item_name(rules, part),
            false => format!("{} ({inner})", item_name(rules, part)),
        }
    });
    parts.collect()
}

fn parts_text(rules: &Rules, pick: &GearPick) -> Option<String> {
    let parts = part_texts(rules, &pick.with).join(", ");
    (!parts.is_empty()).then_some(parts)
}

fn fitted(rules: &Rules, pick: &GearPick) -> Vec<String> {
    let mut all = part_texts(rules, &pick.with);
    all.extend(pick.built_in(rules).map(|part| {
        let name = display_name(rules, "gear", part.id);
        let rating = part.rating.map(|n| format!(" {n}")).unwrap_or_default();
        tr!("{part}, built in", part = name + &rating)
    }));
    all
}

fn features(rules: &Rules, pick: &GearPick) -> Vec<String> {
    let told = |g: &&Gear| !g.runs_persona() && !g.is_substance() && g.addiction.is_none();
    let gear = pick.gear(rules).filter(told);
    let features = gear.map_or(&[][..], |g| &g.features);
    feature_names(rules, features).collect()
}

fn skill_categories() -> [SkillCategory; 7] {
    [
        SkillCategory::Combat,
        SkillCategory::Physical,
        SkillCategory::Social,
        SkillCategory::Magical,
        SkillCategory::Resonance,
        SkillCategory::Technical,
        SkillCategory::Vehicle,
    ]
}

fn skills(rules: &Rules, character: &Character, trained: bool) -> Vec<Group<Skill>> {
    let pools: Vec<_> = skill_pools(rules, character)
        .filter(|s| s.trained == trained)
        .collect();
    let groups = skill_categories().into_iter().filter_map(|category| {
        let of = pools.iter().filter(|s| s.skill.category == category);
        let mut entries: Vec<_> = of
            .map(|s| {
                let soft = s.pool.skillsoft();
                let rating = character.skill_rating(rules, &s.skill.id, s.detail.as_ref());
                Skill {
                    id: s.skill.id.trim_start_matches("skill/").into(),
                    name: s.name.clone(),
                    attribute: abbreviation(s.skill.attribute),
                    rating: soft.unwrap_or(rating.into()),
                    limit: skill_limit(rules, character, s.skill.limit),
                    skillsoft: soft.is_some(),
                    dice: dice(rules, &s.pool),
                }
            })
            .collect();
        entries.sort_by_cached_key(|s| sort_key(&s.name));
        group(skill_category_name(category), entries)
    });
    groups.collect()
}

pub(super) fn skill_limit(rules: &Rules, character: &Character, limit: SkillLimit) -> String {
    let own = |limit| character.limit(rules, limit).total();
    match limit {
        SkillLimit::Own(limit) => own(limit).to_string(),
        SkillLimit::Astral => own(Limit::Mental).max(own(Limit::Social)).to_string(),
        SkillLimit::Force => tr!("Force").into(),
        SkillLimit::Level => tr!("Level").into(),
        SkillLimit::Matrix => tr!("Matrix").into(),
        SkillLimit::Accuracy => tr!("Acc").into(),
        SkillLimit::Handling => tr!("Handl").into(),
    }
}

fn knowledge(rules: &Rules, character: &Character) -> Vec<Group<Knowledge>> {
    let mental = character.limit(rules, Limit::Mental).total();
    let dice = |pool: Option<DicePool>| pool.map(|pool| dice(rules, &pool));
    let kinds = KINDS.into_iter().filter_map(|kind| {
        let shown = character.knowledge.iter().filter(|k| k.kind == kind);
        let mut shown: Vec<_> = shown.collect();
        shown.sort_by_cached_key(|k| sort_key(&skill_name(rules, k)));
        let shown = shown.into_iter().map(|k| Knowledge {
            name: skill_name(rules, k),
            rating: k.rating,
            limit: (kind != KnowledgeKind::Language).then_some(mental),
            dice: dice(character.knowledge_pool(rules, k)),
        });
        group(knowledge_kind_name(kind), shown.collect())
    });
    let softs = character.skillsoft_knowledge(rules).into_iter();
    let softs = softs.map(|soft| {
        let skill = soft.skill.as_ref();
        let name = skill.map(|id| skill_label(rules, id, soft.detail.as_ref()));
        Knowledge {
            name: name.or(gear_detail(rules, soft)).unwrap_or_default(),
            rating: soft.rating,
            limit: soft
                .gear(rules)
                .is_some_and(|g| g.choice != Some(GearChoice::Language))
                .then_some(mental),
            dice: dice(character.knowledge_soft_pool(rules, soft)),
        }
    });
    kinds
        .chain(group(tr!("Skillsofts"), softs.collect()))
        .collect()
}

fn powers(rules: &Rules, character: &Character) -> Vec<Power> {
    let powers = character.active_powers(rules);
    let powers = powers.iter().map(|active| {
        let pick = active.pick;
        let effects = pick.power(rules).map_or(&[][..], |p| &p.effects).iter();
        let bonuses = effects.filter_map(|e| SourceBonus::of(e, Source::Power(*active)));
        let bonuses = bonuses.map(|b| {
            let (to, by) = bonus_text(rules, &b);
            format!("{by} {to}").trim_start().to_owned()
        });
        Power {
            listed: Listed {
                name: source_label(rules, Source::Power(*active)),
                ..listed(rules, "adept-powers", &pick.id)
            },
            cost: match (active.focus, pick.mentor) {
                (Some(_), _) => Some(tr!("Focus").into()),
                (None, true) => Some(tr!("Free").into()),
                _ => power_cost(rules, pick).map(decimal),
            },
            activated: pick.power(rules).is_some_and(|p| p.activated),
            bonuses: bonuses.collect(),
        }
    });
    powers.collect()
}

/// The choices made for each come before its rules.
fn qualities(rules: &Rules, character: &Character, kind: QualityKind) -> Vec<Quality> {
    let picked = character.qualities.iter().map(|pick| {
        let habit = character.addiction(rules, pick);
        let parts = pick.parts.values();
        let parts = parts.map(|option| choice_name(rules, "qualities", &pick.id, option));
        let parts = parts.collect::<Vec<_>>().join(", ");
        // The name says what an addiction is to.
        let detail = pick.detail.iter().filter(|_| habit.is_none());
        let skill = pick.skill.iter().map(|s| display_name(rules, "skills", s));
        let choices = (!parts.is_empty()).then_some(parts).into_iter();
        let detail = detail.map(|d| detail_name(rules, ("qualities", &pick.id), d));
        let choices = choices.chain(detail).chain(skill);
        let choices = choices.chain(
            pick.knowledge
                .iter()
                .map(|name| picked_name(rules, "knowledge-skills", name)),
        );
        let choices = choices
            .chain(habit.as_ref().and_then(habit_text))
            .collect::<Vec<_>>();
        let label = source_label(rules, Source::Quality(pick));
        (pick.id.as_str(), label, false, choices)
    });
    let granted = character.granted_qualities(rules).into_iter().map(|g| {
        let metatype = matches!(
            g.by,
            Source::Granted {
                category: "metatypes",
                ..
            }
        );
        let by = (!metatype).then(|| tr!("From {source}", source = source_label(rules, g.by)));
        let name = display_name(rules, "qualities", g.id);
        let detail = g.detail.map(|d| choice_name(rules, "qualities", g.id, d));
        (g.id, name, metatype, detail.into_iter().chain(by).collect())
    });
    let is_kind = |id: &str| rules.qualities.iter().any(|q| q.id == id && q.kind == kind);
    let all = picked.chain(granted).filter(|(id, ..)| is_kind(id));
    let all = all.map(|(id, name, metatype, mut remarks)| {
        let known = listed(rules, "qualities", id);
        remarks.extend(known.remarks);
        Quality {
            listed: Listed {
                name,
                source: known.source,
                remarks,
            },
            metatype,
        }
    });
    all.collect()
}

pub(super) fn item(rules: &Rules, character: &Character, pick: &GearPick) -> Item {
    Item {
        name: item_name(rules, pick),
        source: source(rules, "gear", &pick.id),
        parts: parts_text(rules, pick),
        fitted: fitted(rules, pick),
        features: features(rules, pick),
        notes: toxin_notes(rules, character, pick)
            .into_iter()
            .chain(drug_notes(rules, character, pick))
            .chain(slave_note(rules, character, pick))
            .collect(),
        taken: taken_title(rules, pick),
        stowed: pick.stowed,
        bonded: pick.bonded,
        wifi_off: pick.offline,
    }
}

/// Vehicles have it with what else they do by themselves.
fn slave_note(rules: &Rules, character: &Character, pick: &GearPick) -> Option<String> {
    let master = character.master(rules, pick)?.gear(rules)?;
    let defense = character.device_defense(rules, pick)?;
    let texts = defense_texts(&defense, Some(master)).join(" · ");
    let shown = pick.vehicle(rules).is_none();
    shown.then(|| format!("{}: {texts}", slave_text(master_title(master))))
}

pub(super) fn known_gear<'a>(
    rules: &'a Rules,
    character: &'a Character,
) -> impl Iterator<Item = (&'a GearPick, &'a Gear)> {
    let picks = character.gear.iter();
    picks.filter_map(|pick| Some((pick, pick.gear(rules)?)))
}

/// By name, what is not worn at the end.
fn worn_first(item: &Item) -> (bool, String) {
    (item.stowed, sort_key(&item.name))
}

pub(super) fn is_armor(gear: &Gear) -> bool {
    GearArea::of(gear.category) == GearArea::Armor
}

fn armor(rules: &Rules, character: &Character) -> Vec<Armor> {
    let worn = known_gear(rules, character).filter(|(_, g)| is_armor(g));
    let worn = worn.map(|(pick, gear)| Armor {
        item: item(rules, character, pick),
        armor: match (gear.armor, gear.armor_bonus) {
            (Some(n), _) => Some(n.to_string()),
            (None, bonus) => bonus.map(|n| format!("+{n}")),
        },
    });
    let mut worn: Vec<_> = worn.collect();
    worn.sort_by_cached_key(|armor| worn_first(&armor.item));
    worn
}

fn implants(rules: &Rules, character: &Character) -> Vec<Implant> {
    let implants = known_gear(rules, character).filter(|(_, g)| g.is_implant());
    let implants = implants.map(|(pick, _)| {
        let limb = LIMB_ATTRIBUTES.into_iter().filter_map(|attribute| {
            let value = pick.limb_attribute(rules, attribute)?;
            Some(line(attribute_name(attribute), value))
        });
        Implant {
            item: item(rules, character, pick),
            grade: grade_title(pick.grade),
            essence: character.essence_cost(rules, pick).to_string(),
            attributes: limb.collect(),
        }
    });
    let mut implants: Vec<_> = implants.collect();
    implants.sort_by_cached_key(|implant| worn_first(&implant.item));
    implants
}

fn vehicles(rules: &Rules, character: &Character) -> Vec<Vehicle> {
    let vehicles = character.vehicles(rules).map(|(pick, vehicle)| {
        let pool = character.vehicle_pool(rules, pick);
        let (driver, mut remarks) = driver_rolls(rules, character, pick);
        let (itself, more) = own_rolls(rules, character, pick);
        remarks.extend(more);
        Vehicle {
            item: item(rules, character, pick),
            quantity: pick.quantity,
            skill: display_name(rules, "skills", &vehicle.skill),
            dice: pool.map(|pool| dice(rules, &pool)),
            handling: road_text(vehicle.handling),
            speed: road_text(vehicle.speed),
            acceleration: vehicle.acceleration,
            body: vehicle.body,
            armor: vehicle.armor,
            soak: vehicle.soak(),
            pilot: vehicle.pilot,
            sensor: pick.sensor(rules),
            seats: vehicle.seats,
            monitor: vehicle.monitor(),
            by_itself: autopilot_texts(rules, character, pick),
            drone: vehicle.is_drone(),
            driver,
            itself,
            remarks,
        }
    });
    let mut vehicles: Vec<_> = vehicles.collect();
    vehicles.sort_by_cached_key(|v| (v.drone, sort_key(&v.item.name)));
    vehicles
}

fn other_gear(rules: &Rules, character: &Character) -> Vec<Group<Item>> {
    let elsewhere =
        |g: &Gear| is_armor(g) || g.is_implant() || g.vehicle.is_some() || !g.weapons.is_empty();
    let others = known_gear(rules, character).filter(|(_, g)| !elsewhere(g));
    let mut others: Vec<_> = others.collect();
    others.sort_by_key(|(_, g)| g.category as usize);
    let groups = others.chunk_by(|(_, a), (_, b)| a.category == b.category);
    let groups = groups.filter_map(|items| {
        let entries = items.iter().map(|(pick, _)| item(rules, character, pick));
        group(items[0].1.category.title(), entries.collect())
    });
    groups.collect()
}

fn lifestyles(rules: &Rules, character: &Character) -> Vec<Lifestyle> {
    let costs = character.lifestyle_costs(rules);
    let homes = character
        .lifestyles
        .iter()
        .zip(&costs)
        .map(|(pick, cost)| Lifestyle {
            name: lifestyle_label(rules, pick),
            paid: paid_text(pick, cost),
            options: profile::home_options(rules, pick),
        });
    homes.collect()
}
