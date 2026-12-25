//! The screens' state: the options in the order drawn for them, and a browser
//! being installed.

use std::path::PathBuf;

use super::{Browser, SearchEngine, application_dirs, browsers, install::Install};

/// Puts `items` in an order drawn from `seed` (xorshift and Fisher-Yates:
/// fair enough for a list of ten, and no dependency for it).
pub fn shuffle<T>(items: &mut [T], seed: u64) {
    let mut state = seed | 1;
    for i in (1..items.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let other = usize::try_from(state % (i as u64 + 1)).unwrap_or(i);
        items.swap(i, other);
    }
}

fn seed() -> u64 {
    derisk_sys::time::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or_default())
}

/// The screens' state: the lists in the order they are shown, and any
/// install in progress.
#[derive(Debug)]
pub struct ChoiceUi {
    dirs: Vec<PathBuf>,
    browsers: Vec<Browser>,
    engines: Vec<SearchEngine>,
    install: Option<Install>,
    status: Option<String>,
}

impl Default for ChoiceUi {
    fn default() -> Self {
        Self::with_dirs(application_dirs())
    }
}

impl ChoiceUi {
    /// Reads browsers from `dirs` instead of the standard places.
    #[must_use]
    pub fn with_dirs(dirs: Vec<PathBuf>) -> Self {
        let mut engines = SearchEngine::ALL.to_vec();
        shuffle(&mut engines, seed());
        let mut ui = Self {
            dirs,
            browsers: Vec::new(),
            engines,
            install: None,
            status: None,
        };
        ui.rescan();
        ui
    }

    /// The browsers in the order shown.
    #[must_use]
    pub fn browsers(&self) -> &[Browser] {
        &self.browsers
    }

    /// The engines in the order shown.
    #[must_use]
    pub fn engines(&self) -> &[SearchEngine] {
        &self.engines
    }

    /// The latest install message.
    #[must_use]
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// Re-reads the installed browsers and draws a new order.
    pub fn rescan(&mut self) {
        self.browsers = browsers(&self.dirs);
        shuffle(&mut self.browsers, seed());
    }

    /// Starts installing `flathub` from Flathub: system-wide first, then for
    /// this user alone from the app's flatpakref (no remote needed).
    pub fn install(&mut self, flathub: &'static str, user: bool) {
        self.install = Some(Install::start(flathub, user));
        self.status = Some("Installing…".into());
    }

    /// Checks on an install. Returns the desktop ID of a browser that has
    /// just finished installing.
    pub fn poll(&mut self) -> Option<String> {
        let done = self.install.as_ref()?.poll()?;
        let Install { flathub, user, .. } = self.install.take()?;
        match done {
            Ok(()) => {
                self.status = Some("Installed".into());
                self.rescan();
                return Some(format!("{flathub}.desktop"));
            }
            Err(_) if !user => self.install(flathub, true),
            Err(why) => {
                let why = why.trim_end_matches('.');
                self.status = Some(format!("Install failed: {why}. Try again from the Store."));
            }
        }
        None
    }

    /// The Flathub ID being installed.
    #[must_use]
    pub fn installing(&self) -> Option<&'static str> {
        self.install.as_ref().map(|i| i.flathub)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shuffling_keeps_every_item() {
        let mut items: Vec<u32> = (0..10).collect();
        shuffle(&mut items, 12345);
        let mut sorted = items.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..10).collect::<Vec<_>>());
        let mut other: Vec<u32> = (0..10).collect();
        shuffle(&mut other, 54321);
        assert_ne!(items, other);
    }
}
