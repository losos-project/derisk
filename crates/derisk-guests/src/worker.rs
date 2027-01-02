//! A page's thread: everything that runs its system's program.
//!
//! The app is drawn between every other window's frames, so nothing it does
//! there may wait. Asking for the state runs a program, and starting a
//! system waits for it to boot, so the app hands orders to this thread and
//! reads its events each frame.

mod obey;

use derisk_words::t;
use std::{
    process::{Command, Stdio},
    time::Duration,
};

use crossbeam_channel::{Receiver, Sender, bounded, select};

use crate::{Act, Guest, GuestApp, State, Status, app_list::AppList};

/// What the app asks for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Order {
    Act(Act),
    /// The answer to the program's question, which may begin the setup.
    Answer(String),
    /// Open an app in a window of its own, starting the system if it is off.
    Open(String),
    /// Whether the system's page is on screen, which nothing is said to.
    Show(bool),
}

/// What the thread tells the app.
#[derive(Clone, Debug)]
pub(crate) enum Event {
    Status(Status),
    /// The program is not installed or would not run.
    Unavailable(String),
    Apps(Vec<GuestApp>),
    /// An order finished: what to say, or why it failed.
    Done(Result<String, String>),
}

/// The app's end of the thread.
pub(crate) struct Worker {
    orders: Sender<Order>,
    events: Receiver<Event>,
}

impl Worker {
    pub fn start(guest: Guest) -> Self {
        let (orders, order_rx) = bounded(16);
        let (event_tx, events) = bounded(64);
        let spawned = std::thread::Builder::new()
            .name(format!("derisk-{}", guest.name()))
            .spawn(move || Asker::of(guest).run(&order_rx, &event_tx));
        if let Err(error) = spawned {
            tracing::warn!(%error, "could not start {}'s thread", guest.name());
        }
        Self { orders, events }
    }

    /// Hands the thread an order; false when it is gone or swamped.
    pub fn send(&self, order: Order) -> bool {
        self.orders.try_send(order).is_ok()
    }

    pub fn events(&self) -> impl Iterator<Item = Event> + '_ {
        self.events.try_iter()
    }
}

/// The thread's own end: it asks one system's program.
struct Asker {
    guest: Guest,
    shown: bool,
}

impl Asker {
    const fn of(guest: Guest) -> Self {
        let shown = false;
        Self { guest, shown }
    }

    /// Serves until the app is gone, which closes both channels.
    fn run(mut self, orders: &Receiver<Order>, events: &Sender<Event>) {
        let mut list = AppList::of(self.guest);
        let mut done = None;
        loop {
            let (status, pause) = match self.status() {
                Ok(status) => {
                    self.guest = self.guest.that_runs(&status);
                    let pause = self.pause(status.state);
                    (Event::Status(status), pause)
                }
                Err(why) => (Event::Unavailable(why), self.pause(State::Unknown)),
            };
            if events.send(status).is_err() {
                return;
            }
            // After the state it led to, so that the page never shows the
            // one before it again.
            if let Some(done) = done.take()
                && events.send(Event::Done(done)).is_err()
            {
                return;
            }
            // The list is read again only when it was written again, after
            // the system's apps changed.
            if let Some(apps) = list.as_mut().and_then(|list| list.news(self.guest))
                && events.send(Event::Apps(apps)).is_err()
            {
                return;
            }
            select! {
                recv(orders) -> order => {
                    let Ok(order) = order else { return };
                    if let Order::Show(shown) = order {
                        self.shown = shown;
                    } else {
                        done = Some(self.obey(&order));
                    }
                }
                default(pause) => {}
            }
        }
    }

    /// How long until the state is asked for again when nothing is ordered:
    /// a setup's progress moves every second, and a system started from an
    /// app's window or the app grid shows up soon enough. One whose page is
    /// not shown only has a word in the list, which must not say that it is
    /// starting once its apps are open.
    const fn pause(&self, state: State) -> Duration {
        match state {
            State::Starting => Duration::from_secs(2),
            _ if !self.shown => Duration::from_secs(15),
            State::SettingUp => Duration::from_millis(500),
            _ => Duration::from_secs(2),
        }
    }

    fn status(&self) -> Result<Status, String> {
        let name = self.guest.name();
        let output = Command::new(self.guest.command())
            .arg("status")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map_err(|error| {
                t!(
                    "%{name} app support is not part of this system (%{error}).",
                    name,
                    error
                )
            })?;
        let line = String::from_utf8_lossy(&output.stdout);
        Status::parse(&line).ok_or_else(|| t!("%{name} app support gave no answer.", name))
    }
}

#[cfg(test)]
mod tests;
