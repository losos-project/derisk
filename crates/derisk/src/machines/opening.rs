//! The apps on their way in machines, from being asked for until the guest
//! has started them, or could not, and the windows they are to open.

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
    /// A machine's screen may be shown: polkit would not ask for a password
    /// first, or the person started the machine.
    Show(String),
}

/// An app that did not open.
#[derive(Debug, Eq, PartialEq)]
pub struct Unopened {
    /// The app's name.
    pub name: String,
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
    unopened: Vec<Unopened>,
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
            self.unopened
                .extend(failed.map(|why| Unopened { name, why }));
        }
    }

    /// The names of the apps on their way, each once.
    pub(super) fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.waiting.iter().map(|o| o.name.clone()).collect();
        names.dedup();
        names
    }

    /// The apps that did not open since this was last asked.
    pub(super) fn take_unopened(&mut self) -> Vec<Unopened> {
        std::mem::take(&mut self.unopened)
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
        assert!(openings.take_unopened().is_empty());
        openings.over("work", "foot", Some("no foot".into()), now);
        assert!(openings.names().is_empty());
        let unopened = openings.take_unopened();
        assert_eq!((&*unopened[0].name, &*unopened[0].why), ("Foot", "no foot"));
        assert!(openings.take_unopened().is_empty());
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
