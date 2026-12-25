//! Asking which apps have an update waiting, apart from the orders.
//!
//! flatpak asks Flathub for it, and with a network that stalls it waits
//! for minutes. Each check has a thread of its own, so neither an order nor
//! the next check waits for it, and a number, so its answer is dropped once
//! a later check has answered.

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use crossbeam_channel::Sender;

use super::super::Event;
use crate::{
    flatpak::{Flatpak, UPDATES},
    unfetched::Unfetched,
};

/// The checks for updates.
pub(super) struct Checks {
    flatpak: Arc<dyn Flatpak>,
    events: Sender<Event>,
    asked: AtomicU64,
}

impl Checks {
    pub(super) fn new(flatpak: Arc<dyn Flatpak>, events: Sender<Event>) -> Self {
        Self {
            flatpak,
            events,
            asked: AtomicU64::new(0),
        }
    }

    /// Checks on a thread of its own, which sends the answer.
    pub(super) fn ask(&self) {
        let check = self.next();
        let spawned = std::thread::Builder::new()
            .name("derisk-store-updates".into())
            .spawn(move || check.run());
        if let Err(error) = spawned {
            tracing::error!(%error, "cannot start the check for updates");
        }
    }

    /// Checks on this thread, sends the answer and returns it too.
    pub(super) fn wait(&self) -> Result<Vec<String>, String> {
        self.next().run()
    }

    fn next(&self) -> Check {
        Check {
            flatpak: self.flatpak.clone(),
            events: self.events.clone(),
            asked: self.asked.fetch_add(1, Ordering::Relaxed) + 1,
        }
    }
}

/// One check, the `asked`th.
struct Check {
    flatpak: Arc<dyn Flatpak>,
    events: Sender<Event>,
    asked: u64,
}

impl Check {
    fn run(self) -> Result<Vec<String>, String> {
        let updates = self
            .flatpak
            .run(&UPDATES, &mut |_| {})
            .map(|out| Self::ids(&out))
            .map_err(|error| Unfetched::from(error).told());
        let _ = self.events.send(Event::Updates {
            asked: self.asked,
            updates: updates.clone(),
        });
        updates
    }

    /// The IDs in what `remote-ls` printed, one on each line.
    fn ids(out: &str) -> Vec<String> {
        let ids = out.lines().map(str::trim).filter(|line| !line.is_empty());
        let mut ids: Vec<String> = ids.map(str::to_owned).collect();
        ids.dedup();
        ids
    }
}
