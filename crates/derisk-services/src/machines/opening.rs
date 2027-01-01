//! The apps on their way in machines, from being asked for until the guest
//! has started them, or could not, and the windows they are to open.

use derisk_words::t;
use std::time::{Duration, Instant};

use derisk_machines::GuestApp;

/// How long after an app has started its first window still counts as the
/// one the person asked for: a large app takes a while to draw one.
const WINDOW_WAIT: Duration = Duration::from_secs(20);

/// What the ordering thread hears back.
#[derive(Debug, Eq, PartialEq)]
pub(super) enum Heard {
    /// The apps a machine has.
    Apps(String, Vec<GuestApp>),
    /// An app has started in a machine.
    Opened { machine: String, app: String },
    /// An app could not be opened, and why.
    Failed {
        machine: String,
        app: String,
        why: String,
    },
    /// Something else the person asked of a machine failed.
    Refused(Failure),
    /// A machine's screen may be shown, and the command that does: polkit
    /// asks for no password first, or the person asked for the screen.
    Show(String, Vec<String>),
}

/// Something the person asked for that did not happen.
#[derive(Debug, Eq, PartialEq)]
pub struct Failure {
    /// What did not happen, such as "Maps could not start".
    pub summary: String,
    /// What went wrong.
    pub why: String,
}

/// An app asked for and not open yet.
struct Opening {
    machine: String,
    app: String,
    name: String,
}

/// A window the person asked for, by opening an app or a screen.
struct Expected {
    machine: String,
    /// The app, or nothing for the machine's screen.
    app: String,
    /// Until when it counts; `None` while its app has not started yet.
    until: Option<Instant>,
}

/// The apps asked for and not open yet, oldest first.
#[derive(Default)]
pub(super) struct Openings {
    waiting: Vec<Opening>,
    expected: Vec<Expected>,
    failures: Vec<Failure>,
}

impl Openings {
    /// `app`, called `name`, was asked for in `machine`.
    pub(super) fn ask(&mut self, machine: &str, app: &str, name: &str) {
        self.waiting.push(Opening {
            machine: machine.to_owned(),
            app: app.to_owned(),
            name: name.to_owned(),
        });
        self.expected.push(Expected {
            machine: machine.to_owned(),
            app: app.to_owned(),
            until: None,
        });
    }

    /// `machine`'s screen is opening, which has a window too.
    pub(super) fn screen(&mut self, machine: &str, now: Instant) {
        self.expected.push(Expected {
            machine: machine.to_owned(),
            app: String::new(),
            until: Some(now + WINDOW_WAIT),
        });
    }

    /// Whether the window `machine` just opened is one the person asked
    /// for. Each ask answers for one window.
    pub(super) fn take_expected(&mut self, machine: &str, now: Instant) -> bool {
        self.expected
            .retain(|e| e.until.is_none_or(|until| now < until));
        let found = self.expected.iter().position(|e| e.machine == machine);
        found.map(|i| self.expected.remove(i)).is_some()
    }

    /// The oldest ask for `app` in `machine` is over: `failed` says why, if
    /// it did.
    pub(super) fn over(&mut self, machine: &str, app: &str, failed: Option<String>, now: Instant) {
        let found = self
            .waiting
            .iter()
            .position(|o| o.machine == machine && o.app == app);
        if let Some(found) = found {
            let name = self.waiting.remove(found).name;
            let expected = |e: &Expected| e.machine == machine && e.app == app && e.until.is_none();
            if let Some(i) = self.expected.iter().position(expected) {
                if failed.is_some() {
                    self.expected.remove(i);
                } else {
                    self.expected[i].until = Some(now + WINDOW_WAIT);
                }
            }
            self.failures.extend(failed.map(|why| Failure {
                summary: t!("%{name} could not start", name),
                why,
            }));
        }
    }

    /// The names of the apps on their way, each once.
    pub(super) fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.waiting.iter().map(|o| o.name.clone()).collect();
        names.dedup();
        names
    }

    /// Something else asked of a machine did not happen.
    pub(super) fn refused(&mut self, failure: Failure) {
        self.failures.push(failure);
    }

    /// What did not happen since this was last asked.
    pub(super) fn take_failures(&mut self) -> Vec<Failure> {
        std::mem::take(&mut self.failures)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_is_on_its_way_until_it_opens_or_cannot() {
        let mut openings = Openings::default();
        let now = Instant::now();
        openings.ask("flatpak", "org.gnome.Maps", "Maps");
        openings.ask("flatpak", "org.gnome.Maps", "Maps");
        openings.ask("work", "foot", "Foot");
        assert_eq!(openings.names(), ["Maps", "Foot"]);
        openings.over("flatpak", "org.gnome.Maps", None, now);
        assert_eq!(openings.names(), ["Maps", "Foot"]);
        openings.over("flatpak", "org.gnome.Maps", None, now);
        assert_eq!(openings.names(), ["Foot"]);
        assert_eq!(openings.take_failures().len(), 0);
        openings.over("work", "foot", Some("no foot".into()), now);
        assert_eq!(openings.names().len(), 0);
        let expected = Failure {
            summary: "Foot could not start".into(),
            why: "no foot".into(),
        };
        assert_eq!(openings.take_failures(), [expected]);
        assert_eq!(openings.take_failures().len(), 0);
    }

    #[test]
    fn each_app_opened_answers_for_one_window_for_a_while() {
        let mut openings = Openings::default();
        let now = Instant::now();
        assert!(!openings.take_expected("mail", now));
        // The window may come before the guest says the app has started.
        openings.ask("mail", "foot", "Foot");
        assert!(!openings.take_expected("work", now));
        assert!(openings.take_expected("mail", now));
        assert!(!openings.take_expected("mail", now));
        openings.over("mail", "foot", None, now);
        assert!(!openings.take_expected("mail", now));

        openings.ask("mail", "foot", "Foot");
        openings.over("mail", "foot", None, now);
        assert!(!openings.take_expected("mail", now + WINDOW_WAIT));
        openings.ask("mail", "foot", "Foot");
        openings.over("mail", "foot", Some("no foot".into()), now);
        assert!(!openings.take_expected("mail", now));

        openings.screen("mail", now);
        assert!(openings.take_expected("mail", now + WINDOW_WAIT / 2));
        assert!(!openings.take_expected("mail", now + WINDOW_WAIT / 2));
    }
}
