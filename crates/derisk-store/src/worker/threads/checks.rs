//! Asking which apps have an update waiting, apart from the orders.
//!
//! flatpak asks every remote for it, and with a network that stalls it waits
//! for minutes. Each check has a thread of its own, so neither an order nor
//! the next check waits for it. The next one ends it, and has a higher
//! number, so an answer already on its way is dropped.

use std::sync::Arc;

use crossbeam_channel::Sender;

use super::super::Event;
use super::computer::Computer;
use crate::flatpak::{Flatpak, Stop, Stops, UPDATES};

/// The checks for updates.
pub(super) struct Checks {
    flatpak: Arc<dyn Flatpak>,
    events: Sender<Event>,
    computer: Computer,
    stops: Stops,
}

impl Checks {
    pub(super) fn new(
        flatpak: Arc<dyn Flatpak>,
        events: Sender<Event>,
        computer: Computer,
        stops: Stops,
    ) -> Self {
        Self {
            flatpak,
            events,
            computer,
            stops,
        }
    }

    /// Checks on a thread of its own, which sends the answer.
    pub(super) fn ask(&self) {
        let (check, stop) = self.next();
        let spawned = std::thread::Builder::new()
            .name("derisk-store-updates".into())
            .spawn(move || check.run(&stop));
        if let Err(error) = spawned {
            tracing::error!(%error, "cannot start the check for updates");
        }
    }

    /// Checks on this thread for an order, which `stop` calls off, sends
    /// the answer and returns it too.
    pub(super) fn wait(&self, stop: &Stop) -> Result<Vec<String>, String> {
        self.next().0.run(stop)
    }

    /// Something else that the next check calls off.
    pub(super) fn until_next(&self) -> Stop {
        self.stops.next()
    }

    /// The next check, with what calls it off. It calls off those before.
    fn next(&self) -> (Check, Stop) {
        self.stops.stop();
        let stop = self.stops.next();
        let check = Check {
            flatpak: self.flatpak.clone(),
            events: self.events.clone(),
            computer: self.computer.clone(),
            asked: stop.number(),
        };
        (check, stop)
    }
}

/// One check, the `asked`th.
struct Check {
    flatpak: Arc<dyn Flatpak>,
    events: Sender<Event>,
    computer: Computer,
    asked: u64,
}

impl Check {
    fn run(self, stop: &Stop) -> Result<Vec<String>, String> {
        let updates = self
            .flatpak
            .run(&UPDATES, stop, &mut |_| {})
            .map(|out| Self::ids(&out))
            .map_err(|error| self.computer.told(error));
        // One that was called off knows nothing.
        if !stop.asked() {
            let _ = self.events.send(Event::Updates {
                asked: self.asked,
                updates: updates.clone(),
            });
        }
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
