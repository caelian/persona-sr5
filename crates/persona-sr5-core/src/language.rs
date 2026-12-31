//! The language that texts for the player are in. Each thread has one of its own, English until
//! told otherwise, so that an agent's answer or a play sheet can differ from the app.
//!
//! English texts are in the code, inside [`tr!`](crate::tr); `language/german.toml` has the
//! others by them.

use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::{Display, Write};
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    #[default]
    English,
    German,
}

thread_local! {
    static IN_USE: Cell<Language> = const { Cell::new(Language::English) };
}

impl Language {
    pub const ALL: [Language; 2] = [Self::English, Self::German];

    /// Its folder in `data/lang`.
    pub fn id(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::German => "de",
        }
    }

    /// What it calls itself.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::German => "Deutsch",
        }
    }

    /// The language of a locale such as "de-AT", English for one there are no texts in.
    pub fn of_locale(locale: &str) -> Self {
        let language = locale.split(['-', '_', '.']).next().unwrap_or_default();
        let mut all = Self::ALL.into_iter();
        all.find(|l| l.id().eq_ignore_ascii_case(language))
            .unwrap_or_default()
    }

    /// The one in use on this thread.
    pub fn in_use() -> Self {
        IN_USE.get()
    }

    /// Makes it the one in use on this thread.
    pub fn use_here(self) {
        IN_USE.set(self);
    }

    /// Runs `work` with this language in use, also if it panics only for that long.
    pub fn during<T>(self, work: impl FnOnce() -> T) -> T {
        struct Back(Language);
        impl Drop for Back {
            fn drop(&mut self) {
                self.0.use_here();
            }
        }
        let _back = Back(Self::in_use());
        self.use_here();
        work()
    }
}

/// A text for the player in the language in use. `tr!("no native language")` is a
/// `&'static str`; with values, `tr!("unknown skill `{id}`", id = pick.id)`, it is a `String`.
/// Every value is named, `id` alone stands for `id = id`.
#[macro_export]
macro_rules! tr {
    (@value $name:ident) => { $name };
    (@value $name:ident $value:expr) => { $value };
    ($english:literal $(,)?) => { $crate::language::text($english) };
    ($english:literal $(, $name:ident $(= $value:expr)?)+ $(,)?) => {{
        // One it captured on its own would be missing from the translation.
        const { assert!($crate::language::placeholders($english) == [$(stringify!($name)),+].len()) };
        match $crate::language::translated($english) {
            None => format!($english, $($name = $crate::tr!(@value $name $($value)?)),+),
            Some(text) => $crate::language::filled(
                text,
                &[$((stringify!($name), &$crate::tr!(@value $name $($value)?))),+],
            ),
        }
    }};
}

static GERMAN: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| {
    toml::from_str(include_str!("language/german.toml")).expect("a test reads it")
});

/// The text for this English one, if the language in use has another.
pub fn translated(english: &str) -> Option<&'static str> {
    match Language::in_use() {
        Language::English => None,
        Language::German => GERMAN.get(english).copied(),
    }
}

/// The text for this English one in the language in use, else itself.
pub fn text(english: &'static str) -> &'static str {
    translated(english).unwrap_or(english)
}

/// A name as it is written within a sentence: only German keeps its capitals, but for those of
/// abbreviations such as SIN.
pub fn in_sentence(name: &str) -> String {
    match Language::in_use() {
        Language::English => {
            let words = name.split_inclusive(|c: char| !c.is_alphanumeric());
            let words = words.map(|word| match word.matches(char::is_uppercase).count() {
                0 | 1 => word.to_lowercase(),
                _ => word.to_owned(),
            });
            words.collect()
        }
        Language::German => name.to_owned(),
    }
}

/// A number such as an Essence of 5.7, which German writes 5,7.
pub fn decimal(number: f64) -> String {
    let text = number.to_string();
    match Language::in_use() {
        Language::English => text,
        Language::German => text.replace('.', ","),
    }
}

/// A whole number such as 450,000, which German writes 450.000.
pub fn grouped(number: u32) -> String {
    let digits = number.to_string();
    let separator = match Language::in_use() {
        Language::English => ',',
        Language::German => '.',
    };
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            text.push(separator);
        }
        text.push(digit);
    }
    text
}

/// `450,000¥`, with points in German.
pub fn nuyen(amount: u32) -> String {
    grouped(amount) + "¥"
}

/// How many values the text takes.
#[doc(hidden)]
pub const fn placeholders(text: &str) -> usize {
    let (text, mut i, mut count) = (text.as_bytes(), 0, 0);
    while i < text.len() {
        if text[i] == b'{' {
            count += 1;
        }
        i += 1;
    }
    count
}

/// The text with the values in place of their names in braces.
#[doc(hidden)]
pub fn filled(text: &str, values: &[(&str, &dyn Display)]) -> String {
    let mut filled = String::new();
    let mut rest = text;
    while let Some((before, (name, after))) = rest
        .split_once('{')
        .and_then(|(before, rest)| Some((before, rest.split_once('}')?)))
    {
        filled += before;
        if let Some((_, value)) = values.iter().find(|(n, _)| *n == name) {
            let _ = write!(filled, "{value}");
        }
        rest = after;
    }
    filled + rest
}

#[cfg(test)]
mod tests {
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
}
