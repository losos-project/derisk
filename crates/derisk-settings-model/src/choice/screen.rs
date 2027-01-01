//! The screens' state: the options in the order drawn for them, and a browser
//! being installed.

use derisk_words::t;
use std::{path::PathBuf, sync::mpsc::Receiver};

use super::{Browser, SearchEngine, application_dirs, browsers, flatpak::Flatpak};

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

/// A browser being installed.
#[derive(Debug)]
struct Install {
    /// Its desktop file ID.
    id: String,
    done: Receiver<Result<(), String>>,
}

/// The screens' state: the lists in the order they are shown, and any
/// install in progress.
#[derive(Debug)]
pub struct ChoiceUi {
    dirs: Vec<PathBuf>,
    browsers: Vec<Browser>,
    /// Those that flatpak can install, once it has said.
    offered: Vec<Browser>,
    offers: Receiver<Vec<Browser>>,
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
            offered: Vec::new(),
            offers: Flatpak::default().apart(Flatpak::browsers),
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
        self.offer();
        shuffle(&mut self.browsers, seed());
    }

    /// Adds the browsers that are not installed, after those shown already.
    fn offer(&mut self) {
        let shown = self.browsers.len();
        let there = |other: &Browser| self.browsers.iter().any(|b| b.id == other.id);
        let more: Vec<_> = self.offered.iter().filter(|b| !there(b)).cloned().collect();
        self.browsers.extend(more);
        shuffle(&mut self.browsers[shown..], seed());
    }

    /// Starts installing the browser `id`: for everyone, or else for this
    /// person alone.
    pub fn install(&mut self, id: &str) {
        let mut browsers = self.browsers.iter();
        let Some(remote) = browsers.find(|b| b.id == id).and_then(|b| b.remote.clone()) else {
            return;
        };
        let app = id.trim_end_matches(".desktop").to_owned();
        self.install = Some(Install {
            id: id.to_owned(),
            done: Flatpak::default().apart(move |flatpak| flatpak.install(&remote, &app)),
        });
        self.status = Some(t!("Installing…").into());
    }

    /// Checks on flatpak. Returns the desktop ID of a browser that has just
    /// finished installing.
    pub fn poll(&mut self) -> Option<String> {
        if let Ok(offered) = self.offers.try_recv() {
            self.offered = offered;
            self.offer();
        }
        let done = self.install.as_ref()?.done.try_recv().ok()?;
        let Install { id, .. } = self.install.take()?;
        match done {
            Ok(()) => {
                self.status = Some(t!("Installed").into());
                self.rescan();
                Some(id)
            }
            Err(why) => {
                let why = why.trim_end_matches('.');
                self.status = Some(t!("Install failed: %{why}. Try again from the Store.", why));
                None
            }
        }
    }

    /// The desktop ID of the browser being installed.
    #[must_use]
    pub fn installing(&self) -> Option<&str> {
        self.install.as_ref().map(|install| install.id.as_str())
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
