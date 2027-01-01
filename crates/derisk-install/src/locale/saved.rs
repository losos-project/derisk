//! The language systemd-localed saved.

use super::output;

/// The language, and any `LC_*` beside it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SavedLocale {
    variables: Vec<String>,
}

impl SavedLocale {
    /// The one saved on this computer, or none when nothing was saved. localed
    /// tells systemd each time it saves one, for the services that start then.
    #[must_use]
    pub fn read() -> Self {
        Self::parse(&output(&["systemctl", "show-environment", "--no-pager"]))
    }

    /// Reads `NAME=value` lines, as locale.conf and systemctl write them. A
    /// value may be in quotes.
    #[must_use]
    pub fn parse(conf: &str) -> Self {
        let variables = conf
            .lines()
            .filter_map(|line| line.trim().split_once('='))
            .filter(|(name, _)| matches!(*name, "LANG" | "LANGUAGE") || name.starts_with("LC_"))
            .map(|(name, value)| (name, value.trim_matches(['"', '\''])))
            .filter(|(_, value)| !value.is_empty())
            .map(|(name, value)| format!("{name}={value}"))
            .collect();
        Self { variables }
    }

    /// The variables a program is given to speak it, as `NAME=value`.
    #[must_use]
    pub fn environment(&self) -> &[String] {
        &self.variables
    }
}
