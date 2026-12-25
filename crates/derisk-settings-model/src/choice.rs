//! The browser and search engine choice screens, and the policy that shows
//! them.
//!
//! These are the screens the EU's Digital Markets Act requires of an
//! operating system with 45 million monthly active users in the EU, for its
//! users in the EEA (Art. 6(3)). Both stay hidden until a policy file says
//! otherwise. The OS writes it: on LosOS a daily ping counts active users,
//! and the answer turns the screens on once the EU count is past the line
//! and the person is in the EEA. derisk only reads
//! `$XDG_STATE_HOME/derisk/policy.conf`:
//!
//! ```text
//! choice_screens.browser = true
//! choice_screens.search = true
//! ```
//!
//! Once on, the screens open at login until the person has chosen, and stay
//! under Settings, Default apps.
//! Neither screen has a preselected or highlighted option, and both list
//! their options in a new random order each time they are built, which is
//! what a fair choice screen has to do.
//!
//! The choice is kept in [`Defaults`]. The browser also goes into
//! `$XDG_CONFIG_HOME/mimeapps.list` ([`apply_browser`]), which is what every
//! app that opens a link reads; the search engine is what the command
//! palette's web search uses.
//!
//! ```
//! use derisk_settings_model::choice::{Policy, SearchEngine};
//!
//! let policy = Policy::parse("choice_screens.browser = true\n");
//! assert!(policy.browser && !policy.search);
//! assert_eq!(
//!     SearchEngine::DuckDuckGo.url("rust & wasm"),
//!     "https://duckduckgo.com/?q=rust+%26+wasm"
//! );
//! ```

mod browsers;
mod install;
mod mimeapps;
mod screen;
mod search_engine;

use std::path::{Path, PathBuf};

use derisk_sys::fs;

use crate::model::Defaults;

pub use browsers::{Browser, FLATHUB_BROWSERS, application_dirs, browsers, parse_browser};
pub use mimeapps::{apply_browser, mimeapps_path, with_default_browser};
pub use screen::{ChoiceUi, shuffle};
pub use search_engine::SearchEngine;

/// Which choice screens are on.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Policy {
    /// The browser choice screen.
    pub browser: bool,
    /// The search engine choice screen.
    pub search: bool,
}

impl Policy {
    /// Reads `key = value` lines. Anything but `true` is off, so a missing,
    /// partial or garbled file hides the screens.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let mut policy = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let on = value.trim() == "true";
            match key.trim() {
                "choice_screens.browser" => policy.browser = on,
                "choice_screens.search" => policy.search = on,
                _ => {}
            }
        }
        policy
    }

    /// The policy at [`policy_path`]; all off when there is none.
    pub fn load() -> Self {
        policy_path()
            .and_then(|path| fs::read_to_string(path).ok())
            .map_or_else(Self::default, |text| Self::parse(&text))
    }

    /// Whether either screen is on.
    #[must_use]
    pub fn any(self) -> bool {
        self.browser || self.search
    }

    /// Whether a screen is on and still waiting for a choice in `defaults`,
    /// which is when the session opens it at login.
    #[must_use]
    pub fn unanswered(self, defaults: &Defaults) -> bool {
        (self.browser && defaults.browser.is_empty()) || (self.search && defaults.search.is_none())
    }
}

/// `$XDG_STATE_HOME/derisk/policy.conf`, falling back to `~/.local/state`.
pub fn policy_path() -> Option<PathBuf> {
    let state = derisk_sys::env::var_os("XDG_STATE_HOME")
        .filter(|dir| Path::new(dir).is_absolute())
        .map(PathBuf::from)
        .or_else(|| derisk_sys::env::var_os("HOME").map(|h| Path::new(&h).join(".local/state")))?;
    Some(state.join("derisk").join("policy.conf"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_garbled_policy_hides_the_screens() {
        assert_eq!(Policy::parse(""), Policy::default());
        assert_eq!(
            Policy::parse("choice_screens.browser = yes\n"),
            Policy::default()
        );
        let both = Policy::parse("choice_screens.browser = true\nchoice_screens.search=true");
        assert!(both.browser && both.search);
    }

    #[test]
    fn unanswered_only_counts_screens_that_are_on() {
        let mut defaults = Defaults::default();
        assert!(!Policy::default().unanswered(&defaults));
        let browser = Policy {
            browser: true,
            search: false,
        };
        assert!(browser.unanswered(&defaults));
        defaults.browser = "org.mozilla.firefox.desktop".into();
        assert!(!browser.unanswered(&defaults));
        let both = Policy {
            browser: true,
            search: true,
        };
        assert!(both.unanswered(&defaults));
        defaults.search = Some(SearchEngine::Qwant);
        assert!(!both.unanswered(&defaults));
    }
}
