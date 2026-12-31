//! Where the system says what it does with what it knows about a person.

use std::fs;

/// The address of the system's privacy policy, from os-release's
/// `PRIVACY_POLICY_URL`. The system has one where it can count computers.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Notice(Option<String>);

impl Notice {
    /// The one in an os-release file's text. Only an https address is taken.
    #[must_use]
    pub fn of(release: &str) -> Self {
        let mut values = release
            .lines()
            .filter_map(|line| line.strip_prefix("PRIVACY_POLICY_URL="));
        let address = values
            .next_back()
            .map(|value| value.trim().trim_matches(['"', '\'']));
        Self(
            address
                .filter(|address| address.starts_with("https://"))
                .map(str::to_owned),
        )
    }

    /// This system's. Flatpak has the computer's file in a place of its own.
    #[must_use]
    pub fn read() -> Self {
        let files = ["/run/host/os-release", "/etc/os-release"];
        let release = files.iter().find_map(|file| fs::read_to_string(file).ok());
        Self::of(&release.unwrap_or_default())
    }

    /// The address, if there is one.
    #[must_use]
    pub fn address(&self) -> Option<&str> {
        self.0.as_deref()
    }
}
