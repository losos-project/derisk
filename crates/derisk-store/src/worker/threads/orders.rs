//! The order thread: installs, updates and removals, one at a time.

use crossbeam_channel::{Receiver, Sender};

use super::{
    super::{Event, Order},
    Found,
    checks::Checks,
};
use crate::{
    appstream::Language,
    flatpak::{self, Flatpak, Stop},
    unfetched::Unfetched,
};

/// What the order thread carries out orders with.
pub(super) struct Orders<'a> {
    pub(super) flatpak: &'a dyn Flatpak,
    pub(super) events: &'a Sender<Event>,
    pub(super) found: &'a Found,
    pub(super) checks: Checks,
    pub(super) language: Language,
    /// Whether the order being carried out is called off.
    pub(super) stop: Stop,
    /// For what only closing the store ends.
    pub(super) last: Stop,
    /// For a removal, which is not left half done.
    pub(super) never: Stop,
}

impl Orders<'_> {
    /// Loads the store, then carries out `orders` until the app has gone.
    pub(super) fn carry_out(mut self, orders: &Receiver<(Order, Stop)>) {
        self.first();
        self.list();
        self.tell(Event::Idle);
        self.checks.ask();
        while let Ok((order, stop)) = orders.recv() {
            self.stop = stop;
            // An open changes nothing; anything else may have changed what
            // is installed.
            let open = matches!(order, Order::Open(_));
            let done = match self.order(order) {
                Err(_) if self.stop.asked() => Ok("Cancelled".into()),
                done => done,
            };
            // Read again before saying it is done, so the page never shows
            // the old state with the buttons back on.
            if !open {
                self.list();
            }
            if self.events.send(Event::Done(done)).is_err() {
                return;
            }
            if !open {
                self.checks.ask();
            }
        }
    }

    /// Carries out one order, and says what to tell the person of it.
    fn order(&self, order: Order) -> Result<String, String> {
        let done = match order {
            // Which tells the reason itself.
            Order::Refresh => return self.refresh(),
            Order::Install { id, name } => self.install(&id, &name),
            Order::Remove {
                id,
                name,
                installation,
            } => {
                self.doing(&format!("Removing {name}"));
                let flag = format!("--{installation}");
                self.run(&["uninstall", &flag, "-y", &id], &self.never)
                    .map(|_| format!("Removed {name}"))
            }
            Order::Update(app) => self.update(app.as_ref()),
            Order::Open(id) => self.open(id),
            Order::File(path) => {
                let done = self.file(&path);
                // It may have brought Flathub to a computer without it.
                if done.is_ok() && !self.has_catalogue() {
                    self.first();
                }
                done
            }
        };
        done.map_err(|error| Unfetched::from(error).told())
    }

    /// Opens app `id`. That it did not open is told when it turns out,
    /// which no order waits for.
    fn open(&self, id: String) -> Result<String, String> {
        let events = self.events.clone();
        let app = id.clone();
        let failed = Box::new(move |error| {
            let _ = events.send(Event::Unopened { id: app, error });
        });
        self.flatpak.open(&id, failed).map(|()| String::new())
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
    /// `--noninteractive`, which prints no percentages and does not let
    /// polkit ask for an administrator's password. Nothing waits for an
    /// answer: flatpak takes a stdin that is no terminal for a no.
    pub(super) fn flatpak(&self, args: &[&str]) -> Result<String, String> {
        self.run(args, &self.stop)
    }

    fn run(&self, args: &[&str], stop: &Stop) -> Result<String, String> {
        self.flatpak.run(args, stop, &mut |line| {
            let _ = self.events.try_send(Event::Line {
                line: flatpak::words(line),
                progress: flatpak::progress(line),
            });
        })
    }
}
