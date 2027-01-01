//! The order thread: installs, updates and removals, one at a time.

use derisk_words::t;
use std::cell::Cell;

use crossbeam_channel::{Receiver, Sender};

use super::{
    super::{Event, Order},
    checks::Checks,
    computer::Computer,
    listing::Listing,
    stores::Asker,
};
use crate::{
    appstream::Language,
    flatpak::{self, Flatpak, Stop},
};

/// What the order thread carries out orders with.
pub(super) struct Orders<'a> {
    pub(super) flatpak: &'a dyn Flatpak,
    pub(super) events: &'a Sender<Event>,
    pub(super) computer: Computer,
    /// Whether a catalogue has been read.
    pub(super) has_catalogue: Cell<bool>,
    pub(super) checks: Checks,
    pub(super) listing: Listing,
    /// Other systems' stores.
    pub(super) stores: Asker,
    pub(super) language: Language,
    /// Whether the order being carried out is called off.
    pub(super) stop: Stop,
    /// For a removal, which is not left half done.
    pub(super) never: Stop,
}

impl Orders<'_> {
    /// Loads the store, then carries out `orders` until the app has gone.
    pub(super) fn carry_out(mut self, orders: &Receiver<(Order, Stop)>) {
        self.first();
        let _ = self.listing.send();
        self.tell(Event::Idle);
        self.checks.ask();
        while let Ok((order, stop)) = orders.recv() {
            self.stop = stop;
            let changes = order.changes_flatpaks();
            let done = self.order(order);
            let cancelled = done.is_err() && self.stop.asked();
            let done = if cancelled {
                Ok(t!("Cancelled").into())
            } else {
                done
            };
            // Read again before saying it is done, so the page never shows
            // the old state with the buttons back on.
            let listed = changes.then(|| self.listing.send());
            if self.events.send(Event::Done(done)).is_err() {
                return;
            }
            if let Some(listed) = listed {
                self.checks.ask();
                if cancelled {
                    self.listing.send_later(listed, self.checks.until_next());
                }
            }
        }
    }

    /// Carries out one order, and says what to tell the person of it.
    fn order(&self, order: Order) -> Result<String, String> {
        let done = match order {
            // Which tells the reason itself.
            Order::Refresh => return self.refresh(),
            Order::Install {
                remote,
                whole,
                name,
            } => self.install(&remote, &whole, &name),
            Order::Remove {
                id,
                name,
                installation,
            } => {
                self.doing(&t!("Removing %{name}", name));
                let flag = format!("--{installation}");
                self.run(&["uninstall", &flag, "-y", &id], &self.never)
                    .map(|_| t!("Removed %{name}", name))
            }
            Order::Update(app) => self.update(app.as_ref()),
            Order::Open(id) => self.open(&id),
            Order::File(path) => {
                let done = self.file(&path);
                if done.is_ok() {
                    self.added();
                }
                done
            }
            Order::Package(path, package) => return self.package(&path, &package),
            // Their stores say themselves what went wrong.
            Order::Get { source, id, name } => return self.get(source, &id, &name),
            Order::Page(source, id) => return self.page(source, &id),
            Order::Tor(on) => return self.tor(on),
            Order::Phone(package) => self.start("android-app-support", &["run", &package]),
            Order::SetUp(page) => {
                let app = "org.derisk.compatibility";
                self.start("derisk", &["launch", app, "--action", page])
            }
        };
        done.map_err(|error| self.computer.told(error))
    }

    /// Opens app `id`. That it did not open is told when it turns out,
    /// which no order waits for.
    fn open(&self, id: &str) -> Result<String, String> {
        let events = self.events.clone();
        let app = id.to_owned();
        let failed = Box::new(move |error| {
            let _ = events.send(Event::Unopened { id: app, error });
        });
        self.flatpak.open(id, failed).map(|()| String::new())
    }

    /// Hands `event` to the app. One that has gone is noticed when the
    /// order is done.
    pub(super) fn tell(&self, event: Event) {
        let _ = self.events.send(event);
    }

    /// Says what the thread is doing now.
    pub(super) fn doing(&self, what: &str) {
        self.say(what, false);
    }

    /// Says what it is doing now, which can be cancelled.
    pub(super) fn stoppable(&self, what: &str) {
        self.say(what, true);
    }

    fn say(&self, what: &str, stoppable: bool) {
        self.tell(Event::Doing {
            what: what.to_owned(),
            stoppable,
        });
    }

    /// Runs flatpak, passing its lines on as events. Orders say `-y` and not
    /// `--noninteractive`, which prints no percentages. Nothing waits for an
    /// answer: with either polkit asks for no password, and flatpak takes a
    /// stdin that is no terminal for a no.
    pub(super) fn flatpak(&self, args: &[&str]) -> Result<String, String> {
        self.run(args, &self.stop)
    }

    fn run(&self, args: &[&str], stop: &Stop) -> Result<String, String> {
        self.flatpak.run(args, stop, &mut |line| self.printed(line))
    }

    /// Passes on a line that a program printed.
    pub(super) fn printed(&self, line: &str) {
        let _ = self.events.try_send(Event::Line {
            line: flatpak::words(line),
            progress: flatpak::progress(line),
        });
    }
}
