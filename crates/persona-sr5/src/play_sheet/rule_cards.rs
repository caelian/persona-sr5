//! The rules of the data as cards of the play sheet, with the values of the character in them.

use super::*;
use persona_sr5_core::language::filled;
use persona_sr5_core::rules::{CardFact, CardSection, RuleCard, SkillLimit, Weapon};
use std::collections::BTreeMap;
use std::fmt::Display;

static FIRST_AID: SkillId = SkillId::new("skill/first-aid");
static MEDICINE: SkillId = SkillId::new("skill/medicine");
static HARDWARE: SkillId = SkillId::new("skill/hardware");
static NEGOTIATION: SkillId = SkillId::new("skill/negotiation");
static LEADERSHIP: SkillId = SkillId::new("skill/leadership");
static CON: SkillId = SkillId::new("skill/con");
static ASSENSING: SkillId = SkillId::new("skill/assensing");
static ASTRAL_COMBAT: SkillId = SkillId::new("skill/astral-combat");
/// What helps to heal, but only at times.
const HEALING: [&str; 3] = [
    "condition/healing",
    "condition/recovering",
    "condition/healing-in-the-peaceful-attuned-area",
];

/// Rules by what they are about.
#[derive(Debug, Serialize)]
pub(super) struct RuleCards {
    how_to_roll: Vec<Card>,
    edge_and_healing: Vec<Card>,
    /// Climbing, and what social tests are rolled against.
    using_skills: Vec<Card>,
    /// How an Initiative Pass goes, and the firing modes of the own guns.
    action_phase: Vec<Card>,
    actions: Vec<Card>,
    /// What visibility, light, wind and range do.
    attack_conditions: Vec<Card>,
    /// What else changes the dice of attacks and defense, and called shots.
    attack_modifiers: Vec<Card>,
    /// Called shots at parts of a body, and what they do.
    body_parts: Vec<Card>,
    body_effects: Vec<Card>,
    casting: Vec<Card>,
    astral_space: Vec<Card>,
    conjuring: Vec<Card>,
    spirit_services: Vec<Card>,
    /// Fading, threading and the living persona.
    resonance: Vec<Card>,
    compiling: Vec<Card>,
    sprite_tasks: Vec<Card>,
    matrix: Vec<Card>,
    /// Noise, finding icons, and hosts.
    matrix_surroundings: Vec<Card>,
    /// What holds for vehicles and drones, and for foci.
    gear: Vec<Card>,
    /// What reputation does, how fake SINs and contacts are, by their ratings, and what to do
    /// with them.
    profile: Vec<Card>,
}

#[derive(Debug, Serialize)]
struct Card {
    /// Without the language, such as "first-aid".
    id: String,
    name: String,
    /// "SR5 p. 205"
    source: Option<String>,
    /// What holds for all rows, and what changes the dice of this character.
    remarks: Vec<String>,
    /// Where a text points to another section, "{page:edge-and-healing}" stands for its page.
    rows: Vec<Row>,
}

#[derive(Debug, Serialize)]
struct Row {
    id: String,
    label: String,
    /// In tables " | " parts the columns; a row without it is a note on the table.
    value: String,
}

impl RuleCards {
    pub(super) fn of(rules: &Rules, character: &Character) -> Self {
        let values = values(rules, character);
        let cards = |section| {
            let cards = rules.rule_cards.iter();
            let cards = cards.filter(|card| card.section == section);
            let allows = |book: &str| character.rules.allows(book);
            let cards =
                cards.filter(|card| rules.entry_allowed(Category::RuleCards, &card.id, allows));
            cards
                .filter_map(|card| Card::of(rules, character, card, &values))
                .collect()
        };
        Self {
            how_to_roll: cards(CardSection::HowToRoll),
            edge_and_healing: cards(CardSection::EdgeAndHealing),
            using_skills: cards(CardSection::UsingSkills),
            action_phase: cards(CardSection::ActionPhase),
            actions: cards(CardSection::Actions),
            attack_conditions: cards(CardSection::AttackConditions),
            attack_modifiers: cards(CardSection::AttackModifiers),
            body_parts: cards(CardSection::BodyParts),
            body_effects: cards(CardSection::BodyEffects),
            casting: cards(CardSection::Casting),
            astral_space: cards(CardSection::AstralSpace),
            conjuring: cards(CardSection::Conjuring),
            spirit_services: cards(CardSection::SpiritServices),
            resonance: cards(CardSection::Resonance),
            compiling: cards(CardSection::Compiling),
            sprite_tasks: cards(CardSection::SpriteTasks),
            matrix: cards(CardSection::Matrix),
            matrix_surroundings: cards(CardSection::MatrixSurroundings),
            gear: cards(CardSection::Gear),
            profile: cards(CardSection::Profile),
        }
    }
}

