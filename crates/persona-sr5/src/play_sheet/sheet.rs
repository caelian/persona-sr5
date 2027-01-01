//! The character as a play sheet needs it, in the terms of the app: finished values and texts,
//! nothing about how they look. This is what a layout can use; every field has its name there.

use super::drugs::{drug_notes, habit_text, taken_title};
use super::gear::{Drug, Focus, Owned, Roll, driver_rolls, own_rolls};
use super::matrix::{Devices, Matrix};
use super::profile::{Home, Identity, Reputation};
use super::rule_cards::RuleCards;
use super::spirits::Spirits;
use super::sprites::Sprites;
use super::*;
use persona_sr5_core::character::{
    BasePart, Defending, DefenseWay, Formula as CharacterFormula, SimMode, Unarmed,
};
use persona_sr5_core::rules::{
    Metamagic, SkillLimit, SpellAttack, Sprite as CharacterSprite, Test as CharacterTest,
};

#[derive(Debug, Serialize)]
pub(super) struct Sheet {
    name: String,
    metatype: String,
    /// "Magician", "Technomancer"
    kind: Option<String>,
    /// The values as they are now; for a drake those of their metahuman form.
    form: Form,
    dracoform: Option<Dracoform>,
    weapons: Vec<Weapon>,
    /// By category, only the trained ones.
    skills: Vec<Group<Skill>>,
    /// The others the character can roll, by defaulting, also without any dice left.
    untrained: Vec<Group<Skill>>,
    limb_tests: Vec<LimbValues>,
    /// Languages, then other knowledge.
    knowledge: Vec<Group<Knowledge>>,
    tradition: Option<Tradition>,
    spirits: Option<Spirits>,
    mentors: Vec<Listed>,
    spells: Vec<Group<SpellFormula>>,
    preparations: Vec<Group<SpellFormula>>,
    /// What to consider for spells of all categories: what their types and ranges mean.
    casting_terms: Option<Listed>,
    rituals: Vec<Formula>,
    enchantments: Vec<Listed>,
    /// What each initiate grade gave.
    initiations: Vec<Listed>,
    /// What each grade of submersion gave.
    submersions: Vec<Listed>,
    powers: Vec<Power>,
    enhancements: Vec<Listed>,
    groups: Vec<Listed>,
    /// Attack, Sleaze, Data Processing and Firewall of the living persona.
    living_persona: Option<Vec<u8>>,
    complex_forms: Vec<ComplexForm>,
    /// What can be compiled.
    compiling: Option<Sprites>,
    /// The registered ones.
    sprites: Vec<Sprite>,
    /// But for those with their dice in `compiling`.
    resonance_actions: Vec<Action>,
    /// `None` without a persona.
    matrix: Option<Matrix>,
    devices: Devices,
    positive_qualities: Vec<Quality>,
    negative_qualities: Vec<Quality>,
    armor: Vec<Armor>,
    implants: Vec<Implant>,
    vehicles: Vec<Vehicle>,
    /// What has no place of its own, by what it takes at the table: foci, also those in weapons,
    /// drugs, what is used up, and the rest below broad headings. Identities are not in it.
    foci: Vec<Focus>,
    drugs: Vec<Drug>,
    supplies: Vec<Owned>,
    equipment: Vec<Group<Owned>>,
    nuyen_left: String,
    /// What is left of each other currency.
    currencies: Vec<Line>,
    karma_left: i64,
    /// All that was earned, once in play.
    career_karma: Option<i64>,
    contacts: Vec<Contact>,
    /// As data URLs: a JPEG, and what shows of it.
    portrait: Option<String>,
    looks: Vec<Line>,
    /// Their paragraphs.
    description: Vec<String>,
    background: Vec<String>,
    reputation: Reputation,
    /// The real SINs, then the fake ones with their licenses.
    identities: Vec<Identity>,
    /// The lifestyles with what they are like, and what else costs nuyen a month.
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
    /// Over a direct connection, only with a control rig.
    jumped_in: Option<String>,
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
    /// A grenade or rocket, of which some may be gone.
    used_up: bool,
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
    /// The keywords that none of its rules is about.
    other_keywords: Option<String>,
    /// What its keywords, type and range mean, but for `Sheet::casting_terms`.
    rules: Vec<String>,
    dice: Option<Dice>,
    source: Option<String>,
}

