//! The person's language, for picking translations.

/// The person's language, as gettext reads it, for picking translations.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Language {
    /// The full locale name without its encoding: `pt_BR`, `de`.
    full: String,
    /// Its language alone: `pt`, `de`.
    language: String,
}

/// The session's locale name, `pt_BR.UTF-8` or `de`, from the variables
/// gettext reads, in its order; empty when none is set.
#[must_use]
pub fn session_locale() -> String {
    let value = ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|name| derisk_sys::env::var(name).ok())
        .find(|value| !value.is_empty())
        .unwrap_or_default();
    // LANGUAGE is a colon-separated list; the first is the one wanted.
    value.split(':').next().unwrap_or_default().to_owned()
}

impl Language {
    /// From `LANGUAGE`, `LC_ALL`, `LC_MESSAGES` or `LANG`, the first set.
    /// `C` and `POSIX` mean untranslated.
    #[must_use]
    pub fn from_env() -> Self {
        Self::new(&session_locale())
    }

    /// From a locale name such as `pt_BR.UTF-8` or `de`.
    #[must_use]
    pub fn new(locale: &str) -> Self {
        let full = locale
            .split(['.', '@'])
            .next()
            .unwrap_or_default()
            .to_owned();
        if full.is_empty() || full == "C" || full == "POSIX" {
            return Self::default();
        }
        let language = full.split(['_', '-']).next().unwrap_or_default().to_owned();
        Self { full, language }
    }

    /// How well an `xml:lang` value fits: 0 for untranslated text, which
    /// every language falls back to, then 1 for the language alone and 2 for
    /// the exact locale. `None` for any other language.
    pub(super) fn fit(&self, lang: Option<&str>) -> Option<u8> {
        match lang {
            None => Some(0),
            // An English "translation" is the untranslated text again.
            Some(lang) if self.language.is_empty() => (lang == "en" || lang == "C").then_some(0),
            Some(lang) if lang.replace('-', "_") == self.full => Some(2),
            Some(lang) if lang == self.language => Some(1),
            Some(_) => None,
        }
    }
}
