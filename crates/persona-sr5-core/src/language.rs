//! The language that texts for the player are in. Each thread has one of its own, English until
//! told otherwise, so that an agent's answer or a play sheet can differ from the app.

use std::cell::Cell;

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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn it_changes_only_for_the_work() {
        let used = Language::German.during(|| {
            let inner = Language::English.during(Language::in_use);
            (Language::in_use(), inner)
        });
        assert_eq!(used, (Language::German, Language::English));
        std::panic::catch_unwind(|| Language::German.during(|| panic!("on purpose"))).unwrap_err();
        assert_eq!(Language::in_use(), Language::English);
    }
}
