//! What the Network page draws.

use derisk_install::{network::WiredState, wifi::Status};
use gpui::{
    Context, IntoElement, ParentElement, Render, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};
use mcsapi_components_gpui::{Button, ButtonVariant, ScrollArea, Spinner, Tokens};

use super::NetworkView;
use crate::wizard::{Row, Rows, Stack, alarm, busy, filled, notice};

impl NetworkView {
    /// Signal strength, 0 to 100, as one to four bars, where nmcli's own
    /// BARS put them.
    fn bars(signal: u8) -> &'static str {
        match signal {
            81.. => "▂▄▆█",
            56.. => "▂▄▆",
            31.. => "▂▄",
            _ => "▂",
        }
    }

    pub(super) fn headline(status: &Status) -> String {
        if status.online {
            match &status.connected {
                Some(name) => format!("Online, through {name}."),
                None => "Online.".to_owned(),
            }
        } else if let Some(name) = &status.joining {
            format!("Joining {name}…")
        } else {
            "Not connected.".to_owned()
        }
    }

    /// Why there is no Wi-Fi list, when there is not.
    pub(super) fn without_wifi(status: &Status) -> &'static str {
        if status.online {
            "No Wi-Fi adapter was found."
        } else if status.wired.is_empty() {
            "This machine has no network adapter that works yet."
        } else {
            "No Wi-Fi adapter was found. Plug in a network cable."
        }
    }

    pub(super) fn picked_controls(
        &self,
        network: &derisk_install::network::Network,
        status: &Status,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let t = Tokens::get(cx);
        let mut controls = Stack::new();
        // A network joined before is joined with the passphrase it was
        // saved with.
        if network.security.needs_passphrase() && status.saved(&network.ssid).is_none() {
            let mut field = self.passphrase.clone();
            field = field.labelled(format!("Passphrase for {}", network.name()));
            controls = controls.item(field.element(&t));
        }
        let joining = status.joining.is_some();
        let snapshot = status.clone();
        controls
            .item(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        Button::new("Join")
                            .id("wifi-join")
                            .enabled(!joining)
                            .on_click(cx.listener(move |this, _, _, cx| this.join(&snapshot, cx))),
                    )
                    .when_some(joining.then_some("Joining…"), |row, text| {
                        row.child(busy(text))
                    }),
            )
            .space(8.0)
            .into_div()
    }
}

impl Render for NetworkView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Tokens::get(cx);
        let status = self.wifi.status();
        let page = ScrollArea::down("network-page").gap(px(3.0));
        let mut top = Stack::new().item(
            div()
                .font_weight(gpui::FontWeight::MEDIUM)
                .child(Self::headline(&status)),
        );
        for port in &status.wired {
            let line = format!("Cable ({}): {}", port.name, port.state.label());
            let color = if port.state == WiredState::Online {
                t.foreground
            } else {
                t.muted_foreground
            };
            top = top.item(div().text_size(px(12.0)).text_color(color).child(line));
        }
        top = top.space(8.0);
        if let Some(message) = &status.message {
            top = top.item(alarm(&t, message.clone())).space(8.0);
        }
        if status.interface.is_none() {
            let top = top.item(notice(&t, Self::without_wifi(&status)));
            return filled(page.child(top.into_div()));
        }
        if !status.wifi_ready {
            return filled(page.child(top.item(busy("Starting Wi-Fi…")).into_div()));
        }
        // The passphrase for the network picked, above the list so the
        // keyboard does not cover it.
        if let Some(network) = self.picked_network(&status) {
            top = top.item(self.picked_controls(&network, &status, cx));
        }
        let scanning = if status.scanning {
            div().child(Spinner::new())
        } else {
            let wifi = self.wifi.clone();
            div().child(
                Button::new("Scan again")
                    .id("wifi-scan")
                    .variant(ButtonVariant::Ghost)
                    .on_click(move |_, _, _| wifi.scan()),
            )
        };
        top = top
            .item(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child("Wi-Fi networks"),
                    )
                    .child(scanning),
            )
            .space(4.0);
        let selected = self
            .picked
            .as_ref()
            .and_then(|p| status.networks.iter().position(|n| &n.ssid == p));
        let rows = status
            .networks
            .iter()
            .map(|n| {
                let mut detail = format!("{} · {}", Self::bars(n.signal), n.security.label());
                if status.connected.as_deref() == Some(n.name().as_str()) {
                    detail = format!("Connected · {detail}");
                }
                Row::new(n.name(), detail)
            })
            .collect();
        let this = cx.entity().downgrade();
        let seen = status.clone();
        filled(
            page.child(top.into_div()).child(
                Rows::new("wifi", rows, selected, &self.scroll)
                    .on_pick(move |index, _, cx| {
                        let _ = this.update(cx, |this, cx| this.pick(index, &seen, cx));
                    })
                    .element(cx),
            ),
        )
    }
}
