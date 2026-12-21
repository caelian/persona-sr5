use super::*;
use crate::rules::Amount;

mod check;
mod convert;
mod creation;
mod karma;
mod model;
mod pools;

const PRIORITY: &str = r#"name = "Kyra"
metatype = "elf"

[creation]
method = "priority"
level = "street"

[creation.priorities]
metatype = "C"
attributes = "A"
magic = "E"
skills = "B"
resources = "D"

[attributes]
body = 3
agility = 6
reaction = 5
strength = 4
willpower = 5
logic = 3
intuition = 5
charisma = 4
edge = 4

[attribute-points]
body = 2
agility = 4
reaction = 4
strength = 3
willpower = 4
logic = 2
intuition = 4
charisma = 1
edge = 3

[skill-groups]
athletics = 2
stealth = 3

[[skill]]
id = "pistols"
rating = 6
points = 6
specializations = ["semi-automatics"]
specialization-points = 1

[[skill]]
id = "exotic-ranged-weapon"
detail = "Grapple gun"
rating = 1
points = 1

[[skill]]
id = "perception"
rating = 6
points = 6
specializations = ["visual"]

[[skill]]
id = "etiquette"
rating = 6
points = 6

[[skill]]
id = "con"
rating = 6
points = 6

[[skill]]
id = "first-aid"
rating = 5
points = 5

[[skill]]
id = "unarmed-combat"
rating = 5
points = 5

[[knowledge]]
name = "English"
kind = "language"
native = true

[[knowledge]]
name = "Seattle gangs"
kind = "street"
rating = 4
points = 4

[[knowledge]]
name = "Japanese"
kind = "language"
rating = 6
points = 6

[[knowledge]]
name = "Elven wine"
kind = "interest"
rating = 6
points = 6

[[contact]]
name = "Fixer"
connection = 4
loyalty = 2

[[quality]]
id = "allergy"
detail = "Pollen"

[quality.parts]
prevalence = "common"
severity = "mild"

[[quality]]
id = "exceptional-attribute"
attribute = "agility"
"#;

const POINT_BUY: &str = r#"name = "Brick"
metatype = "troll"

[creation]
method = "point-buy"

[[quality]]
id = "high-pain-tolerance"
rating = 2
"#;

/// `text` with a `[magic]` table and extra attribute lines after Edge.
fn magical(text: &str, magic: &str, attributes: &str) -> String {
    let table = format!("\n[magic]\n{magic}\n\n[attributes]\n");
    assert!(text.contains("\n[attributes]\n"), "no attributes in {text}");
    let edge = text.find("\nedge = ").expect("an Edge rating") + 1;
    let edge = edge + text[edge..].find('\n').unwrap() + 1;
    let text = format!("{}{attributes}{}", &text[..edge], &text[edge..]);
    text.replacen("\n[attributes]\n", &table, 1)
}

fn rules() -> Rules {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    Rules::load(std::path::Path::new(dir)).unwrap_or_else(|e| panic!("{e:#?}"))
}

#[test]
fn skill_rating_counts_groups() {
    let rules = rules();
    let character = Character::from_toml(PRIORITY).unwrap();
    let rating = |id, detail| character.skill_rating(&rules, id, detail);
    assert_eq!(rating("pistols", None), 6);
    assert_eq!(rating("gymnastics", None), 2);
    assert_eq!(rating("exotic-ranged-weapon", Some("Grapple gun")), 1);
    assert_eq!(rating("exotic-ranged-weapon", Some("Bow")), 0);
    assert_eq!(rating("hacking", None), 0);
}

#[test]
fn attribute_max_applies_qualities() {
    let rules = rules();
    let character = Character::from_toml(PRIORITY).unwrap();
    let max = |c: &Character, a| c.attribute_max(&rules, a);
    assert_eq!(max(&character, Attribute::Agility), Some(8));
    assert_eq!(max(&character, Attribute::Body), Some(6));
    assert_eq!(max(&character, Attribute::Edge), Some(6));
    assert_eq!(max(&character, Attribute::Magic), Some(6));

    let lucky = Character::from_toml(&POINT_BUY.replace("high-pain-tolerance", "lucky")).unwrap();
    assert_eq!(max(&lucky, Attribute::Edge), Some(7));
    assert_eq!(max(&lucky, Attribute::Body), Some(10));
}

/// The Firearms group of Core p.129 at creation: group 5, Automatics 6.
const BRICK: &str = r#"name = "Brick"
metatype = "troll"

[creation]
method = "point-buy"

[attributes]
body = 7
agility = 1
reaction = 1
strength = 5
willpower = 1
logic = 1
intuition = 1
charisma = 1
edge = 2

[[skill]]
id = "automatics"
rating = 6
specializations = ["assault-rifles"]

[[skill]]
id = "longarms"
rating = 5

[[skill]]
id = "pistols"
rating = 5
specializations = ["semi-automatics"]

[[skill]]
id = "unarmed-combat"
rating = 2

[[knowledge]]
name = "English"
kind = "language"
native = true

[[knowledge]]
name = "Seattle gangs"
kind = "street"
rating = 3

[[contact]]
name = "Fixer"
connection = 4
loyalty = 2

[[quality]]
id = "high-pain-tolerance"
rating = 2

[[quality]]
id = "allergy"
parts = { prevalence = "common", severity = "mild" }
"#;

fn converted(rules: &Rules, text: &str, sum_to_ten: bool) -> Character {
    let mut character = Character::from_toml(text).unwrap();
    character.convert_from_point_buy(rules, sum_to_ten);
    assert_eq!(character.check(rules), Vec::<String>::new());
    character
}

fn priorities(letters: [Priority; 4]) -> Priorities {
    let [metatype, attributes, skills, resources] = letters;
    Priorities {
        metatype,
        attributes,
        magic: Priority::E,
        skills,
        resources,
    }
}

fn points(character: &Character) -> Vec<(&str, u8, u8)> {
    let skills = character.skills.iter();
    skills
        .map(|s| (s.id.as_str(), s.points, s.specialization_points))
        .collect()
}