impl Card {
    /// `None` if none of its rows is for this character.
    fn of(
        rules: &Rules,
        character: &Character,
        card: &RuleCard,
        values: &BTreeMap<&str, String>,
    ) -> Option<Self> {
        let holds = |fact: &CardFact| holds(rules, character, fact);
        let rows = card.rows.iter();
        let rows = rows
            .filter(|row| row.needs.iter().all(holds) && !row.unless.as_ref().is_some_and(holds));
        let rows = rows.map(|row| {
            let text = choice_name(rules, Category::RuleCards, &card.id, &row.id);
            let named: Vec<_> = values
                .iter()
                .map(|(k, v)| (*k, v as &dyn Display))
                .collect();
            let text = filled(&text, &named);
            let (title, told) = text.split_once(": ").unwrap_or((&text, ""));
            Row {
                id: row.id.clone(),
                label: title.to_owned(),
                value: told.to_owned(),
            }
        });
        let rows: Vec<_> = rows.collect();
        if rows.is_empty() && !card.rows.is_empty() {
            return None;
        }
        let id = card.id.trim_start_matches("rule-card/");
        let of_skill = |skill| {
            let pool = character.dice_pool(rules, skill, None);
            pool.map_or(Vec::new(), |pool| left_out(rules, &pool.bonuses, &[]))
        };
        let own = match id {
            "first-aid" => of_skill(&FIRST_AID),
            "reading-auras" => of_skill(&ASSENSING),
            "astral-combat" => of_skill(&ASTRAL_COMBAT),
            "rest" => recovery(rules, character),
            _ => Vec::new(),
        };
        let mut remarks = notes(rules, Category::RuleCards, &card.id).to_vec();
        remarks.extend(own);
        Some(Self {
            name: display_name(rules, Category::RuleCards, &card.id),
            source: source(rules, character, &card.id),
            remarks,
            rows,
            id: id.to_owned(),
        })
    }
}

fn holds(rules: &Rules, character: &Character, fact: &CardFact) -> bool {
    let has = |attribute| character.attributes.contains_key(&attribute);
    // Whether a weapon is like that which a vehicle carries, or that none does.
    let armed = |carried: bool, is: &dyn Fn(&Weapon) -> bool| {
        let mut weapons = character.weapons(rules);
        weapons.any(|(pick, gear, host)| {
            character.carrier(rules, pick, host).is_some() == carried && gear.weapons.iter().any(is)
        })
    };
    match fact {
        CardFact::Any(all) => all.iter().any(|fact| holds(rules, character, fact)),
        CardFact::Book(id) => character.rules.allows(id),
        CardFact::Trained(skill) => is_trained(rules, character, skill, None),
        CardFact::Wields(skill) => armed(false, &|weapon| weapon.skill == *skill),
        CardFact::Fires(mode) => armed(false, &|weapon| weapon.modes.contains(mode)),
        CardFact::MountedWeapon => armed(true, &|_| true),
        CardFact::Magic => has(Attribute::Magic),
        CardFact::Resonance => has(Attribute::Resonance),
        CardFact::Spells => character
            .magic
            .as_ref()
            .is_some_and(|m| !m.spells.is_empty()),
        CardFact::Persona => character.persona(rules).is_some(),
        CardFact::Aid(aid) => character.has_aid(rules, *aid),
        CardFact::Requires(requirement) => character.meets_requires(rules, Some(requirement)),
    }
}

/// "SR5 p. 180, R&G p. 119"
fn source(rules: &Rules, character: &Character, id: &str) -> Option<String> {
    let first = page_reference(rules, Category::RuleCards, id, |book| &book.code)?;
    let further = rules.text(Category::RuleCards, id)?.further.as_ref();
    let further = further.filter(|s| character.rules.allows(rules.original_book(&s.book)));
    let further = further.and_then(|s| source_reference(rules, s, |book| &book.code));
    Some(further.map_or(first.clone(), |further| format!("{first}, {further}")))
}

