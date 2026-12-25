//! The Network page: whether the machine is online, each wired port, the
//! Wi-Fi networks in range and the ones joined before.

use derisk_install::{network::WiredState, wifi::Wifi};
use derisk_settings::{
    encrypted_dns::state::EncryptedDnsUi,
    network::{detail, headline},
    schizo::state::SchizoUi,
};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Spinner};

use crate::{frame::Frame, settings::SettingsWindow};

/// What the network page holds between frames.
#[derive(Default)]
pub struct NetworkState {
    pub(in crate::settings) wifi: Option<Wifi>,
    /// The SSID of the network picked in the list.
    pub(in crate::settings) picked: Option<Vec<u8>>,
    pub(in crate::settings) schizo: SchizoUi,
    pub(in crate::settings) dns: EncryptedDnsUi,
}

impl NetworkState {
    /// Takes in schizo mode's answers. A switch sets encrypted DNS aside or
    /// brings it back, so that is read again after one.
    pub(super) fn poll_schizo(&mut self) {
        if self.schizo.poll() {
            self.dns.refresh();
        }
    }
}

impl SettingsWindow {
    pub(super) fn network(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let wifi = self.network.wifi.get_or_insert_with(|| Wifi::start(true));
        let status = wifi.status();
        let mut parts = Vec::new();
        parts.extend(self.schizo_section(cx));
        parts.push(Self::heading(headline(&status)).into_any_element());
        for port in &status.wired {
            let line = format!("Cable ({}): {}", port.name, port.state.label());
            parts.push(if port.state == WiredState::Online {
                div().child(line).into_any_element()
            } else {
                Frame::note(cx, line).into_any_element()
            });
        }
        if let Some(message) = &status.message {
            parts.push(Self::failure(cx, message.clone()).into_any_element());
        }
        // Above Wi-Fi, which stops here on a computer without it.
        parts.extend(self.dns_section(cx));
        if status.interface.is_none() {
            parts.push(Frame::note(cx, "No Wi-Fi adapter was found.").into_any_element());
        } else if !status.wifi_ready {
            parts.push(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(Spinner::new())
                    .child("Starting Wi-Fi…")
                    .into_any_element(),
            );
        } else {
            parts.extend(self.wifi_sections(&status, cx));
        }
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .children(parts)
            .into_any_element()
    }

    /// The scan button and the networks in range, with the saved ones out
    /// of range under them.
    fn wifi_sections(
        &mut self,
        status: &derisk_install::wifi::Status,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut parts = Vec::new();
        let picked = self
            .network
            .picked
            .as_ref()
            .and_then(|ssid| status.networks.iter().find(|n| &n.ssid == ssid))
            .cloned();
        if let Some(network) = &picked {
            parts.push(self.picked_network(status, network, cx));
        }
        let scan = if status.scanning {
            Spinner::new().into_any_element()
        } else {
            Button::new("Scan again")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(wifi) = &this.network.wifi {
                        wifi.scan();
                    }
                    cx.notify();
                }))
                .into_any_element()
        };
        let mut list = vec![
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(Self::heading("Wi-Fi networks"))
                .child(scan)
                .into_any_element(),
        ];
        if status.networks.is_empty() && !status.scanning {
            list.push(Frame::note(cx, "No networks in range.").into_any_element());
        }
        for network in &status.networks {
            let selected = picked.as_ref().is_some_and(|p| p.ssid == network.ssid);
            let ssid = network.ssid.clone();
            list.push(
                Frame::list_row(cx, format!("network-{}", network.name()), selected)
                    .h_auto()
                    .px(px(10.0))
                    .py(px(6.0))
                    .flex_col()
                    .items_start()
                    .child(network.name())
                    .child(Frame::note(cx, detail(network, status)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.network.picked = Some(ssid.clone());
                        this.type_into(
                            crate::settings::field::Field::Passphrase,
                            String::new(),
                            cx,
                        );
                    }))
                    .into_any_element(),
            );
        }
        parts.push(Self::section(list).into_any_element());
        parts.extend(self.saved_away(status, cx));
        parts
    }
}
