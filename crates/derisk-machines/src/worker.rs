//! The Machines app's thread: everything that talks to libvirt or runs `losos-machine`.
//!
//! The app is drawn on the compositor's thread, between every other
//! window's frames, so nothing it does there may wait. libvirt answers on a
//! local socket but can take seconds (a polkit prompt, a machine slow to
//! shut down), and `losos-machine create` uploads a template of gigabytes. So
//! the app hands orders to this thread and reads its events each frame.

mod tool;

use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, bounded, select};

use crate::{Hypervisor, Machine, Manager, orders::AppList};
pub(crate) use tool::Create;
use tool::machine_tool;

/// How often the list is read again when nothing has been asked of the
/// thread, so a machine started from virsh or the command line shows up.
const REFRESH: Duration = Duration::from_secs(2);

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
    /// libvirt cannot be reached, and why.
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

fn run(orders: &Receiver<Order>, events: &Sender<Event>) {
    let looking = match Hypervisor::open_read_only() {
        Ok(hypervisor) => hypervisor,
        Err(error) => {
            let _ = events.send(Event::Unavailable(error.to_string()));
            return;
        }
    };
    let mut changing = Manager::default();
    let mut last: Option<Vec<Machine>> = None;
    loop {
        match looking.machines() {
            Ok(machines) => {
                let machines: Vec<Machine> = machines.collect();
                if last.as_ref() != Some(&machines) {
                    last = Some(machines.clone());
                    if events.send(Event::Machines(machines)).is_err() {
                        return;
                    }
                }
            }
            Err(error) => {
                last = None;
                if events.send(Event::Unavailable(error.to_string())).is_err() {
                    return;
                }
            }
        }
        select! {
            recv(orders) -> order => match order {
                // Its answer is a list, not something the person did.
                Ok(Order::Apps { machine, pressed }) => {
                    let apps = list_apps(&mut changing, &machine, pressed);
                    if events.send(Event::Apps { machine, apps }).is_err() {
                        return;
                    }
                }
                Ok(order) => {
                    let done = carry_out(order, &mut changing, events);
                    if events.send(Event::Done(done)).is_err() {
                        return;
                    }
                }
                Err(_) => return,
            },
            default(REFRESH) => {}
        }
    }
}

fn carry_out(
    order: Order,
    changing: &mut Manager,
    events: &Sender<Event>,
) -> Result<String, String> {
    match order {
        Order::Start(name) => changing
            .for_person()
            .and_then(|h| h.start(&name))
            .map(|()| format!("Started {name}"))
            .map_err(|e| e.to_string()),
        Order::ShutDown(name) => changing
            .for_person()
            .and_then(|h| h.shut_down(&name))
            .map(|()| format!("Asked {name} to shut down"))
            .map_err(|e| e.to_string()),
        Order::ForceOff(name) => changing
            .for_person()
            .and_then(|h| h.force_off(&name))
            .map(|()| format!("Forced {name} off"))
            .map_err(|e| e.to_string()),
        Order::Create(create) => {
            machine_tool(&create.args(), events)?;
            Ok(format!("Made {}", create.name))
        }
        Order::Remove(name) => {
            machine_tool(&["remove".into(), name.clone()], events)?;
            Ok(format!("Removed {name}"))
        }
        Order::Open { machine, app } => changing
            .for_person()
            .and_then(|h| h.open_app(&machine, &app.id))
            .map(|()| format!("Opened {} in {machine}", app.name))
            .map_err(|e| e.to_string()),
        // `run` answers it with Event::Apps before it would come here.
        Order::Apps { machine, .. } => Err(format!("listing {machine}'s apps is not an action")),
    }
}

/// The apps `machine` has.
fn list_apps(changing: &mut Manager, machine: &str, pressed: bool) -> AppList {
    let hypervisor = if pressed {
        changing.for_person().ok()
    } else {
        changing.for_desktop()
    };
    hypervisor
        .ok_or(Unlisted::Password)?
        .guest_apps(machine)
        .map_err(|_| Unlisted::Unanswered)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;

    #[test]
    fn showing_a_machine_asks_for_no_password_and_pressing_for_its_apps_may() {
        let mut polkit_asks = Manager::with(|| panic!("opened a connection"), || false);
        let shown = list_apps(&mut polkit_asks, "work", false);
        assert_eq!(shown, Err(Unlisted::Password));

        let mut unopened = Manager::with(|| Err(Error::Libvirt("opened".into())), || false);
        assert!(list_apps(&mut unopened, "work", true).is_err());
    }
}
