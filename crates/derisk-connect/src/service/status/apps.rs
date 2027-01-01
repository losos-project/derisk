//! How many apps have an update.

use std::{
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use super::Status;

/// Counts the apps with an update, once an hour: what there is changes
/// rarely. Flatpak may wait for the network for minutes, so it is asked on a
/// thread of its own and a phone hears the rest meanwhile.
pub(super) struct AppUpdates {
    ask: fn() -> Option<usize>,
    asked: Option<Instant>,
    asking: Option<JoinHandle<Option<usize>>>,
    count: Option<usize>,
}

impl AppUpdates {
    /// Nothing is counted yet. `ask` counts.
    pub(super) const fn new(ask: fn() -> Option<usize>) -> Self {
        Self {
            ask,
            asked: None,
            asking: None,
            count: None,
        }
    }

    /// The newest count there is, without waiting for one.
    pub(super) fn latest(&mut self) -> Option<usize> {
        if let Some(asking) = self.asking.take_if(|asking| asking.is_finished()) {
            self.count = asking.join().ok().flatten();
        }
        let hour = Duration::from_hours(1);
        let recent = self.asked.is_some_and(|at| at.elapsed() < hour);
        if self.asking.is_none() && !recent {
            self.asked = Some(Instant::now());
            self.asking = Some(thread::spawn(self.ask));
        }
        self.count
    }

    /// What Flatpak says.
    pub(super) fn listed() -> Option<usize> {
        let listed = Status::stdout(&[
            "flatpak",
            "remote-ls",
            "--updates",
            "--app",
            "--cached",
            "--columns=application",
        ]);
        listed.map(|apps| Self::count(&apps))
    }

    /// How many apps are in `listed`, where one from two places is twice.
    fn count(listed: &str) -> usize {
        let mut apps: Vec<&str> = listed.lines().map(str::trim).collect();
        apps.retain(|app| !app.is_empty());
        apps.sort_unstable();
        apps.dedup();
        apps.len()
    }
}

#[cfg(test)]
mod tests;
