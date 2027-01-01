//! The Network page the installer and the first-boot setup share: whether
//! the machine is online, what each wired port is doing, and the Wi-Fi
//! networks in range, with a passphrase field for the one picked.

use derisk_words::t;
use std::sync::Arc;

use derisk_install::wifi::{Status, Wifi};
use gpui::{AppContext as _, Context, Entity, UniformListScrollHandle};

use crate::Field;

mod render;

/// The page's body, a view of its own: the network picked, its passphrase
/// and the list's scroll.
pub struct NetworkView {
    pub(super) wifi: Arc<Wifi>,
    pub(super) picked: Option<Vec<u8>>,
    pub(super) passphrase: Field,
    pub(super) scroll: UniformListScrollHandle,
}

impl NetworkView {
    /// A page reading `wifi`.
    pub fn new(wifi: Arc<Wifi>, cx: &mut gpui::App) -> Entity<Self> {
        cx.new(|cx| Self {
            wifi,
            picked: None,
            passphrase: Field::new(t!("Passphrase"), t!("Passphrase"), true, cx),
            scroll: UniformListScrollHandle::new(),
        })
    }

    pub(super) fn join(&mut self, status: &Status, cx: &mut Context<Self>) {
        let Some(network) = self.picked_network(status) else {
            return;
        };
        let passphrase = self.passphrase.text(cx).to_owned();
        self.passphrase.clear(cx);
        self.wifi.join(network, passphrase);
        cx.notify();
    }

    pub(super) fn picked_network(
        &self,
        status: &Status,
    ) -> Option<derisk_install::network::Network> {
        let ssid = self.picked.as_ref()?;
        status.networks.iter().find(|n| &n.ssid == ssid).cloned()
    }

    pub(super) fn pick(&mut self, index: usize, status: &Status, cx: &mut Context<Self>) {
        let Some(network) = status.networks.get(index).cloned() else {
            return;
        };
        self.passphrase.clear(cx);
        self.picked = Some(network.ssid.clone());
        // An open or saved network needs nothing typed: join it on the tap.
        if !network.security.needs_passphrase() || status.saved(&network.ssid).is_some() {
            self.wifi.join(network, String::new());
        }
        cx.notify();
    }
}
