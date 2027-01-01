//! The network, watched from a thread of its own: whether the machine is
//! online, what each wired port is doing, the Wi-Fi networks in range and
//! the ones saved. The installer's and first-boot setup's Network page and
//! the Settings app's Network page both draw from it.
//!
//! The talking to NetworkManager happens on that thread (see
//! [`crate::network`]), so a slow or restarting daemon never holds up a
//! frame; a page reads the latest [`Status`] it published.

mod join;
mod look;
mod worker;

use derisk_words::t;
use std::{
    sync::{
        Arc, Mutex,
        mpsc::{self, Sender},
    },
    thread,
};

use worker::Worker;

use crate::network::{Network, Saved, Wired};

/// What the worker last saw.
#[derive(Clone, Debug, Default)]
pub struct Status {
    /// Whether the machine reaches beyond its own networks.
    pub online: bool,
    /// The wired ports.
    pub wired: Vec<Wired>,
    /// The Wi-Fi interface, if there is one.
    pub interface: Option<String>,
    /// Whether it can scan and join.
    pub wifi_ready: bool,
    /// Networks in range, strongest first.
    pub networks: Vec<Network>,
    /// The saved Wi-Fi connections.
    pub saved: Vec<Saved>,
    /// Whether a scan is still running.
    pub scanning: bool,
    /// The network being joined.
    pub joining: Option<String>,
    /// The network the Wi-Fi interface is joined to.
    pub connected: Option<String>,
    /// The last thing that went wrong, as a sentence.
    pub message: Option<String>,
}

impl Status {
    /// The saved connection for `ssid`, if there is one, so a page can join
    /// it again without asking for its passphrase.
    #[must_use]
    pub fn saved(&self, ssid: &[u8]) -> Option<&Saved> {
        self.saved.iter().find(|s| s.ssid == ssid)
    }
}

enum Order {
    Scan,
    Join(Network, String),
    Forget(String),
}

/// The network, watched from a thread of its own.
pub struct Wifi {
    status: Arc<Mutex<Status>>,
    orders: Sender<Order>,
}

impl std::fmt::Debug for Wifi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Wifi").finish_non_exhaustive()
    }
}

impl Wifi {
    /// Starts watching. With `save`, a network joined is kept by
    /// NetworkManager across reboots; a live installer has nothing to keep
    /// it on.
    #[must_use]
    pub fn start(save: bool) -> Self {
        let status = Arc::new(Mutex::new(Status::default()));
        let (orders, rx) = mpsc::channel();
        let shared = Arc::clone(&status);
        let started = thread::Builder::new()
            .name("derisk-wifi".into())
            .spawn(move || Worker::new(&shared, save).run(&rx));
        if let Err(e) = started
            && let Ok(mut status) = status.lock()
        {
            status.message = Some(t!("The network cannot be watched: %{error}", error = e));
        }
        Self { status, orders }
    }

    /// What the worker last saw.
    #[must_use]
    pub fn status(&self) -> Status {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }

    /// Looks for networks again.
    pub fn scan(&self) {
        let _ = self.orders.send(Order::Scan);
    }

    /// Joins `network` with `passphrase`. An empty passphrase joins an open
    /// network, or a saved one with the passphrase it was saved with.
    pub fn join(&self, network: Network, passphrase: String) {
        let _ = self.orders.send(Order::Join(network, passphrase));
    }

    /// Forgets the saved connection `id`, and its passphrase with it.
    pub fn forget(&self, id: String) {
        let _ = self.orders.send(Order::Forget(id));
    }
}
