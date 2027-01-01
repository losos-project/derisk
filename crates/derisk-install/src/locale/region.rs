//! Which language and country a locale is for, in the codes other lists use.

use std::process::{Command, Stdio};

/// A locale's language and country.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Region {
    /// The language's ISO 639 code of three letters, such as `slk`.
    pub language: String,
    /// The country's ISO 3166 code, such as `SK`.
    pub country: String,
}

impl Region {
    /// The region of `locale`, which glibc's own data says. Empty for a
    /// locale that is not installed.
    #[must_use]
    pub fn of(locale: &str) -> Self {
        Command::new("locale")
            .args(["lang_term", "country_ab2"])
            .env("LC_ALL", locale)
            .stderr(Stdio::null())
            .output()
            .map(|o| Self::parse(&String::from_utf8_lossy(&o.stdout)))
            .unwrap_or_default()
    }

    /// Reads `locale lang_term country_ab2`: a line for each.
    #[must_use]
    pub fn parse(output: &str) -> Self {
        let mut lines = output.lines().map(|line| line.trim().to_owned());
        Self {
            language: lines.next().unwrap_or_default(),
            country: lines.next().unwrap_or_default(),
        }
    }
}
