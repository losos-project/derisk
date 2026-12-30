//! The Machines app's thread: everything that talks to the keeper or runs `losos-machine`.
//!
//! The app is drawn on the compositor's thread, between every other
//! window's frames, so nothing it does there may wait. The keeper answers on the
//! system bus but can take seconds (a polkit prompt, a machine slow to
//! shut down), and `losos-machine create` uploads a template of gigabytes. So
//! the app hands orders to this thread and reads its events each frame.

mod run;
mod tool;

use crossbeam_channel::{Receiver, Sender, bounded};

use crate::{Machine, orders::AppList};
use run::run;
pub(crate) use tool::Create;

/// What the app asks for.
#[derive(Clone, Debug)]
pub(crate) enum Order {
    Start(String),
    ShutDown(String),
    ForceOff(String),
    Create(Create),
    Remove(String),
    /// Ask a running machine which apps it has. Unless the person pressed
    /// for it, the app does by itself when a machine is shown.
    Apps {
        machine: String,
        pressed: bool,
    },
    /// Open an app in a machine, starting it first if it is off.
    Open {
        machine: String,
        app: crate::GuestApp,
    },
}

/// What the thread tells the app.
#[derive(Clone, Debug)]
pub(crate) enum Event {
    /// The machines, whenever they change.
    Machines(Vec<Machine>),
    /// The keeper cannot be reached, and why.
    Unavailable(String),
    /// A line of what losos-machine is printing.
    Line(String),
    /// An order finished: what to tell the person, or what went wrong.
    Done(Result<String, String>),
    /// The apps a machine has, or why they could not be listed.
    Apps { machine: String, apps: AppList },
}

/// Why a machine's apps could not be listed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Unlisted {
    /// It did not answer; it may still be booting.
    Unanswered,
    /// Asking it takes an administrator's password.
    Password,
}

/// The app's end of the thread. Dropping it ends the thread at its next
/// look at the channels.
pub(crate) struct Worker {
    orders: Sender<Order>,
    events: Receiver<Event>,
}

impl Worker {
    pub fn start() -> Worker {
        let (orders, orders_rx) = bounded(8);
        let (events_tx, events) = bounded(64);
        let spawned = std::thread::Builder::new()
            .name("derisk-machines".into())
            .spawn(move || run(&orders_rx, &events_tx));
        if let Err(error) = spawned {
            tracing::error!(%error, "cannot start the machines thread");
        }
        Worker { orders, events }
    }

    /// Hands `order` over; false when the thread has gone, or already has
    /// as many orders as it takes.
    pub fn send(&self, order: Order) -> bool {
        self.orders.try_send(order).is_ok()
    }

    /// Whatever the thread has said since the last call.
    pub fn events(&self) -> impl Iterator<Item = Event> + '_ {
        self.events.try_iter()
    }
}
