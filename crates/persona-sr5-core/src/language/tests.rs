use std::collections::BTreeSet;
use std::path::Path;

use super::*;
use crate::character::{Character, QualityPick};
use crate::edit::{new_character, rules_and_human};
use crate::wording::{noun, term};

#[test]
fn a_locale_tells_the_language() {
    for german in ["de", "de-DE", "de_AT.UTF-8", "DE-ch"] {
        assert_eq!(Language::of_locale(german), Language::German);
    }
    for other in ["en-US", "fr-FR", "C", ""] {
        assert_eq!(Language::of_locale(other), Language::English);
    }
}

#[test]
fn abbreviations_keep_their_capitals_in_a_sentence() {
    let english = |name| Language::English.during(|| in_sentence(name));
    assert_eq!(english("Fake SIN"), "fake SIN");
    assert_eq!(english("Semi-Automatic"), "semi-automatic");
    assert_eq!(Language::German.during(|| in_sentence("Gruppe")), "Gruppe");
}

#[test]
fn it_changes_only_for_the_work() {
    let used = Language::German.during(|| {
        let inner = Language::English.during(Language::in_use);
        (Language::in_use(), inner)
    });
    assert_eq!(used, (Language::German, Language::English));
    std::panic::catch_unwind(|| Language::German.during(|| panic!("on purpose"))).unwrap_err();
    assert_eq!(Language::in_use(), Language::English);
}

/// The texts in `tr!` in all crates, and in `tr` in the play sheets.
fn texts_in_code() -> BTreeSet<String> {
    fn read(folder: &Path, texts: &mut BTreeSet<String>) {
        for entry in folder.read_dir().unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                read(&path, texts);
            } else if path.extension().is_some_and(|e| e == "rn") {
                let code = std::fs::read_to_string(&path).unwrap();
                let calls = code.split("tr(\"").skip(1);
                texts.extend(calls.map(|call| call.split('"').next().unwrap().to_owned()));
            } else if path.extension().is_some_and(|e| e == "rs")
                && !path.ends_with("src/language.rs")
                && !path.ends_with("src/language/tests.rs")
            {
                let code = std::fs::read_to_string(&path).unwrap();
                // Not `include_str!`.
                let code = code.replace("_str!(", "");
                let calls = code.split("tr!(").skip(1);
                let texts_in = calls.filter_map(|call| {
                    let (text, _) = call.trim_start().strip_prefix('"')?.split_once('"')?;
                    assert!(!text.contains('\\'), "{text}: no escapes");
                    Some(text.to_owned())
                });
                texts.extend(texts_in);
            }
        }
    }
    let mut texts = BTreeSet::new();
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    read(crates, &mut texts);
    read(
        &crates.with_file_name("data").join("play-sheet"),
        &mut texts,
    );
    texts
}

/// What the lines about changes call the fields of a character's document and their values.
fn document_terms(schema: &serde_json::Value, terms: &mut BTreeSet<String>) {
    if let Some(fields) = schema.get("properties").and_then(|p| p.as_object()) {
        // An id is told by its name.
        let fields = fields.iter().filter(|(key, _)| *key != "id");
        terms.extend(fields.map(|(key, field)| match &field["type"] {
            kind if kind == "array" => noun(key),
            _ => term(key),
        }));
    }
    let values = schema.get("enum").and_then(|v| v.as_array());
    let values = values.into_iter().flatten().chain(schema.get("const"));
    // Priorities stay letters.
    let values = values.filter_map(|v| v.as_str()).filter(|v| v.len() > 1);
    terms.extend(values.map(term));
    let inner: Vec<_> = match schema {
        serde_json::Value::Object(fields) => fields.values().collect(),
        serde_json::Value::Array(values) => values.iter().collect(),
        _ => Vec::new(),
    };
    for schema in inner {
        document_terms(schema, terms);
    }
}

#[test]
fn every_text_is_in_german() {
    let mut texts = texts_in_code();
    let mut schema = serde_json::to_value(schemars::schema_for!(Character)).unwrap();
    // The lines about changes tell the career's log in words of its own, and own text as it is.
    let fields = schema["properties"].as_object_mut().unwrap();
    fields.remove("career").unwrap();
    for part in ["Career", "Entry", "Advance", "Income", "Money", "Picked"] {
        schema["$defs"][part].take();
    }
    document_terms(&schema, &mut texts);
    let (rules, _) = rules_and_human();
    let mut character = new_character(&rules, None).unwrap();
    character.qualities.push(QualityPick {
        id: "quality/friends-in-high-places".into(),
        ..QualityPick::default()
    });
    texts.extend(character.pools(&rules).iter().map(|p| p.name.to_owned()));

    let german: BTreeSet<_> = GERMAN.keys().map(|k| (*k).to_owned()).collect();
    let missing: Vec<_> = texts.difference(&german).collect();
    let unused: Vec<_> = german.difference(&texts).collect();
    assert!(missing.is_empty(), "missing: {missing:#?}");
    assert!(unused.is_empty(), "unused: {unused:#?}");
    let values = |text: &str| -> BTreeSet<String> {
        let named = text.split('{').skip(1);
        named
            .map(|v| v.split('}').next().unwrap().to_owned())
            .collect()
    };
    for (english, german) in &*GERMAN {
        assert_eq!(values(english), values(german), "{english}");
    }
}

#[test]
fn decimals_follow_the_language() {
    let both = [Language::English, Language::German].map(|l| l.during(|| decimal(5.7)));
    assert_eq!(both, ["5.7", "5,7"]);
}

#[test]
fn values_go_where_the_text_names_them() {
    let german = Language::German.during(|| tr!("{name}: needs a skill", name = "{name}"));
    assert_eq!(german, "{name}: braucht eine Fertigkeit");
    let german = Language::German.during(|| tr!("no native language"));
    assert_eq!(
        (german, tr!("no native language")),
        ("keine Muttersprache", "no native language")
    );
}
