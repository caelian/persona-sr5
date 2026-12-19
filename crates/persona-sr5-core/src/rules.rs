//! Rules data as authored in `data/`. Names and book references live in the
//! per-language files under `data/lang/<language>/`, keyed by entry id.

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    pub id: String,
    pub code: String,
    pub name: String,
    pub language: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metatype {
    pub id: String,
    pub attributes: MetatypeAttributes,
    #[serde(default)]
    pub effects: Vec<Effect>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetatypeAttributes {
    pub body: Range,
    pub agility: Range,
    pub reaction: Range,
    pub strength: Range,
    pub willpower: Range,
    pub logic: Range,
    pub intuition: Range,
    pub charisma: Range,
    pub edge: Range,
}

/// Natural minimum and maximum; augmented limits are derived.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Range {
    pub min: u8,
    pub max: u8,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillGroup {
    pub id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    pub id: String,
    pub category: SkillCategory,
    pub attribute: Attribute,
    pub group: Option<String>,
    pub defaultable: bool,
    #[serde(default)]
    pub specializations: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quality {
    pub id: String,
    pub kind: QualityKind,
    /// Absent for qualities that can only be granted, never bought.
    pub karma: Option<u16>,
    #[serde(default)]
    pub effects: Vec<Effect>,
    pub requires: Option<Requirement>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Attribute {
    Body,
    Agility,
    Reaction,
    Strength,
    Willpower,
    Logic,
    Intuition,
    Charisma,
    Edge,
    Magic,
    Resonance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkillCategory {
    Combat,
    Physical,
    Social,
    Magical,
    Resonance,
    Technical,
    Vehicle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QualityKind {
    Positive,
    Negative,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Effect {
    Grant {
        quality: String,
    },
    Modify {
        stat: Stat,
        by: i32,
    },
    /// The character picks one attribute; `then` applies to it via `"chosen"`.
    Choose {
        attribute: Vec<Attribute>,
        then: Vec<Effect>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stat {
    AttributeMax(AttributeRef),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AttributeRef {
    Chosen,
    #[serde(untagged)]
    Fixed(Attribute),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Requirement {
    All(Vec<Requirement>),
    Any(Vec<Requirement>),
    Not(Box<Requirement>),
    Quality(String),
    Metatype(String),
}

/// Language-specific text for one entry.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub name: String,
    pub source: Source,
    /// Specialization id to display name; skills only.
    #[serde(default)]
    pub specializations: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub book: String,
    pub page: Option<u16>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");

    fn list<T: for<'de> Deserialize<'de>>(file: &str) -> BTreeMap<String, Vec<T>> {
        let text = std::fs::read_to_string(format!("{DATA}/{file}")).unwrap();
        toml::from_str(&text).unwrap()
    }

    fn texts(lang: &str, file: &str) -> BTreeMap<String, Text> {
        let text = std::fs::read_to_string(format!("{DATA}/lang/{lang}/{file}")).unwrap();
        toml::from_str(&text).unwrap()
    }

    #[test]
    fn sample_files_deserialize() {
        assert_eq!(list::<Book>("books.toml")["book"].len(), 2);
        let metatypes = list::<Metatype>("metatypes.toml");
        let elf = &metatypes["metatype"][1];
        assert_eq!(
            (elf.attributes.charisma.min, elf.attributes.charisma.max),
            (3, 8)
        );
        assert!(
            matches!(&elf.effects[0], Effect::Grant { quality } if quality == "low-light-vision")
        );
        assert_eq!(
            list::<SkillGroup>("skill-groups.toml")["skill-group"].len(),
            1
        );
        let skill = &list::<Skill>("skills.toml")["skill"][0];
        assert_eq!(skill.attribute, Attribute::Logic);
        assert_eq!(skill.group.as_deref(), Some("engineering"));

        let qualities = &list::<Quality>("qualities.toml")["quality"];
        let exceptional = qualities
            .iter()
            .find(|q| q.id == "exceptional-attribute")
            .unwrap();
        let Effect::Choose { attribute, then } = &exceptional.effects[0] else {
            panic!("expected choose");
        };
        assert!(!attribute.contains(&Attribute::Edge));
        assert!(matches!(
            then[0],
            Effect::Modify {
                stat: Stat::AttributeMax(AttributeRef::Chosen),
                by: 1
            }
        ));
        let lucky = qualities.iter().find(|q| q.id == "lucky").unwrap();
        assert!(matches!(
            lucky.effects[0],
            Effect::Modify {
                stat: Stat::AttributeMax(AttributeRef::Fixed(Attribute::Edge)),
                by: 1
            }
        ));
        assert!(matches!(&lucky.requires, Some(Requirement::Not(_))));

        for file in [
            "metatypes.toml",
            "skill-groups.toml",
            "skills.toml",
            "qualities.toml",
        ] {
            texts("en", file);
            texts("de", file);
        }
        let aero = &texts("en", "skills.toml")["aeronautics-mechanic"];
        assert_eq!(aero.specializations["lta"], "LTA (blimp)");
    }

    #[test]
    fn unknown_field_is_rejected() {
        let err = toml::from_str::<BTreeMap<String, Vec<SkillGroup>>>(
            "[[skill-group]]\nid = \"x\"\nname = \"X\"\n",
        )
        .unwrap_err();
        assert!(err.to_string().contains("unknown field"));
    }
}
