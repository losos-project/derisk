//! The thread that talks to NetworkManager: it carries out orders and
//! publishes what it sees.

use derisk_words::t;
use std::{
    io::Read,
    sync::{
        Mutex,
        mpsc::{Receiver, RecvTimeoutError},
    },
    time::{Duration, Instant},
};

use super::{
    Order, Status,
    join::{Joining, abandon, finish, start_join},
    look::Ssids,
};
use crate::network::{self, Saved};

/// How long a scan is given before its results are final.
const SCAN_TIME: Duration = Duration::from_secs(4);
/// How often the worker looks again. Every look runs nmcli a few times, so
/// it is less often than a frame and often enough to follow a join.
const POLL: Duration = Duration::from_secs(1);

/// The sentence for a failed nmcli call. NetworkManager's polkit rule lets
/// the networkmanager group change networks; setup runs as root.
fn say(error: &std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::PermissionDenied {
        t!(
            "This account may not change Wi-Fi networks. It needs to be in the \
         networkmanager group."
        )
        .into()
    } else {
        error.to_string()
    }
}

/// What the thread keeps between two looks at the network.
pub(super) struct Worker<'a> {
    shared: &'a Mutex<Status>,
    /// Whether a network joined is kept across reboots.
    save: bool,
    /// When the scan that is still running started.
    scan_since: Option<Instant>,
    /// Whether the interface was asked to scan once, unasked.
    scanned_first: bool,
    joining: Option<Joining>,
    ssids: Ssids,
}

impl<'a> Worker<'a> {
    pub(super) fn new(shared: &'a Mutex<Status>, save: bool) -> Self {
        Self {
            shared,
            save,
            scan_since: None,
            scanned_first: false,
            joining: None,
            ssids: Ssids::default(),
        }
    }

    /// Carries out `orders` and looks at the network until nobody can order
    /// anything any more.
    pub(super) fn run(mut self, orders: &Receiver<Order>) {
        loop {
            match orders.recv_timeout(POLL) {
                Ok(order) => self.look(Some(order)),
                Err(RecvTimeoutError::Timeout) => self.look(None),
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    /// Carries out `order` and publishes what the network is like after it.
    fn look(&mut self, order: Option<Order>) {
        let mut status = self.shared.lock().map(|s| s.clone()).unwrap_or_default();
        let wifi = status.read_devices();
        let ordered = order.is_some();
        let known = self.ssids.saved();
        if let Some(device) = wifi.filter(|_| status.wifi_ready) {
            if !self.scanned_first {
                self.scanned_first = true;
                self.scan(&device.name);
            }
            if let Some(order) = order {
                self.carry_out(order, &device.name, &known, &mut status);
            }
            status.read_networks(&device.name);
            if self.scan_since.is_some_and(|t| t.elapsed() > SCAN_TIME) {
                self.scan_since = None;
            }
        } else {
            status.networks.clear();
            status.connected = None;
        }
        let joined = self.end_join(&known, &mut status);

        // Joins and forgets change the saved connections; they are read
        // again after one.
        status.saved = if ordered || joined {
            self.ssids.saved()
        } else {
            known
        };
        status.scanning = self.scan_since.is_some();
        status.joining = self.joining.as_ref().map(|j| j.name.clone());
        if let Ok(mut shared) = self.shared.lock() {
            *shared = status;
        }
    }

    fn carry_out(&mut self, order: Order, interface: &str, known: &[Saved], status: &mut Status) {
        match order {
            Order::Scan => self.scan(interface),
            Order::Join(network, passphrase) => {
                if let Some(old) = self.joining.take() {
                    abandon(old);
                }
                match start_join(&network, &passphrase, interface, known, self.save) {
                    Ok(joining) => {
                        status.message = None;
                        self.joining = Some(joining);
                    }
                    Err(e) => status.message = Some(say(&e)),
                }
            }
            Order::Forget(id) => {
                if let Err(e) = network::nmcli(&["connection", "delete", "uuid", &id]) {
                    status.message = Some(say(&e));
                }
            }
        }
    }

    /// Asks the Wi-Fi interface to scan. A refusal to scan again so soon after
    /// the last scan leaves that scan's results, which serve as well.
    fn scan(&mut self, interface: &str) {
        let _ = network::nmcli(&["device", "wifi", "rescan", "ifname", interface]);
        self.scan_since = Some(Instant::now());
    }

    /// Tidies up after a join that has ended, and says why if it failed.
    /// Returns whether one has.
    fn end_join(&mut self, known: &[Saved], status: &mut Status) -> bool {
        let Some(mut joining) = self.joining.take() else {
            return false;
        };
        let Ok(Some(exit)) = joining.child.try_wait() else {
            self.joining = Some(joining);
            return false;
        };
        if exit.success() {
            finish(&joining, known);
            return true;
        }
        let mut reason = String::new();
        if let Some(mut stderr) = joining.child.stderr {
            let _ = stderr.read_to_string(&mut reason);
        }
        if !joining.existing {
            let _ = network::nmcli(&["connection", "delete", "uuid", &joining.uuid]);
        }
        let reason = network::nmcli_error(&reason);
        status.message = Some(if reason.kind() == std::io::ErrorKind::PermissionDenied {
            say(&reason)
        } else {
            t!(
                "Could not join %{name}. Check the passphrase and try again.",
                name = joining.name
            )
        });
        true
    }
}
