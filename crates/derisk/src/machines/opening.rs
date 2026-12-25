//! The apps on their way in machines, from being asked for until the guest
//! has started them, or could not.

use derisk_machines::GuestApp;

/// What the ordering thread hears back.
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

/// The apps asked for and not open yet, oldest first.
#[derive(Default)]
pub(super) struct Openings {
    waiting: Vec<Opening>,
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
    }

    /// The oldest ask for `app` in `machine` is over: `failed` says why, if
    /// it did.
    pub(super) fn over(&mut self, machine: &str, app: &str, failed: Option<String>) {
        let found = self
            .waiting
            .iter()
            .position(|o| o.machine == machine && o.app == app);
        if let Some(found) = found {
            let name = self.waiting.remove(found).name;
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
        openings.ask("flatpak", "org.gnome.Maps", "Maps");
        openings.ask("flatpak", "org.gnome.Maps", "Maps");
        openings.ask("work", "foot", "Foot");
        assert_eq!(openings.names(), ["Maps", "Foot"]);
        openings.over("flatpak", "org.gnome.Maps", None);
        assert_eq!(openings.names(), ["Maps", "Foot"]);
        openings.over("flatpak", "org.gnome.Maps", None);
        assert_eq!(openings.names(), ["Foot"]);
        assert!(openings.take_unopened().is_empty());
        openings.over("work", "foot", Some("no foot".into()));
        assert!(openings.names().is_empty());
        let unopened = openings.take_unopened();
        assert_eq!((&*unopened[0].name, &*unopened[0].why), ("Foot", "no foot"));
        assert!(openings.take_unopened().is_empty());
    }
}
