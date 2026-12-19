//! A character file: the player's choices only. Derived values and Karma spent
//! are always computed from these and the rules data.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::rules::Attribute;

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Character {
    pub name: String,
    pub metatype: String,
    pub creation: Creation,
    /// Final natural ratings.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<Attribute, u8>,
    /// Ranks above the metatype minimum bought with attribute (or special attribute) points.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attribute_points: BTreeMap<Attribute, u8>,
    /// Group ratings bought with skill group points.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub skill_groups: BTreeMap<String, u8>,
    #[serde(default, rename = "skill", skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<SkillPick>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub knowledge: Vec<KnowledgePick>,
    #[serde(default, rename = "contact", skip_serializing_if = "Vec::is_empty")]
    pub contacts: Vec<Contact>,
    #[serde(default, rename = "quality", skip_serializing_if = "Vec::is_empty")]
    pub qualities: Vec<QualityPick>,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(tag = "method", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Creation {
    PointBuy {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level: Option<Level>,
    },
    Priority {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level: Option<Level>,
        priorities: Priorities,
    },
    SumToTen {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level: Option<Level>,
        priorities: Priorities,
    },
}

/// Play level; absent means standard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Street,
    Standard,
    Prime,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Priorities {
    pub metatype: Priority,
    pub attributes: Priority,
    pub magic: Priority,
    pub skills: Priority,
    pub resources: Priority,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum Priority {
    A,
    B,
    C,
    D,
    E,
}

/// A skill's total rating; ranks not from `points` are bought with Karma.
#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct SkillPick {
    pub id: String,
    /// What a "(specific)" skill applies to, e.g. the exotic weapon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    pub rating: u8,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub points: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub specializations: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom_specializations: Vec<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub specialization_points: u8,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct KnowledgePick {
    pub name: String,
    pub kind: KnowledgeKind,
    /// Absent for a native language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub points: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub native: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum KnowledgeKind {
    Street,
    Academic,
    Professional,
    Interest,
    Language,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Contact {
    pub name: String,
    pub connection: u8,
    pub loyalty: u8,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct QualityPick {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    /// Index into each of the quality's `karma-parts` lists.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<u8>,
    /// The pick for a `choose` effect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute: Option<Attribute>,
    /// Free text for picks the data does not type yet, e.g. an allergen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}

impl Character {
    pub fn from_toml(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
reaction = 4
strength = 2
willpower = 3
logic = 3
intuition = 5
charisma = 4
edge = 2

[attribute-points]
agility = 4
reaction = 3

[skill-groups]
athletics = 2

[[skill]]
id = "pistols"
rating = 6
points = 5
specializations = ["semi-automatics"]
custom-specializations = ["Ares Predator"]
specialization-points = 1

[[skill]]
id = "exotic-ranged-weapon"
detail = "Grapple gun"
rating = 1

[[knowledge]]
name = "English"
kind = "language"
native = true

[[knowledge]]
name = "Seattle gangs"
kind = "street"
rating = 3
points = 3

[[contact]]
name = "Fixer"
connection = 4
loyalty = 2

[[quality]]
id = "allergy"
parts = [1, 0]
detail = "Pollen"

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

    #[test]
    fn round_trips_byte_identical() {
        for text in [PRIORITY, POINT_BUY] {
            let character = Character::from_toml(text).unwrap();
            assert_eq!(character.to_toml().unwrap(), text);
        }
    }

    #[test]
    fn reads_methods_and_levels() {
        let character = Character::from_toml(PRIORITY).unwrap();
        let Creation::Priority { level, priorities } = &character.creation else {
            panic!("{:?}", character.creation);
        };
        assert_eq!(*level, Some(Level::Street));
        assert_eq!(priorities.attributes, Priority::A);
        assert_eq!(character.attributes[&Attribute::Agility], 6);

        let character = Character::from_toml(POINT_BUY).unwrap();
        assert_eq!(character.creation, Creation::PointBuy { level: None });

        let sum = POINT_BUY.replace(
            "method = \"point-buy\"",
            "method = \"sum-to-ten\"\npriorities = { metatype = \"A\", attributes = \"B\", magic = \"E\", skills = \"C\", resources = \"E\" }",
        );
        assert!(matches!(
            Character::from_toml(&sum).unwrap().creation,
            Creation::SumToTen { level: None, .. }
        ));
    }

    #[track_caller]
    fn assert_rejected(text: &str, message: &str) {
        let error = Character::from_toml(text).unwrap_err().to_string();
        assert!(error.contains(message), "no `{message}` in {error}");
    }

    #[test]
    fn rejects_unknown_fields_and_methods() {
        assert_rejected(&POINT_BUY.replace("name", "nick"), "unknown field `nick`");
        assert_rejected(
            &POINT_BUY.replace(
                "method = \"point-buy\"",
                "method = \"point-buy\"\nkarma = 800",
            ),
            "unknown field `karma`",
        );
        assert_rejected(
            &POINT_BUY.replace("rating = 2", "rating = 2\nlevel = 1"),
            "unknown field `level`",
        );
        assert_rejected(
            &PRIORITY.replace("resources = \"D\"", "resources = \"D\"\nmagics = \"E\""),
            "unknown field `magics`",
        );
        assert_rejected(
            &PRIORITY.replace("edge = 2", "luck = 2"),
            "unknown variant `luck`",
        );
        assert_rejected(
            &POINT_BUY.replace("point-buy", "life-modules"),
            "life-modules",
        );
        assert_rejected(&PRIORITY.replace("\"street\"", "\"elite\""), "elite");
    }
}