/// A spell or preparation.
#[derive(Debug, Serialize)]
struct SpellFormula {
    #[serde(flatten)]
    formula: Formula,
    remarks: Vec<String>,
    r#type: &'static str,
    /// "Line of sight (Area)"
    range: &'static str,
    /// "Force + net hits P, AP -Force"
    damage: Option<String>,
    duration: String,
    /// "Force - 3"
    drain: String,
}

#[derive(Debug, Serialize)]
struct ComplexForm {
    #[serde(flatten)]
    listed: Listed,
    /// To thread it.
    dice: Option<Dice>,
    target: String,
    duration: String,
    /// "Level - 3"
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

/// Strength and Agility for tests with cyberlimbs, and what they change about the dice: "+3".
#[derive(Debug, PartialEq, Serialize)]
struct LimbValues {
    name: String,
    strength: i32,
    strength_dice: String,
    agility: i32,
    agility_dice: String,
}

#[derive(Debug, Serialize)]
struct Vehicle {
    #[serde(flatten)]
    item: Item,
    quantity: u8,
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
    drone: bool,
    /// What the character rolls with it, and what it rolls itself.
    driver: Vec<Roll>,
    itself: Vec<Roll>,
    /// What changes these, and what is missing.
    remarks: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Contact {
    /// What they are called, or else what they are.
    name: String,
    /// What they are, unless that is the name.
    role: Option<String>,
    /// What they mostly do, what ties them to the character, how to pay them and who owes whom.
    ties: Vec<String>,
    /// Its Connection is a dice bonus.
    organization: bool,
    connection: u8,
    loyalty: u8,
    notes: Vec<String>,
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
fn source(rules: &Rules, category: Category, id: &str) -> Option<String> {
    page_reference(rules, category, id, |book| &book.code)
}

fn range(range: SpellRange) -> &'static str {
    match range {
        SpellRange::Touch => tr!("Touch"),
        SpellRange::LineOfSight => tr!("Line of sight"),
        SpellRange::LineOfSightArea => tr!("Line of sight (Area)"),
        SpellRange::Caster => tr!("Self"),
        SpellRange::CasterArea => tr!("Self (Area)"),
        SpellRange::Special => tr!("Special"),
    }
}

/// "Force + net hits P, AP -Force"
fn damage(spell: &Spell) -> Option<String> {
    let damage = spell_damage(spell)?;
    Some(match spell_ap(spell) {
        Some(_) if spell.ignores_armor => tr!("{damage}, no armor", damage),
        Some(ap) => tr!("{damage}, AP {ap}", damage, ap),
        None => damage,
    })
}

/// "Direct: Against Body if Physical ..." of the rules that apply.
fn told_rules(rules: &Rules, applies: impl Fn(&SpellRule) -> bool) -> Vec<String> {
    let applying = rules.spell_rules.iter().filter(|rule| applies(rule));
    let told = applying.map(|rule| {
        let name = rule_name(rules, rule);
        let text = notes(rules, Category::SpellRules, &rule.id).join("; ");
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
        source: source(rules, Category::SpellRules, &first.id),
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

/// What a grade that gives the echo adds.
fn echo_texts(rules: &Rules, echo: &Metamagic) -> Vec<String> {
    let source = Source::learned(echo.category(), &echo.id, 1);
    let effects = echo.effects.iter().chain(echo.copied_effects(rules));
    let bonuses = effects.filter_map(|effect| SourceBonus::of(effect, source));
    let bonuses: Vec<_> = bonuses.collect();
    let mut texts = bonus_texts(rules, &bonuses);
    texts.extend(feature_names(rules, echo.features(rules)));
    texts
}

pub(super) fn listed(rules: &Rules, category: Category, id: &str) -> Listed {
    Listed {
        name: display_name(rules, category, id),
        source: source(rules, category, id),
        remarks: notes(rules, category, id).to_vec(),
    }
}

pub(super) fn dice(rules: &Rules, pool: &DicePool) -> Dice {
    dice_beside(rules, pool, &[])
}

/// The same without what the values beside it have already, see `Bonus::is_counted`.
pub(super) fn dice_beside(rules: &Rules, pool: &DicePool, counted: &[BonusKind]) -> Dice {
    let below = pool.below_zero();
    let mut remarks: Vec<_> = below.map(below_zero_text).into_iter().collect();
    remarks.extend(left_out(rules, &pool.bonuses, counted));
    Dice {
        total: pool.total(),
        remarks,
    }
}

impl Sheet {
    pub(super) fn name(&self) -> &str {
        &self.name
    }

    pub(super) fn of(rules: &Rules, character: &Character) -> Sheet {
        let form = Form::of(rules, character);
        let magic = character.magic.as_ref();
        let formulae = |skill: &SkillId, picks: Option<&Vec<CharacterFormula>>| {
            let picks = picks.map_or(&[][..], Vec::as_slice);
            let groups = SpellCategory::ALL.into_iter().filter_map(|category| {
                let pool = character.spell_pool(rules, skill, category);
                let entries = picks.iter().filter_map(|f| {
                    let mut spells = rules.spells.iter();
                    let spell = spells.find(|s| s.id == f.id && s.category == category)?;
                    let drain = match &**skill {
                        "skill/spellcasting" => character.spellcasting_drain(rules, spell),
                        _ => character.preparation_drain(spell),
                    };
                    Some(SpellFormula {
                        formula: Formula {
                            name: formula_label(rules, f),
                            other_keywords: other_keywords(rules, &spell.keywords, |rule| {
                                rule.applies_to(spell)
                            }),
                            rules: told_rules(rules, |rule| {
                                rule.category.is_some() && rule.applies_to(spell)
                            }),
                            dice: pool.as_ref().map(|pool| dice(rules, pool)),
                            source: source(rules, Category::Spells, &f.id),
                        },
                        remarks: notes(rules, Category::Spells, &f.id).to_vec(),
                        r#type: spell_type(spell.kind),
                        range: range(spell.range),
                        damage: damage(spell),
                        duration: duration_text(spell.duration),
                        drain: level_text(tr!("Force"), drain),
                    })
                });
                group(
                    category_title(category),
                    by_name(entries, |spell| spell.formula.name.clone()),
                )
            });
            groups.collect()
        };
        let cast = magic
            .iter()
            .flat_map(|m| m.spells.iter().chain(&m.preparations));
        let cast = cast.filter_map(|f| rules.spells.iter().find(|s| s.id == f.id));
        let cast: Vec<_> = cast.collect();
        let known = character.rituals(rules);
        let rituals = known.iter().map(|pick| {
            let pool = character.dice_pool(rules, &SkillId::new("skill/ritual-spellcasting"), None);
            let ritual = rules.rituals.iter().find(|r| r.id == pick.id);
            Formula {
                name: ritual_label(rules, pick),
                other_keywords: ritual.and_then(|r| {
                    other_keywords(rules, &r.keywords, |rule| rule.applies_to_ritual(r))
                }),
                rules: ritual.map_or(Vec::new(), |r| {
                    told_rules(rules, |rule| rule.applies_to_ritual(r))
                }),
                dice: pool.as_ref().map(|pool| dice(rules, pool)),
                source: source(rules, Category::Rituals, &pick.id),
            }
        });
        let techniques = |category: Category, ids: Option<&Vec<String>>| {
            let ids = ids.into_iter().flatten();
            by_name(ids.map(|id| listed(rules, category, id)), |one| {
                one.name.clone()
            })
        };
        let initiations = (1..)
            .zip(character.initiations())
            .map(|(grade, i): (u8, _)| {
                let mut gift = listed(rules, i.category(), &i.metamagic);
                gift.name = format!("{grade}: {}", gift.name);
                if let Some(echo) = rules.echoes.iter().find(|e| e.id == i.metamagic) {
                    gift.remarks.extend(echo_texts(rules, echo));
                }
                gift
            });
        let (submersions, initiations) = match character.submerges(rules) {
            true => (initiations.collect(), Vec::new()),
            false => (Vec::new(), initiations.collect()),
        };
        let forms = magic.iter().flat_map(|m| &m.complex_forms);
        let forms = forms.filter_map(|pick| {
            let mut forms = rules.complex_forms.iter();
            Some((pick, forms.find(|f| f.id == pick.id)?))
        });
        let forms: Vec<_> = forms.collect();
        let forms = forms.iter().map(|(pick, form)| ComplexForm {
            listed: Listed {
                name: form_label(rules, pick),
                ..listed(rules, Category::ComplexForms, &pick.id)
            },
            dice: character
                .threading_pool(rules, &pick.id)
                .map(|pool| dice(rules, &pool)),
            target: target_text(form.target).into(),
            duration: duration_text(form.duration),
            fading: level_text(tr!("Level"), form.fading),
        });
        // Their Level is the Resonance, which others don't have.
        let level = character.sprite_level(rules);
        let sprites = magic.iter().flat_map(|m| &m.sprites).filter(|_| level > 0);
        let sprites = sprites.filter_map(|pick| {
            let sprite = pick.sprite(rules)?;
            let skills = sprite.skills.iter();
            Some(Sprite {
                name: display_name(rules, Category::Sprites, &pick.id),
                source: source(rules, Category::Sprites, &pick.id),
                level,
                tasks: pick.tasks,
                attributes: MatrixAttribute::ALL
                    .map(|a| sprite.attribute(a, level))
                    .into(),
                initiative: initiative_text(&sprite.initiative(level)),
                dice: CharacterSprite::dice(level),
                monitor: CharacterSprite::monitor(level),
                skills: skills
                    .map(|id| display_name(rules, Category::Skills, id))
                    .collect(),
                powers: sprite_power_lines(rules, sprite, Some(level)),
            })
        });
        let compiling = Sprites::of(rules, character);
        let living = character.living_persona(rules);
        let actions = living.iter().flat_map(|_| resonance_tests(rules));
        let told = |action: &str| compiling.as_ref().is_some_and(|s| s.tells(action));
        let actions = actions.filter(|(_, id, _)| !told(id));
        let actions = actions.map(|(_, id, test)| Action {
            listed: listed(rules, Category::ResonanceActions, id),
            test: resonance_test_text(rules, test),
            dice: character
                .resonance_pool(rules, id)
                .map(|pool| dice(rules, &pool)),
            limit: test.limit.map_or(tr!("Level").into(), |limit| {
                character.limit(rules, limit).total().to_string()
            }),
        });
        let mentors = character.qualities.iter().filter_map(|pick| {
            let id = &character.mentor(rules, pick)?.id;
            Some(Listed {
                remarks: character.mentor_texts(rules, pick),
                ..listed(rules, Category::MentorSpirits, id)
            })
        });
        let (spent, budget) = character.karma_budget(rules);
        let contacts = character.contacts.iter().map(|contact| {
            let role = contact_role(rules, contact);
            let named = !contact.name.is_empty();
            let (name, role) = if named {
                (contact.name.clone(), role)
            } else {
                (role.unwrap_or_default(), None)
            };
            let service = contact.service.map(ContactService::name);
            let family = contact.family.then(|| tr!("Family"));
            let blackmail = contact.blackmail.then(|| tr!("Blackmail"));
            let payment = contact.payment.map(ContactPayment::name);
            let ties = [service, family, blackmail, payment].into_iter().flatten();
            let chips = (contact.chips != 0).then(|| chips_owed(contact.chips));
            Contact {
                name,
                role,
                ties: ties.map(String::from).chain(chips).collect(),
                organization: contact.organization.is_some(),
                connection: contact.connection,
                loyalty: contact.loyalty,
                notes: profile::paragraphs(&contact.notes),
            }
        });
        let groups = character.magical_groups().iter().map(|group| Listed {
            name: group.name.clone(),
            source: None,
            remarks: group_lines(rules, character, group),
        });
        Sheet {
            name: match character.name.trim() {
                "" => tr!("Unnamed").into(),
                name => name.into(),
            },
            metatype: display_name(rules, Category::Metatypes, &character.metatype),
            kind: magic.map(|m| display_name(rules, Category::MagicTypes, &m.kind)),
            dracoform: dracoform(rules, character),
            weapons: weapons(rules, character),
            skills: skills(rules, character, true),
            untrained: skills(rules, character, false),
            limb_tests: limb_values(rules, character),
            knowledge: knowledge(rules, character),
            tradition: character.tradition(rules).map(|tradition| {
                let lines = tradition_lines(rules, tradition).into_iter();
                let lines = lines.chain(further_spirits(rules, character));
                Tradition {
                    listed: listed(rules, Category::Traditions, &tradition.id),
                    lines: lines.map(|(label, value)| line(label, value)).collect(),
                }
            }),
            spirits: Spirits::of(rules, character),
            mentors: by_name(mentors, |one| one.name.clone()),
            spells: formulae(
                &SkillId::new("skill/spellcasting"),
                magic.map(|m| &m.spells),
            ),
            preparations: formulae(
                &SkillId::new("skill/alchemy"),
                magic.map(|m| &m.preparations),
            ),
            casting_terms: casting_terms(rules, &cast),
            rituals: by_name(rituals, |ritual| ritual.name.clone()),
            enchantments: techniques(Category::Enchantments, magic.map(|m| &m.enchantments)),
            initiations,
            submersions,
            powers: powers(rules, character),
            enhancements: techniques(Category::Enhancements, magic.map(|m| &m.enhancements)),
            groups: groups.collect(),
            living_persona: living.as_ref().map(|persona| {
                let values = MatrixAttribute::ALL.into_iter();
                let values = values.filter_map(|a| persona.attribute(rules, a));
                values.map(|value| value.total()).collect()
            }),
            complex_forms: by_name(forms, |form| form.listed.name.clone()),
            sprites: by_name(sprites, |sprite| sprite.name.clone()),
            resonance_actions: by_name(actions, |action| action.listed.name.clone()),
            compiling,
            matrix: Matrix::of(rules, character),
            devices: Devices::of(rules, character),
            positive_qualities: qualities(rules, character, QualityKind::Positive),
            negative_qualities: qualities(rules, character, QualityKind::Negative),
            armor: armor(rules, character),
            implants: implants(rules, character),
            vehicles: vehicles(rules, character),
            foci: gear::foci(rules, character),
            drugs: gear::drugs(rules, character),
            supplies: gear::supplies(rules, character),
            equipment: gear::equipment(rules, character),
            nuyen_left: signed_nuyen(nuyen_left(rules, character)),
            currencies: currencies_left(rules, character)
                .map(|(name, left)| line(name, with_minus(left, grouped)))
                .collect(),
            karma_left: budget - spent,
            career_karma: character.career.as_ref().map(|c| c.karma_earned()),
            contacts: by_name(contacts, |contact| contact.name.clone()),
            reputation: Reputation::of(rules, character),
            identities: profile::identities(rules, character),
            portrait: character.portrait.as_ref().map(Portrait::data_urls),
            looks: profile::looks(character),
            description: profile::paragraphs(&character.description),
            background: profile::paragraphs(&character.background),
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
            jumped_in: character
                .jumped_in_by_cable(rules)
                .map(|value| character.sim_initiative(rules, SimMode::HotSim, &value))
                .map(|initiative| initiative_text(&initiative)),
            armor: armor_text(&d),
            combat_tests: combat.map(|(label, dice)| pool(&label, &dice)).collect(),
            attribute_tests: others.map(|(label, dice)| pool(&label, &dice)).collect(),
            defenses: defenses(rules, character),
            spell_defense: spell_defense(rules, character),
            counterspelling: character.spell_defense(rules),
            combat_values: extras.collect(),
            limits: limits.into_iter().chain(other).collect(),
            walk: d.walk.to_string(),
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
            BasePart::Level => tr!("Level").into(),
            BasePart::DeviceRating => tr!("Device Rating").into(),
            BasePart::Matrix(attribute) => matrix_attribute_name(*attribute).into(),
            BasePart::Rating | BasePart::Skillsoft => skill?.to_owned(),
            _ => return None,
        };
        Some((name, *n))
    });
    let (names, dice): (Vec<_>, Vec<i32>) = parts.unzip();
    let text = names.join(" + ");
    match pool.sum() - dice.into_iter().sum::<i32>() {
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
            label: test_name(test),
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
        let name = display_name(rules, Category::DrakePowers, &power.id);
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
            used_up: false,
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
                weapon.used_up = gear.used_up;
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
        used_up: false,
    });
    by_name(ways.chain(itemless).chain(unarmed), |weapon| {
        weapon.name.clone()
    })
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
        let name = display_name(rules, Category::Gear, part.id);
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
        let entries = of.map(|s| {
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
        });
        group(
            skill_category_name(category),
            by_name(entries, |s| s.name.clone()),
        )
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
    let kinds = KnowledgeKind::ALL.into_iter().filter_map(|kind| {
        let shown = character.knowledge.iter().filter(|k| k.kind == kind);
        let shown = by_name(shown, |k| skill_name(rules, k));
        let shown = shown.into_iter().map(|k| Knowledge {
            name: skill_name(rules, k),
            rating: k.rating,
            limit: (kind != KnowledgeKind::Language).then_some(mental),
            dice: dice(character.knowledge_pool(rules, k)),
        });
        group(knowledge_kind_name(kind), shown.collect())
    });
    let softs = character.skillsoft_knowledge(rules).into_iter();
    let softs = softs.map(|soft| Knowledge {
        name: knowledge_soft_name(rules, soft),
        rating: soft.rating,
        limit: soft
            .gear(rules)
            .is_some_and(|g| g.choice != Some(GearChoice::Language))
            .then_some(mental),
        dice: dice(character.knowledge_soft_pool(rules, soft)),
    });
    kinds
        .chain(group(
            tr!("Skillsofts"),
            by_name(softs, |soft| soft.name.clone()),
        ))
        .collect()
}

fn powers(rules: &Rules, character: &Character) -> Vec<Power> {
    let powers = character.active_powers(rules);
    let powers = powers.iter().map(|active| {
        let pick = active.pick;
        let effects = pick.power(rules).map_or(&[][..], |p| &p.effects).iter();
        let bonuses = effects.filter_map(|e| SourceBonus::of(e, Source::Power(*active)));
        Power {
            listed: Listed {
                name: source_label(rules, Source::Power(*active)),
                ..listed(rules, Category::AdeptPowers, &pick.id)
            },
            cost: match (active.focus, pick.mentor) {
                (Some(_), _) => Some(tr!("Focus").into()),
                (None, true) => Some(tr!("Free").into()),
                _ => power_cost(rules, pick).map(decimal),
            },
            activated: pick.power(rules).is_some_and(|p| p.activated),
            bonuses: bonus_texts(rules, &bonuses.collect::<Vec<_>>()),
        }
    });
    by_name(powers, |power| power.listed.name.clone())
}

/// The choices made for each that its name doesn't tell come before what it does.
fn qualities(rules: &Rules, character: &Character, kind: QualityKind) -> Vec<Quality> {
    let told = |pick: &QualityPick, by: Option<Source>| {
        let habit = character.addiction(rules, pick);
        let parts = pick.parts.values();
        let parts = parts.map(|option| choice_name(rules, Category::Qualities, &pick.id, option));
        let parts = parts.collect::<Vec<_>>().join(", ");
        // The name says what an addiction is to, and which exotic skill.
        let detail = pick.detail.iter();
        let detail = detail.filter(|_| habit.is_none() && pick.skill.is_none());
        let mut remarks: Vec<_> = (!parts.is_empty()).then_some(parts).into_iter().collect();
        remarks.extend(detail.map(|d| detail_name(rules, (Category::Qualities, &pick.id), d)));
        remarks.extend(by.map(|by| tr!("From {source}", source = source_label(rules, by))));
        remarks.extend(habit.as_ref().and_then(habit_text));
        remarks.extend(quality_texts(rules, pick));
        remarks.extend(character.mentor_texts(rules, pick));
        Listed {
            name: quality_label(rules, pick),
            remarks,
            ..listed(rules, Category::Qualities, &pick.id)
        }
    };
    let is_kind = |id: &QualityId| {
        rules
            .qualities
            .iter()
            .any(|q| q.id == *id && q.kind == kind)
    };
    let picked = character.qualities.iter().filter(|pick| is_kind(&pick.id));
    let picked = picked.map(|pick| Quality {
        listed: told(pick, None),
        metatype: false,
    });
    let granted = character.granted_qualities(rules).into_iter();
    let granted = granted.filter(|g| is_kind(g.id)).map(|g| {
        let metatype = matches!(
            g.by,
            Source::Granted {
                category: Category::Metatypes,
                ..
            }
        );
        Quality {
            listed: told(&g.as_pick(), (!metatype).then_some(g.by)),
            metatype,
        }
    });
    let all = picked.chain(granted);
    by_name(all, |quality| quality.listed.name.clone())
}

pub(super) fn item(rules: &Rules, character: &Character, pick: &GearPick) -> Item {
    Item {
        name: item_name(rules, pick),
        source: source(rules, Category::Gear, &pick.id),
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
            let value = character.limb_value(rules, pick, attribute)?;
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

fn limb_values(rules: &Rules, character: &Character) -> Vec<LimbValues> {
    let tests = limb_tests(rules, character).into_iter();
    let tests = tests.map(|(name, test)| {
        let [strength_dice, agility_dice] = test.dice.map(|by| match by {
            0 => "–".into(),
            _ => format!("{by:+}"),
        });
        let [strength, agility] = test.values;
        LimbValues {
            name,
            strength,
            strength_dice,
            agility,
            agility_dice,
        }
    });
    tests.collect()
}

fn vehicles(rules: &Rules, character: &Character) -> Vec<Vehicle> {
    let vehicles = character.vehicles(rules).map(|(pick, vehicle)| {
        let (driver, mut remarks) = driver_rolls(rules, character, pick);
        let (itself, more) = own_rolls(rules, character, pick);
        remarks.extend(more);
        Vehicle {
            item: item(rules, character, pick),
            quantity: pick.quantity,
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
