//! What CUPS says of the computer's printers at one moment.

use std::thread;

use super::{Printer, option::Setting, queue::Job};
use crate::admin::Program;

/// What was last read from CUPS.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Snapshot {
    /// Whether this computer can print at all.
    running: bool,
    /// Every printer, in CUPS's order.
    printers: Vec<Printer>,
    /// The queue this person prints to unless they pick another.
    default: Option<String>,
    /// Everything that waits to be printed.
    jobs: Vec<Job>,
}

impl Snapshot {
    /// Whether this computer can print at all.
    #[must_use]
    pub const fn running(&self) -> bool {
        self.running
    }

    /// Every printer, in CUPS's order.
    #[must_use]
    pub const fn printers(&self) -> &[Printer] {
        self.printers.as_slice()
    }

    /// The queue this person prints to unless they pick another.
    #[must_use]
    pub fn default_queue(&self) -> Option<&str> {
        self.default.as_deref()
    }

    /// Everything that waits to be printed.
    #[must_use]
    pub const fn jobs(&self) -> &[Job] {
        self.jobs.as_slice()
    }

    /// Asks CUPS, about every printer at once. Its programs would ask Avahi
    /// too, and show what the network says of a printer in place of how it is.
    pub(super) fn read() -> Self {
        if !Self::ask(&["lpstat", "-r"]).contains("is running") {
            return Self::default();
        }
        // Exits with a failure when there are none.
        let listed = Self::ask(&["lpstat", "-v"]);
        let printers = thread::scope(|scope| {
            let asked: Vec<_> = Printer::queues(&listed)
                .map(|queue| {
                    let list = scope.spawn(move || Self::ask(&["lpoptions", "-p", queue, "-l"]));
                    let said = scope.spawn(move || Self::ask(&["lpoptions", "-p", queue]));
                    (queue, said, list)
                })
                .collect();
            asked
                .into_iter()
                .filter_map(|(queue, said, list)| {
                    let said = said.join().unwrap_or_default();
                    Printer::added(&said).then(|| Printer {
                        settings: Setting::read(&list.join().unwrap_or_default()),
                        ..Printer::read(queue, &said)
                    })
                })
                .collect()
        });
        Self {
            running: true,
            printers,
            default: Printer::default_queue(&Self::ask(&["lpstat", "-d"])),
            jobs: Job::read(
                &Self::ask(&["lpstat", "-o"]),
                &Self::ask(&["lpq", "-a", "-l"]),
            ),
        }
    }

    fn ask(argv: &[&str]) -> String {
        Program::off_the_bus(argv).unwrap_or_default()
    }

    /// Shows that `queue` prints with `keyword` at its choice `pick`, which
    /// CUPS is told at the same time.
    pub(super) fn choose(&mut self, queue: &str, keyword: &str, pick: usize) {
        let printers = self.printers.iter_mut().filter(|of| of.queue == queue);
        let mut settings = printers.flat_map(|printer| &mut printer.settings);
        if let Some(setting) = settings.find(|setting| setting.keyword() == keyword) {
            setting.choose(pick);
        }
    }
}

#[cfg(test)]
mod tests;
