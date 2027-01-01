//! derisk's text in the language of the computer.
//!
//! The code holds the English text, and the English text is what a translation
//! is looked up by: `t!("Shut down")` is the German text once
//! `locales/*/de.toml` has a line `"Shut down" = "Herunterfahren"`, and the
//! English text until then. So nothing has a key to invent, a text that
//! changes counts as untranslated again, and tests read English.
//!
//! `CI` in losos-project/desktop fills the files in `locales/`; see
//! `docs/translations.md` there.

mod catalogue;
mod tag;

use std::fmt::Display;

pub use tag::Tag;

/// The text of derisk, in the language last given to [`Words::speak`].
pub struct Words;

impl Words {
    /// Has every text from now on be in the language of `locale`, as
    /// locale.conf writes it: `de_AT.UTF-8`.
    pub fn speak(locale: &str) {
        rust_i18n::set_locale(Tag::of(locale).as_str());
    }

    /// Speaks the language this program was started in.
    pub fn speak_environment() {
        if let Some(locale) = Tag::environment() {
            Self::speak(&locale);
        }
    }

    /// `english` in the language spoken, or as it is if nobody translated it.
    #[must_use]
    pub fn of(english: &'static str) -> &'static str {
        Self::known(english).unwrap_or(english)
    }

    /// The translation of a text that is only known while running, such as one
    /// a plugin asks for. `None` if it is to be shown as it is.
    #[must_use]
    pub fn known(english: &str) -> Option<&'static str> {
        catalogue::Catalogue::find(&rust_i18n::locale(), english)
    }

    /// `english` in the language spoken, with a value for each `%{name}`.
    #[must_use]
    pub fn filled(english: &'static str, values: &[(&str, &dyn Display)]) -> String {
        let names: Vec<&str> = values.iter().map(|(name, _)| *name).collect();
        let values: Vec<String> = values.iter().map(|(_, value)| value.to_string()).collect();
        rust_i18n::replace_patterns(Self::of(english), &names, &values)
    }
}

/// The text in the language spoken: a `&'static str`, or a `String` when it
/// has values to put in, as in `t!("Delete %{name}?", name = file.name())`.
#[macro_export]
macro_rules! t {
    ($english:literal $(,)?) => {
        $crate::Words::of($english)
    };
    ($english:literal, $($name:ident $(= $value:expr)?),+ $(,)?) => {{
        // Bound, so that the values are not held across an `await`.
        let text = $crate::Words::filled(
            $english,
            &[$((::core::stringify!($name), &$crate::value!($name $(= $value)?))),+],
        );
        text
    }};
}

/// A value of [`t!`]: the one given, or the variable of that name.
#[doc(hidden)]
#[macro_export]
macro_rules! value {
    ($name:ident) => {
        $name
    };
    ($name:ident = $value:expr) => {
        $value
    };
}

/// English text that is translated where it is shown, with [`Words::of`]: for
/// constants, which are made before a language is known.
#[macro_export]
macro_rules! mark {
    ($english:literal) => {
        $english
    };
}

#[cfg(test)]
mod tests;