/// What the texts have in braces.
fn values(rules: &Rules, character: &Character) -> BTreeMap<&'static str, String> {
    let value = |attribute| i32::from(character.attribute(rules, attribute));
    let test = |test| character.test_pool(rules, test).total().to_string();
    let mental = character.limit(rules, Limit::Mental).total();
    let social = character.limit(rules, Limit::Social).total();
    let astral = sheet::skill_limit(rules, character, SkillLimit::Astral);
    let dice = |skill: &SkillId, limit: &dyn Display| {
        let pool = character.dice_pool(rules, skill, None)?;
        let dice = pool.total();
        Some(tr!("{dice} dice [{limit}]", dice, limit))
    };
    let own = |dice: Option<String>| dice.map_or(String::new(), |dice| format!(": {dice}"));
    let [magic, resonance, charisma, intuition, logic] = [
        Attribute::Magic,
        Attribute::Resonance,
        Attribute::Charisma,
        Attribute::Intuition,
        Attribute::Logic,
    ]
    .map(value);
    let first_aid = dice(&FIRST_AID, &mental);
    let medicine =
        dice(&MEDICINE, &mental).filter(|_| is_trained(rules, character, &MEDICINE, None));
    let rating = character.dice_pool(rules, &FIRST_AID, None);
    let rating = rating.and_then(|pool| pool.skillsoft());
    let rating = rating.unwrap_or_else(|| character.skill_rating(rules, &FIRST_AID, None).into());
    let yours = |dice: String| tr!(". Yours: {dice}", dice);
    let named = [(&FIRST_AID, &first_aid), (&MEDICINE, &medicine)];
    let named = named.into_iter().filter_map(|(skill, dice)| {
        Some(format!(
            "{} {}",
            display_name(rules, Category::Skills, skill),
            dice.as_ref()?
        ))
    });
    let both = named.collect::<Vec<_>>().join(", ");
    let derived = character.derived(rules);
    let body = value(Attribute::Body);
    let will = value(Attribute::Willpower);
    // Only the layout knows where a section is.
    let page = |section: &'static str| (section, format!("{{{section}}}"));
    [
        ("edge", value(Attribute::Edge).to_string()),
        ("body", body.to_string()),
        ("body-and-will", (body + will).to_string()),
        ("willpower", will.to_string()),
        ("aim", ((will + 1) / 2).to_string()),
        (
            "throwing-weapons",
            ((value(Attribute::Agility) + 1) / 2).to_string(),
        ),
        (
            "physical-limit",
            character.limit(rules, Limit::Physical).total().to_string(),
        ),
        ("stun-recovery", test(Test::StunRecovery)),
        ("physical-recovery", test(Test::PhysicalRecovery)),
        ("overflow", derived.overflow.to_string()),
        ("first-aid", own(first_aid)),
        ("first-aid-rating", rating.to_string()),
        ("medicine", medicine.map_or(String::new(), yours)),
        (
            "stabilize",
            if both.is_empty() { both } else { yours(both) },
        ),
        ("magic", magic.to_string()),
        ("resonance", resonance.to_string()),
        ("thrice-resonance", (resonance * 3).to_string()),
        ("safe-force", character.foci(rules).safe_force.to_string()),
        ("twice-magic", (magic * 2).to_string()),
        ("manifest", (magic * 5).to_string()),
        ("spirit-range", (magic * 100).to_string()),
        ("spirit-skills", spirits::shared_skills(rules)),
        ("spirit-powers", spirits::shared_powers(rules)),
        ("logic", logic.to_string()),
        ("intuition", intuition.to_string()),
        ("charisma", charisma.to_string()),
        ("assensing", own(dice(&ASSENSING, &astral))),
        ("negotiation", own(dice(&NEGOTIATION, &social))),
        ("leadership", own(dice(&LEADERSHIP, &social))),
        ("con", own(dice(&CON, &social))),
        ("memory", test(Test::Memory)),
        ("hardware", own(dice(&HARDWARE, &mental))),
        ("astral-combat", own(dice(&ASTRAL_COMBAT, &astral))),
        ("astral-defense", (intuition + logic).to_string()),
        (
            "astral-initiative",
            derived
                .astral_initiative
                .map_or(String::new(), |i| initiative_text(&i)),
        ),
        (
            "jumped-in",
            jumped_in_text(rules, character).unwrap_or_default(),
        ),
        ("press-through", (magic + charisma).to_string()),
        ("astral-limit", astral),
        page("page:edge-and-healing"),
        page("page:adept-powers"),
        page("page:initiation"),
    ]
    .into()
}

/// What changes the tests to recover: of one of them with its name, and what helps at times.
fn recovery(rules: &Rules, character: &Character) -> Vec<String> {
    let [stun, physical] = [Test::StunRecovery, Test::PhysicalRecovery].map(|test| {
        let pool = character.test_pool(rules, test);
        left_out(rules, &pool.bonuses, &[])
    });
    let only = |name: &str, own: &[String], other: &[String]| -> Vec<String> {
        let own = own.iter().filter(|remark| !other.contains(remark));
        own.map(|remark| format!("{name}: {remark}")).collect()
    };
    let mut all = only(tr!("Stun"), &stun, &physical);
    all.extend(only(tr!("Physical"), &physical, &stun));
    all.extend(
        stun.iter()
            .filter(|remark| physical.contains(remark))
            .cloned(),
    );
    let mut helps = character.situational_dice(rules);
    helps.retain(|bonus| bonus.when.is_some_and(|when| HEALING.contains(&when)));
    all.extend(left_out(rules, &helps, &[]));
    all
}

#[cfg(test)]
mod tests;
