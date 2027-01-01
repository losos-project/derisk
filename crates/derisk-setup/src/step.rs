//! The setup's pages, in order.

use derisk_words::t;

/// One page of the setup, in order.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Step {
    /// The language, on the welcome page.
    Language,
    /// The keyboard layout, with a field to try it in.
    Keyboard,
    /// The time zone.
    TimeZone,
    /// Wired status and Wi-Fi.
    Network,
    /// The first account.
    Account,
    /// Saving everything and creating the account.
    Applying,
}

impl Step {
    /// The pages someone moves through with Back and Next.
    pub const PAGES: [Step; 5] = [
        Step::Language,
        Step::Keyboard,
        Step::TimeZone,
        Step::Network,
        Step::Account,
    ];

    /// The page's heading.
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Step::Language => t!("Welcome"),
            Step::Keyboard => t!("Keyboard"),
            Step::TimeZone => t!("Time zone"),
            Step::Network => t!("Network"),
            Step::Account => t!("Your account"),
            Step::Applying => t!("Setting up"),
        }
    }

    /// The line under the heading.
    #[must_use]
    pub fn subtitle(self) -> &'static str {
        match self {
            Step::Language => t!("Choose your language."),
            Step::Keyboard => t!("Choose a keyboard layout, and try it below."),
            Step::TimeZone => t!("Search for your city or region."),
            Step::Network => t!("Connect now, or later from the desktop."),
            Step::Account => t!("This account can install apps and change system settings."),
            Step::Applying => t!("Saving your choices and creating your account."),
        }
    }

    /// The page after this one.
    #[must_use]
    pub fn next(self) -> Step {
        let i = Self::PAGES.iter().position(|s| *s == self);
        match i {
            Some(i) if i + 1 < Self::PAGES.len() => Self::PAGES[i + 1],
            _ => Step::Applying,
        }
    }

    /// The page before this one, if any.
    #[must_use]
    pub fn back(self) -> Option<Step> {
        let i = Self::PAGES.iter().position(|s| *s == self)?;
        i.checked_sub(1).map(|i| Self::PAGES[i])
    }

    /// Where this page is among [`Step::PAGES`], for the progress dots.
    #[must_use]
    pub fn index(self) -> usize {
        Self::PAGES
            .iter()
            .position(|s| *s == self)
            .unwrap_or(Self::PAGES.len())
    }
}
