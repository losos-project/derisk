//! Where a document can be printed: on the computer's printers, and on the
//! network's, which CUPS makes a queue for when one is asked about.

use std::thread;

use super::{Printer, option::Setting};
use crate::admin::Program;

/// A printer that a print dialog offers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Destination {
    /// What CUPS's programs call it.
    queue: String,
    /// What people call it.
    name: String,
    /// Whether the computer has a queue for it, and not just the network.
    here: bool,
}

impl Destination {
    /// What CUPS's programs call it.
    #[must_use]
    pub const fn queue(&self) -> &str {
        self.queue.as_str()
    }

    /// What people call it.
    #[must_use]
    pub const fn name(&self) -> &str {
        self.name.as_str()
    }

    /// The computer's printers, and the queue this person prints to unless
    /// they pick another.
    #[must_use]
    pub fn here() -> (Vec<Self>, Option<String>) {
        let ask = |argv: &[&str]| Program::off_the_bus(argv).unwrap_or_default();
        // Exits with a failure when there are none.
        let listed = ask(&["lpstat", "-v"]);
        let found = thread::scope(|scope| {
            let asked = Printer::queues(&listed).map(|queue| {
                let said = scope.spawn(move || ask(&["lpoptions", "-p", queue]));
                (queue, said)
            });
            let asked: Vec<_> = asked.collect();
            let found = asked.into_iter().map(|(queue, said)| Self {
                queue: queue.to_owned(),
                name: Printer::read(queue, &said.join().unwrap_or_default()).name,
                here: true,
            });
            found.collect()
        });
        (found, Printer::default_queue(&ask(&["lpstat", "-d"])))
    }

    /// The printers on the network that are not in `known`. They have a few
    /// seconds to answer.
    #[must_use]
    pub fn nearby(known: &[Self]) -> Vec<Self> {
        let listed = Program::english(&["lpstat", "-l", "-e"], &[]);
        let mut found = Self::read(&listed.unwrap_or_default());
        found.retain(|found| known.iter().all(|known| known.queue != found.queue));
        found
    }

    /// The printers that `lpstat -l -e` lists and the computer has no queue
    /// of its own for, one on a line: `Office network none ipps://…`.
    #[must_use]
    pub fn read(listed: &str) -> Vec<Self> {
        let found = listed.lines().filter_map(|line| {
            let mut words = line.split_whitespace();
            let (queue, kind) = (words.next()?, words.next()?);
            // CUPS writes a name on the network with these for spaces.
            let name = queue.split('_').filter(|word| !word.is_empty());
            (kind != "permanent").then(|| Self {
                queue: queue.to_owned(),
                name: name.collect::<Vec<_>>().join(" "),
                here: false,
            })
        });
        found.collect()
    }

    /// What can be chosen about how it prints. CUPS asks a printer on the
    /// network, and makes the queue that `lp` prints to.
    #[must_use]
    pub fn settings(&self) -> Vec<Setting> {
        let argv = ["lpoptions", "-p", &self.queue, "-l"];
        let listed = if self.here {
            Program::off_the_bus(&argv)
        } else {
            Program::english(&argv, &[])
        };
        Setting::read(&listed.unwrap_or_default())
    }
}

#[cfg(test)]
mod tests;
