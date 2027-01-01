//! Every translation in `locales/`, built into the program.

use std::borrow::Cow;

rust_i18n::i18n!("../../locales");

/// The translations.
pub struct Catalogue;

impl Catalogue {
    /// What `english` is in `locale`, or in its language without the country.
    pub fn find(locale: &str, english: &str) -> Option<&'static str> {
        if locale.starts_with("en") {
            return None;
        }
        match _rust_i18n_try_translate(locale, english)? {
            Cow::Borrowed(text) => Some(text),
            // Only translations loaded while running are owned, and there are none.
            Cow::Owned(_) => None,
        }
    }

    /// Every translation there is: its language, the English text and the text.
    #[cfg(test)]
    pub fn all() -> Vec<(String, String, String)> {
        let catalogue = _rust_i18n_backend();
        _rust_i18n_available_locales()
            .into_iter()
            .flat_map(|language| {
                let texts = catalogue.messages_for_locale(&language).unwrap_or_default();
                texts.into_iter().map(move |(english, text)| {
                    (
                        language.to_string(),
                        english.into_owned(),
                        text.into_owned(),
                    )
                })
            })
            .collect()
    }
}
