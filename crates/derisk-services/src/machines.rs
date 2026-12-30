//! The session's side of virtual machines' windows (`derisk_machines::display`):
//! a compositor socket and a waypipe client for each running machine, the
//! vsock gate that hands each guest's connection to its machine's, opening
//! apps in a machine when the settings say apps open there, a machine's own
//! screen in a window while it has one, and what the palette and the
//! overview show of the machines.
//!
//! A machine's apps stay in the palette while it is off: the session keeps
//! the last list each machine's guest gave under `$XDG_CACHE_HOME/derisk`,
//! and a machine that has never answered offers the list its template
//! ships (`derisk_machines::template_apps`). Picking one starts the machine.

mod apps;
mod opened;
mod opening;
mod orders;
mod poll;
mod screens;
mod shown;
mod start;

use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    process::Child,
    time::Instant,
};

use crossbeam_channel::{Receiver, Sender};
use derisk_machines::{GuestApp, Machine, display::Sockets};

use opened::Opened;
use opening::{Failure, Heard, Openings};
use orders::Order;

/// The palette source and overview widget the session publishes its
/// machines as, which only the session itself may register
/// (`plugins/palette/machines`).
pub const SOURCE: &str = "machines";

/// The overview button that opens the Machines app.
pub const MANAGE: &str = "manage";

/// Machines and their windows' plumbing, for one session.
pub struct MachineDisplays {
    sockets: Sockets,
    changes: Receiver<Vec<Machine>>,
    /// Ends the watching thread when this is dropped.
    _stop: Sender<()>,
    /// Orders for the ordering thread; dropping it ends that thread once
    /// it is idle.
    orders: Sender<Order>,
    /// The machines this session started for an app, which it also stops
    /// when nothing of them is left on screen ([`Self::tidy`]).
    opened: HashMap<String, Opened>,
    /// The apps asked for that have not opened yet.
    openings: Openings,
    /// What came of the orders.
    heard: Receiver<Heard>,
    machines: Vec<Machine>,
    /// Each machine's apps: what it listed last, running or not, or what
    /// its template ships until it has listed its own.
    apps: HashMap<String, Vec<GuestApp>>,
    /// When each running machine last listed its apps, since it started.
    answered: HashMap<String, Instant>,
    /// When each running machine was last asked for its apps.
    asked: HashMap<String, Instant>,
    /// Where each machine's last list is kept, by its UUID, so the palette
    /// offers its apps in the next session too; `None` without a cache
    /// directory.
    cache: Option<PathBuf>,
    /// The waypipe client of each machine whose windows can come in.
    clients: HashMap<String, Child>,
    /// Machines whose waypipe client could not start, not tried again
    /// until they stop: waypipe is missing, and saying so every second
    /// helps nobody.
    failed: HashSet<String>,
    /// The viewer showing the screen of each running machine that has
    /// one (an installer's, or Windows' whole desktop).
    viewers: HashMap<String, Child>,
    /// Running machines whose screen is not shown: its window was closed,
    /// the viewer could not start, or polkit would ask for a password
    /// first. Shown again when the palette asks, or the next time the
    /// machine starts.
    hidden: HashSet<String>,
    /// Running machines whose screen may be shown ([`Heard::Show`]), and the
    /// command that does.
    shown: HashMap<String, Vec<String>>,
}

impl MachineDisplays {
    /// The machine called `name`, as last seen.
    #[must_use]
    pub fn machine(&self, name: &str) -> Option<&Machine> {
        self.machines.iter().find(|m| m.name == name)
    }

    /// Opens `app` (a desktop file ID) in the machine called `machine`,
    /// starting it first if it is off. Returns `false`, opening nothing,
    /// when there is no such machine; the caller opens the app here then.
    pub fn open(&mut self, machine: &str, app: &str) -> bool {
        if self.machine(machine).is_none() {
            return false;
        }
        self.act("open", machine, Some(app))
    }

    /// Carries out a pick from the palette's machine rows or a press on
    /// the overview's machines card: `op` is `open` (with `app`), `start`,
    /// `shut_down` or `screen`. False when there is no such machine or `op`.
    pub fn act(&mut self, op: &str, machine: &str, app: Option<&str>) -> bool {
        let Some(found) = self.machine(machine) else {
            return false;
        };
        if op == "screen" {
            // The next poll opens it, once it is known what shows it.
            let has_one = found.screen && found.state.is_active();
            if has_one && self.shown.contains_key(machine) {
                self.hidden.remove(machine);
            } else if has_one {
                self.send(Order::Show(machine.to_owned()));
            }
            return has_one;
        }
        let order = match (op, app) {
            ("open", Some(app)) => {
                self.note_opened(machine, app);
                Order::Open {
                    machine: machine.to_owned(),
                    app: app.to_owned(),
                }
            }
            ("start", _) => Order::Start(machine.to_owned()),
            ("shut_down", _) => Order::ShutDown(machine.to_owned()),
            _ => return false,
        };
        self.send(order);
        true
    }

    /// The names of the apps opening in machines that have not opened yet.
    #[must_use]
    pub fn opening(&self) -> Vec<String> {
        self.openings.names()
    }

    /// Whether the window `machine` just opened is that of an app, or the
    /// screen, the person opened there.
    pub fn asked_for_window(&mut self, machine: &str) -> bool {
        self.openings.take_expected(machine, Instant::now())
    }

    /// What the person asked for that failed since this was last asked.
    pub fn take_failures(&mut self) -> Vec<Failure> {
        self.openings.take_failures()
    }

    /// Whether the keeper has told of any machine at all.
    #[must_use]
    pub fn any(&self) -> bool {
        !self.machines.is_empty()
    }

    /// Machines that run, in the keeper's order, other than the OS's own.
    pub fn running(&self) -> impl Iterator<Item = &Machine> {
        self.machines
            .iter()
            .filter(|m| m.state.is_active() && !m.service)
    }
}
