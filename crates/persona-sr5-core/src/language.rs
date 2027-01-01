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
    pub(crate) fn id(self) -> &'static str {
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
mod tests;
