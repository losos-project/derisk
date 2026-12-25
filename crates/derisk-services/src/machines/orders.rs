//! What the session asks of libvirt, and the thread that carries it out.

use crossbeam_channel::{Receiver, Sender};
use derisk_machines::Manager;
use tracing::{debug, info, warn};

use super::{
    MachineDisplays,
    opening::{Failure, Heard},
};

/// Orders waiting for libvirt. Opening an app can take as long as its
/// machine takes to boot, and what is asked meanwhile waits its turn; past
/// this many, more are dropped with a warning rather than queued.
pub(super) const ORDERS: usize = 8;

/// What the session asks of libvirt, carried out one after another on a
/// thread of its own, since any of it can take seconds.
///
/// The first three are the person's: polkit may ask for a password, and a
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
    /// Ask a machine that no window is left of to shut down.
    Tidy(String),
    /// Ask a running machine which apps it has.
    Apps(String),
    /// Whether a machine's screen may be shown: virt-viewer needs to manage
    /// the machine too.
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
            Self::Screen(machine) => {
                return manager.granted().then(|| Heard::Show(machine.clone()));
            }
        };
        match done {
            Ok(()) => {
                info!(order = ?self, "done in a machine");
                self.done()
            }
            Err(e) => {
                warn!(order = ?self, error = %e, "cannot do what was asked of a machine");
                self.failed(e.to_string())
            }
        }
    }

    /// What there is to hear once this is done.
    fn done(self) -> Option<Heard> {
        match self {
            Self::Open { machine, app } => Some(Heard::Opened { machine, app }),
            // Whoever starts a machine wants to see its screen.
            Self::Start(machine) => Some(Heard::Show(machine)),
            Self::ShutDown(_) | Self::Tidy(_) | Self::Apps(_) | Self::Screen(_) => None,
        }
    }

    /// What the person hears when this could not be done, and `why`.
    pub(super) fn failed(self, why: String) -> Option<Heard> {
        let summary = match self {
            Self::Open { machine, app } => return Some(Heard::Failed { machine, app, why }),
            Self::Start(machine) => format!("{machine} could not start"),
            Self::ShutDown(machine) => format!("{machine} could not be shut down"),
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
    use derisk_machines::Error;

    use super::*;

    /// What a session hears of `order` where polkit would ask for a
    /// password. libvirt's stand-in refuses, which shows it was asked.
    fn heard_of(order: Order) -> Option<Heard> {
        let refuse = || Err(Error::Libvirt("reached".into()));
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
    fn what_a_person_asked_for_reaches_libvirt_and_says_so_when_it_fails() {
        let why = "libvirt: reached".to_owned();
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
            heard_of(Order::ShutDown("work".into())),
            refused("work could not be shut down")
        );
    }

    #[test]
    fn an_administrator_keeps_what_the_desktop_does_by_itself() {
        let mut granted = Manager::with(|| Err(Error::Libvirt("reached".into())), || true);
        let show = Order::Screen("windows".into()).carry_out(&mut granted);
        assert_eq!(show, Some(Heard::Show("windows".into())));
        // A machine nobody asked to stop fails to in silence.
        assert_eq!(Order::Tidy("web".into()).carry_out(&mut granted), None);
    }
}
