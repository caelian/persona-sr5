//! The rules of the data as cards of the play sheet, with the values of the character in them.

use super::*;
use persona_sr5_core::rules::{CardFact, CardSection, RuleCard};
use std::collections::BTreeMap;

const FIRST_AID: &str = "skill/first-aid";
const MEDICINE: &str = "skill/medicine";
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
    rows: Vec<Line>,
}

impl RuleCards {
    pub(super) fn of(rules: &Rules, character: &Character) -> Self {
        let values = values(rules, character);
        let cards = |section| {
            let cards = rules.rule_cards.iter();
            let cards = cards.filter(|card| card.section == section);
            cards
                .map(|card| Card::of(rules, character, card, &values))
                .collect()
        };
        Self {
            how_to_roll: cards(CardSection::HowToRoll),
            edge_and_healing: cards(CardSection::EdgeAndHealing),
        }
    }
}

impl Card {
    fn of(
        rules: &Rules,
        character: &Character,
        card: &RuleCard,
        values: &BTreeMap<&str, String>,
    ) -> Self {
        let holds = |fact| match fact {
            CardFact::FirstAid => is_trained(rules, character, FIRST_AID, None),
            CardFact::Magic => character.attributes.contains_key(&Attribute::Magic),
            CardFact::Resonance => character.attributes.contains_key(&Attribute::Resonance),
        };
        let rows = card.rows.iter();
        let rows = rows.filter(|row| row.needs.is_none_or(holds) && !row.unless.is_some_and(holds));
        let rows = rows.map(|row| {
            let text = choice_name(rules, "rule-cards", &card.id, &row.id);
            let named: Vec<_> = values
                .iter()
                .map(|(k, v)| (*k, v as &dyn Display))
                .collect();
            let text = filled(&text, &named);
            let (title, told) = text.split_once(": ").unwrap_or((&text, ""));
            line(title, told)
        });
        let id = card.id.trim_start_matches("rule-card/");
        let own = match id {
            "first-aid" => character
                .dice_pool(rules, FIRST_AID, None)
                .map_or(Vec::new(), |pool| left_out(rules, &pool.bonuses, &[])),
            "rest" => recovery(rules, character),
            _ => Vec::new(),
        };
        let mut remarks = notes(rules, "rule-cards", &card.id).to_vec();
        remarks.extend(own);
        Self {
            name: display_name(rules, "rule-cards", &card.id),
            source: page_reference(rules, "rule-cards", &card.id, |book| &book.code),
            remarks,
            rows: rows.collect(),
            id: id.to_owned(),
        }
    }
}

