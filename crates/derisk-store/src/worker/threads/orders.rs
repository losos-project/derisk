//! The order thread: installs, updates and removals, one at a time.

use std::path::Path;

use crossbeam_channel::{Receiver, Sender};

use super::{
    super::{Event, Order},
    Found,
};
use crate::{
    appstream::Language,
    flatpak::{self, Flatpak, REMOTE},
};

/// What the order thread carries out orders with.
pub(super) struct Orders<'a> {
    pub(super) flatpak: &'a dyn Flatpak,
    pub(super) events: &'a Sender<Event>,
    pub(super) found: &'a Found,
    pub(super) language: Language,
}

impl Orders<'_> {
    /// Loads the store, then carries out `orders` until the app has gone.
    pub(super) fn carry_out(&self, orders: &Receiver<Order>) {
        self.first();
        self.list();
        self.tell(Event::Idle);
        while let Ok(order) = orders.recv() {
            // An open changes nothing; anything else may have changed what
            // is installed.
            let open = matches!(order, Order::Open(_));
            let done = self.order(order);
            // Read again before saying it is done, so the page never shows
            // the old state with the buttons back on.
            if !open {
                self.list();
            }
            if self.events.send(Event::Done(done)).is_err() {
                return;
            }
        }
    }

    /// Carries out one order, and says what to tell the person of it.
    fn order(&self, order: Order) -> Result<String, String> {
        match order {
            Order::Refresh => self.refresh(),
            Order::Install { id, name } => self.install(&id, &name),
            Order::Remove {
                id,
                name,
                installation,
            } => {
                self.doing(&format!("Removing {name}"));
                let flag = format!("--{installation}");
                self.flatpak(&["uninstall", &flag, "--noninteractive", "-y", &id])
                    .map(|_| format!("Removed {name}"))
            }
            Order::Update(app) => self.update(app.as_ref()),
            Order::Open(id) => self.flatpak.open(&id).map(|()| String::new()),
            Order::File(path) => {
                let done = self.file(&path);
                // It may have brought Flathub to a computer without it.
                if done.is_ok() && !self.has_catalogue() {
                    self.first();
                }
                done
            }
        }
    }

    /// Hands `event` to the app. One that has gone is noticed when the
    /// order is done.
    pub(super) fn tell(&self, event: Event) {
        let _ = self.events.send(event);
    }

    /// Says what the thread is doing now.
    pub(super) fn doing(&self, what: &str) {
        self.tell(Event::Doing(what.to_owned()));
    }

    /// Runs flatpak, passing its lines on as events.
    pub(super) fn flatpak(&self, args: &[&str]) -> Result<String, String> {
        self.flatpak.run(args, &mut |line| {
            let _ = self.events.try_send(Event::Line {
                line: line.to_owned(),
                progress: flatpak::progress(line),
            });
        })
    }

    /// Updates `app` (its ID and name), or everything with an update.
    fn update(&self, app: Option<&(String, String)>) -> Result<String, String> {
        self.doing(&match app {
            Some((_, name)) => format!("Updating {name}"),
            None => "Updating every app".into(),
        });
        let mut args = vec!["update", "--noninteractive", "-y"];
        args.extend(app.map(|(id, _)| id.as_str()));
        self.flatpak(&args).map(|_| match app {
            Some((_, name)) => format!("Updated {name}"),
            None => "Every app is up to date".into(),
        })
    }

    /// Installs `id` for the whole system, which the OS lets its
    /// administrators do without a password; failing that on this computer,
    /// for this person alone, from the app's own flatpakref, which needs no
    /// remote set up.
    fn install(&self, id: &str, name: &str) -> Result<String, String> {
        self.doing(&format!("Installing {name}"));
        let args = ["install", "--system", "--noninteractive", "-y", REMOTE, id];
        match self.flatpak(&args) {
            Ok(_) => Ok(format!("Installed {name}")),
            Err(_) => {
                let flatpakref = format!("https://dl.flathub.org/repo/appstream/{id}.flatpakref");
                self.flatpak(&["install", "--user", "--noninteractive", "-y", &flatpakref])
                    .map(|_| format!("Installed {name} for you"))
            }
        }
    }

    /// Installs from a `.flatpakref` or adds a `.flatpakrepo`'s remote,
    /// for this person alone, from a copy under a name flatpak takes.
    fn file(&self, path: &Path) -> Result<String, String> {
        let contents = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let file = flatpak::RefFile::parse(&name, &contents)
            .ok_or_else(|| format!("{name} is not a .flatpakref or .flatpakrepo file"))?;
        let verb = if file.repo { "Adding" } else { "Installing" };
        self.doing(&format!("{verb} {}", file.title));
        let there = self.flatpak.put(&file.name, &contents)?;
        if file.repo {
            let (add, name) = (["remote-add", "--user", "--if-not-exists"], file.remote());
            self.flatpak(&[add.as_slice(), &["--from", name, &there]].concat())
                .map(|_| format!("Added {}", file.title))
        } else {
            let install = ["install", "--user", "--noninteractive", "-y"];
            self.flatpak(&[install.as_slice(), &["--from", &there]].concat())
                .map(|_| format!("Installed {}", file.title))
        }
    }
}
