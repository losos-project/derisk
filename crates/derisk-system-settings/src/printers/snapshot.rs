//! What CUPS says of the computer's printers at one moment.

use std::thread;

use super::{Printer, option::Setting, queue::Job};
use crate::admin::Program;

/// What was last read from CUPS.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Snapshot {
    /// Whether this computer can print at all.
    pub running: bool,
    /// Every printer, in CUPS's order.
    pub printers: Vec<Printer>,
    /// The queue this person prints to unless they pick another.
    pub default: Option<String>,
    /// Everything that waits to be printed.
    pub jobs: Vec<Job>,
}

impl Snapshot {
    /// Asks CUPS. Where Avahi runs, its programs listen to the network for a
    /// second each, so every printer is asked about at once.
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
                .map(|(queue, said, list)| Printer {
                    settings: Setting::read(&list.join().unwrap_or_default()),
                    ..Printer::read(queue, &said.join().unwrap_or_default())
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
        Program::english(argv, &[]).unwrap_or_default()
    }

    /// Shows that `queue` prints with `keyword` at its choice `pick`, which
    /// CUPS is told at the same time.
    pub(super) fn choose(&mut self, queue: &str, keyword: &str, pick: usize) {
        let printers = self.printers.iter_mut().filter(|of| of.queue == queue);
        let mut settings = printers.flat_map(|printer| &mut printer.settings);
        if let Some(setting) = settings.find(|setting| setting.keyword == keyword) {
            setting.chosen = Some(pick);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_shows_before_cups_has_answered() {
        let printer = |queue| Printer {
            settings: Setting::read("Duplex/Duplex: *None DuplexNoTumble\n"),
            ..Printer::read(queue, "")
        };
        let mut now = Snapshot {
            printers: vec![printer("Attic"), printer("Office")],
            ..Snapshot::default()
        };
        now.choose("Office", "Duplex", 1);
        let chosen = now.printers.iter().map(|of| of.settings[0].chosen);
        assert!(chosen.eq([Some(0), Some(1)]));
    }
}