/// What the texts have in braces.
fn values(rules: &Rules, character: &Character) -> BTreeMap<&'static str, String> {
    let value = |attribute| i32::from(character.attribute(rules, attribute));
    let test = |test| character.test_pool(rules, test).total().to_string();
    let mental = character.limit(rules, Limit::Mental).total();
    let dice = |skill: &str| {
        let pool = character.dice_pool(rules, skill, None)?;
        let dice = pool.total();
        Some(tr!("{dice} dice [{limit}]", dice, limit = mental))
    };
    let first_aid = dice(FIRST_AID);
    let medicine = dice(MEDICINE).filter(|_| is_trained(rules, character, MEDICINE, None));
    let rating = character.dice_pool(rules, FIRST_AID, None);
    let rating = rating.and_then(|pool| pool.skillsoft());
    let rating = rating.unwrap_or_else(|| character.skill_rating(rules, FIRST_AID, None).into());
    let yours = |dice: String| tr!(". Yours: {dice}", dice);
    let named = [(FIRST_AID, &first_aid), (MEDICINE, &medicine)];
    let named = named.into_iter().filter_map(|(skill, dice)| {
        Some(format!(
            "{} {}",
            display_name(rules, "skills", skill),
            dice.as_ref()?
        ))
    });
    let both = named.collect::<Vec<_>>().join(", ");
    let body = value(Attribute::Body);
    [
        ("edge", value(Attribute::Edge).to_string()),
        ("body", body.to_string()),
        (
            "body-and-will",
            (body + value(Attribute::Willpower)).to_string(),
        ),
        ("stun-recovery", test(Test::StunRecovery)),
        ("physical-recovery", test(Test::PhysicalRecovery)),
        ("overflow", character.derived(rules).overflow.to_string()),
        (
            "first-aid",
            first_aid.map_or(String::new(), |dice| format!(": {dice}")),
        ),
        ("first-aid-rating", rating.to_string()),
        ("medicine", medicine.map_or(String::new(), yours)),
        (
            "stabilize",
            if both.is_empty() { both } else { yours(both) },
        ),
        // Only the layout knows it.
        ("page:edge-and-healing", "{page:edge-and-healing}".into()),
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
mod tests {
    use super::*;

    fn told<'a>(cards: &'a [Card], id: &str, row: &str) -> Option<&'a str> {
        let card = cards.iter().find(|card| card.id == id).unwrap();
        let row = card.rows.iter().find(|line| line.label == row)?;
        Some(&row.value)
    }

    #[test]
    fn cards_have_the_values_of_the_character() {
        let (rules, mut character) = rules_and_human();
        character.attributes.insert(Attribute::Body, 4);
        character.attributes.insert(Attribute::Willpower, 3);
        character.attributes.insert(Attribute::Logic, 4);
        let cards = RuleCards::of(&rules, &character);
        let healing = &cards.edge_and_healing;
        let rest = told(healing, "rest", "Physical").unwrap();
        assert!(rest.starts_with("BOD + BOD: 8 dice"), "{rest}");
        assert!(told(healing, "rest", "Stun").unwrap().contains(": 7 dice"));
        let untrained = told(healing, "first-aid", "Heals").unwrap();
        assert!(untrained.contains("Untrained"), "{untrained}");
        assert!(
            told(healing, "rest", "Medicine")
                .unwrap()
                .ends_with("Not in combat")
        );
        assert_eq!(told(&cards.how_to_roll, "attributes", "MAG"), None);

        for skill in [FIRST_AID, MEDICINE] {
            character.skills.push(SkillPick {
                id: skill.into(),
                rating: 5,
                ..Default::default()
            });
        }
        let healer = "id = \"quality/quick-healer\"";
        character.qualities = vec![toml::from_str(healer).unwrap()];
        character.attributes.insert(Attribute::Magic, 2);
        let cards = RuleCards::of(&rules, &character);
        let healing = &cards.edge_and_healing;
        assert!(
            told(healing, "first-aid", "Heals")
                .unwrap()
                .contains("rating of 5")
        );
        assert!(
            told(healing, "first-aid", "Test")
                .unwrap()
                .contains("(2): 9 dice [")
        );
        let stabilize = told(healing, "dying", "Stabilize").unwrap();
        assert!(
            stabilize.contains(". Yours: First Aid 9 dice ["),
            "{stabilize}"
        );
        assert!(told(&cards.how_to_roll, "attributes", "MAG").is_some());
        let rest = healing.iter().find(|card| card.id == "rest").unwrap();
        assert!(
            rest.remarks.iter().any(|r| r.ends_with("+2 dice")),
            "{rest:?}"
        );
    }

    /// `filled` leaves out what it does not know.
    #[test]
    fn all_values_in_the_texts_are_known() {
        let (rules, character) = rules_and_human();
        let values = values(&rules, &character);
        for texts in rules.texts.values() {
            for (id, text) in &texts["rule-cards"] {
                for (row, text) in &text.choices {
                    assert!(text.contains(": "), "{id} {row}: no title");
                    for name in text.split('{').skip(1) {
                        let name = name.split('}').next().unwrap();
                        assert!(values.contains_key(name), "{id} {row}: {name}");
                    }
                }
            }
        }
    }
}
