//! What the session asks of the machines' keeper, and the thread that carries
//! it out.

use crossbeam_channel::{Receiver, Sender};
use derisk_machines::{Hypervisor, Manager};
use tracing::{debug, info, warn};

use super::{
    MachineDisplays,
    opening::{Failure, Heard},
};

/// Orders waiting for the machines' keeper. Opening an app can take as long as
/// its machine takes to boot, and what is asked meanwhile waits its turn; past
/// this many, more are dropped with a warning rather than queued.
pub(super) const ORDERS: usize = 8;

/// What the session asks of the machines' keeper, carried out one after
/// another on a thread of its own, since any of it can take seconds.
///
/// The first four are the person's: polkit may ask for a password, and a
/// failure is told. The rest the desktop does by itself: nobody is asked
/// for a password for it, and nobody hears of its failures.
#[derive(Debug)]
pub(super) enum Order {
    /// Open an app (a desktop file ID) in a machine, starting it first if
    /// it is off.
    Open { machine: String, app: String },
    /// Start a machine.
    Start(String),
    /// Ask a machine to shut down.
    ShutDown(String),
    /// Show the screen of a machine that runs.
    Show(String),
    /// Ask a machine that no window is left of to shut down.
    Tidy(String),
    /// Ask a running machine which apps it has.
    Apps(String),
    /// What shows a machine's screen, which takes the permission to manage
    /// it.
    Screen(String),
}

impl Order {
    /// Carries out each order it is sent and sends back what came of them,
    /// until nobody sends or listens.
    pub(super) fn carry_out_all(
        orders: &Receiver<Self>,
        manager: &mut Manager,
        heard: &Sender<Heard>,
    ) {
        for order in orders {
            if let Some(came) = order.carry_out(manager)
                && heard.send(came).is_err()
            {
                return;
            }
        }
    }

    fn carry_out(self, manager: &mut Manager) -> Option<Heard> {
        let done = match &self {
            Self::Open { machine, app } => {
                manager.for_person().and_then(|h| h.open_app(machine, app))
            }
            Self::Start(machine) => manager.for_person().and_then(|h| h.start(machine)),
            Self::ShutDown(machine) => manager.for_person().and_then(|h| h.shut_down(machine)),
            Self::Show(machine) => manager
                .for_person()
                .and_then(|h| h.viewer(machine))
                .map(drop),
            Self::Tidy(machine) => manager.for_desktop()?.shut_down(machine),
            Self::Apps(machine) => {
                return match manager.for_desktop()?.guest_apps(machine) {
                    Ok(apps) => Some(Heard::Apps(machine.clone(), apps)),
                    // A machine still booting has no agent yet; it is
                    // asked again.
                    Err(e) => {
                        debug!(machine, error = %e, "no apps from a machine yet");
                        None
                    }
                };
            }
            Self::Screen(machine) => return Self::shown(manager.for_desktop()?, machine),
        };
        match done {
            Ok(()) => {
                info!(order = ?self, "done in a machine");
                self.done(manager)
            }
            Err(e) => {
                warn!(order = ?self, error = %e, "cannot do what was asked of a machine");
                self.failed(e.to_string())
            }
        }
    }

    /// `machine`'s screen can be shown, if it has one.
    fn shown(hypervisor: &Hypervisor, machine: &str) -> Option<Heard> {
        let viewer = hypervisor.viewer(machine);
        let viewer = viewer.inspect_err(|e| debug!(machine, error = %e, "no screen to show"));
        Some(Heard::Show(machine.to_owned(), viewer.ok()?))
    }

    /// What there is to hear once this is done.
    fn done(self, manager: &mut Manager) -> Option<Heard> {
        match self {
            Self::Open { machine, app } => Some(Heard::Opened { machine, app }),
            // Whoever starts a machine wants to see its screen.
            Self::Start(machine) | Self::Show(machine) => {
                Self::shown(manager.for_person().ok()?, &machine)
            }
            Self::ShutDown(_) | Self::Tidy(_) | Self::Apps(_) | Self::Screen(_) => None,
        }
    }

    /// What the person hears when this could not be done, and `why`.
    pub(super) fn failed(self, why: String) -> Option<Heard> {
        let summary = match self {
            Self::Open { machine, app } => return Some(Heard::Failed { machine, app, why }),
            Self::Start(machine) => format!("{machine} could not start"),
            Self::ShutDown(machine) => format!("{machine} could not be shut down"),
            Self::Show(machine) => format!("{machine}'s screen could not be shown"),
            Self::Tidy(_) | Self::Apps(_) | Self::Screen(_) => return None,
        };
        Some(Heard::Refused(Failure { summary, why }))
    }
}

impl MachineDisplays {
    pub(super) fn send(&mut self, order: Order) {
        if let Err(refused) = self.orders.try_send(order) {
            warn!("too much asked of machines at once; dropped");
            let why = "Too much was asked for at once".to_owned();
            if let Some(failed) = refused.into_inner().failed(why) {
                self.hear(failed);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use derisk_machines::Error;

    use super::*;

    /// What a session hears of `order` where polkit would ask for a
    /// password. The keeper's stand-in refuses, which shows it was asked.
    fn heard_of(order: Order) -> Option<Heard> {
        let refuse = || Err(Error::Hypervisor("reached".into()));
        order.carry_out(&mut Manager::with(refuse, || false))
    }

    #[test]
    fn nothing_the_desktop_does_by_itself_opens_a_connection_polkit_asks_about() {
        for order in [Order::Apps, Order::Tidy, Order::Screen] {
            let mut manager = Manager::with(|| panic!("opened a connection"), || false);
            assert_eq!(order("sys-net".into()).carry_out(&mut manager), None);
        }
    }

    #[test]
    fn what_a_person_asked_for_reaches_the_keeper_and_says_so_when_it_fails() {
        let why = "reached".to_owned();
        let open = Order::Open {
            machine: "work".into(),
            app: "foot".into(),
        };
        let failed = Heard::Failed {
            machine: "work".into(),
            app: "foot".into(),
            why: why.clone(),
        };
        assert_eq!(heard_of(open), Some(failed));
        let refused = |summary: &str| {
            Some(Heard::Refused(Failure {
                summary: summary.into(),
                why: why.clone(),
            }))
        };
        assert_eq!(
            heard_of(Order::Start("work".into())),
            refused("work could not start")
        );
        assert_eq!(
            heard_of(Order::Show("work".into())),
            refused("work's screen could not be shown")
        );
        assert_eq!(
            heard_of(Order::ShutDown("work".into())),
            refused("work could not be shut down")
        );
    }

    #[test]
    fn an_administrator_keeps_what_the_desktop_does_by_itself() {
        // The keeper is asked, and what fails without a person fails in silence.
        static ASKED: AtomicUsize = AtomicUsize::new(0);
        let refuse = || {
            ASKED.fetch_add(1, Ordering::Relaxed);
            Err(Error::Hypervisor("reached".into()))
        };
        let mut granted = Manager::with(refuse, || true);
        for order in [Order::Screen, Order::Tidy] {
            assert_eq!(order("web".into()).carry_out(&mut granted), None);
        }
        assert_eq!(ASKED.load(Ordering::Relaxed), 2);
    }
}
