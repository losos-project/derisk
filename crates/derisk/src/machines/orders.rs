//! What the session asks of libvirt, and the thread that carries it out.

use crossbeam_channel::{Receiver, Sender};
use derisk_machines::Hypervisor;
use tracing::{info, warn};

use super::{MachineDisplays, opening::Heard};

/// What the session asks of libvirt, carried out one after another on a
/// thread of its own, since any of it can take seconds.
pub(super) enum Order {
    /// Open an app (a desktop file ID) in a machine, starting it first if
    /// it is off.
    Open { machine: String, app: String },
    /// Start a machine.
    Start(String),
    /// Ask a machine to shut down.
    ShutDown(String),
    /// Ask a running machine which apps it has.
    Apps(String),
}

impl MachineDisplays {
    pub(super) fn send(&mut self, order: Order) {
        if let Err(refused) = self.orders.try_send(order) {
            warn!("too much asked of machines at once; dropped");
            if let Order::Open { machine, app } = refused.into_inner() {
                let why = "Too much was asked for at once".to_owned();
                self.openings.over(&machine, &app, Some(why));
            }
        }
    }
}

/// Carries out each order it is sent, one after another, and sends back
/// the apps machines list. A read-write connection, which polkit grants an
/// administrator outright and asks anyone else about, made at the first
/// order and kept.
pub(super) fn carry_out(orders: &Receiver<Order>, heard: &Sender<Heard>) {
    let mut hypervisor = None;
    for order in orders {
        if hypervisor.is_none() {
            match Hypervisor::open() {
                Ok(opened) => hypervisor = Some(opened),
                Err(e) => {
                    warn!(error = %e, "cannot reach libvirt to drive a machine");
                    if let Order::Open { machine, app } = order {
                        let why = e.to_string();
                        let _ = heard.send(Heard::Failed { machine, app, why });
                    }
                    continue;
                }
            }
        }
        let Some(hypervisor) = &hypervisor else {
            continue;
        };
        match order {
            Order::Open { machine, app } => match hypervisor.open_app(&machine, &app) {
                Ok(()) => {
                    info!(machine, app, "opened an app in a machine");
                    let _ = heard.send(Heard::Opened { machine, app });
                }
                Err(e) => {
                    warn!(machine, app, error = %e, "cannot open an app in a machine");
                    let why = e.to_string();
                    let _ = heard.send(Heard::Failed { machine, app, why });
                }
            },
            Order::Start(machine) => match hypervisor.start(&machine) {
                Ok(()) => info!(machine, "started a machine"),
                Err(e) => warn!(machine, error = %e, "cannot start a machine"),
            },
            Order::ShutDown(machine) => match hypervisor.shut_down(&machine) {
                Ok(()) => info!(machine, "asked a machine to shut down"),
                Err(e) => warn!(machine, error = %e, "cannot shut a machine down"),
            },
            // A machine still booting has no agent yet; it is asked again.
            Order::Apps(machine) => match hypervisor.guest_apps(&machine) {
                Ok(apps) => {
                    if heard.send(Heard::Apps(machine, apps)).is_err() {
                        return;
                    }
                }
                Err(e) => tracing::debug!(machine, error = %e, "no apps from a machine yet"),
            },
        }
    }
}
