//! The Network page's schizo mode and encrypted DNS sections, and the
//! network picked from the list.

use derisk_install::{network::Network, wifi::Status};
use derisk_system_settings::{
    encrypted_dns::{Mode, describe as describe_dns},
    schizo::{Tor, describe},
};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{
    Button, ButtonSize, ButtonVariant, Checkbox, Input, Spinner, ToggleGroup,
};

use crate::{SettingsWindow, field::Field};
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    /// Schizo mode's switch; nothing on a system without the mode.
    pub(super) fn schizo_section(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.network.poll_schizo();
        let status = self.network.schizo.status()?.clone();
        let pending = self.network.schizo.switching();
        let on = pending.unwrap_or(status.on);
        let mut parts = vec![
            Self::heading(t!("Schizo mode")).into_any_element(),
            Frame::note(
                cx,
                t!("Sends every connection this computer and its machines make through Tor, by way \
                 of a gateway machine like Whonix's. If the gateway is down, nothing goes out at \
                 all. Local networks, printers and anything that is not TCP or DNS stop working \
                 while it is on. Changing it asks for an administrator's password."),
            )
            .into_any_element(),
            Checkbox::new("schizo", on)
                .label(t!("Send everything through Tor"))
                .enabled(pending.is_none())
                .on_change(cx.listener(|this, on: &bool, _, cx| {
                    this.network.schizo.switch(*on);
                    cx.notify();
                }))
                .into_any_element(),
        ];
        if let Some(turning) = pending {
            let line = if turning {
                t!("Turning schizo mode on…")
            } else {
                t!("Turning schizo mode off…")
            };
            parts.push(self.working(line, cx).into_any_element());
        } else if status.on && status.tor != Tor::Connected {
            let mut line = div().flex().items_center().gap(px(8.0));
            if status.gateway == "running" {
                line = line.child(Spinner::new());
            }
            let said = div().flex_1().min_w_0().child(describe(&status));
            parts.push(line.child(said).into_any_element());
        } else {
            parts.push(Frame::note(cx, describe(&status)).into_any_element());
        }
        if let Some(error) = self.network.schizo.error() {
            parts.push(Self::failure(cx, error.to_owned()).into_any_element());
        }
        Some(Self::section(parts).into_any_element())
    }

    /// Encrypted DNS's choice; nothing on a system without it.
    pub(super) fn dns_section(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.network.dns.poll();
        let status = self.network.dns.status()?.clone();
        let pending = self.network.dns.switching();
        let modes = [Mode::On, Mode::Strict, Mode::Off];
        let selected = modes
            .iter()
            .position(|m| *m == pending.unwrap_or(status.mode));
        let choice = ToggleGroup::new("dns", modes.map(Mode::label), selected)
            .enabled(pending.is_none() && !status.forced)
            .on_select(cx.listener(move |this, pick: &Option<usize>, _, cx| {
                if let Some(mode) = pick.and_then(|index| modes.get(index)) {
                    this.network.dns.switch(*mode);
                }
                cx.notify();
            }));
        let mut parts = vec![
            Self::heading(t!("Encrypted DNS")).into_any_element(),
            Frame::note(
                cx,
                t!("Looks names up over DNS over HTTPS or TLS, so the network and its provider see \
                 neither the names nor a chance to answer for the server. Changing it asks for \
                 an administrator's password."),
            )
            .into_any_element(),
            div().flex().child(choice).into_any_element(),
        ];
        if pending.is_some() {
            parts.push(
                self.working(t!("Changing encrypted DNS…"), cx)
                    .into_any_element(),
            );
        } else {
            parts.push(Frame::note(cx, describe_dns(&status)).into_any_element());
        }
        if let Some(error) = self.network.dns.error() {
            parts.push(Self::failure(cx, error.to_owned()).into_any_element());
        }
        Some(Self::section(parts).into_any_element())
    }

    /// The passphrase and buttons for the network picked, above the list so
    /// an on-screen keyboard does not cover them.
    pub(super) fn picked_network(
        &mut self,
        status: &Status,
        network: &Network,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let saved = status.saved(&network.ssid).map(|saved| saved.id.clone());
        let connected = status.connected.as_deref() == Some(network.name().as_str());
        let joining = status.joining.is_some();
        // A saved network is joined with the passphrase it was saved with.
        let ask = network.security.needs_passphrase() && saved.is_none();
        let mut parts = vec![Self::heading(network.name()).into_any_element()];
        if ask {
            let input = self.field(Field::Passphrase, cx);
            let width = self.room.fit(280.0);
            parts.push(Input::new(&input).width(width).into_any_element());
        }
        let mut buttons = div().flex().items_center().gap(px(8.0));
        if !connected {
            let join = network.clone();
            buttons = buttons.child(
                Button::new(t!("Join"))
                    .size(ButtonSize::Sm)
                    .enabled(!joining)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let passphrase = this.typed(Field::Passphrase, cx);
                        if let Some(wifi) = &this.network.wifi {
                            wifi.join(join.clone(), passphrase);
                        }
                        this.type_into(Field::Passphrase, String::new(), cx);
                    })),
            );
        }
        if let Some(id) = saved {
            buttons = buttons.child(
                Button::new(t!("Forget"))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(wifi) = &this.network.wifi {
                            wifi.forget(id.clone());
                        }
                        cx.notify();
                    })),
            );
        }
        if joining {
            buttons = buttons.child(Spinner::new());
        }
        parts.push(buttons.into_any_element());
        Self::section(parts).into_any_element()
    }

    /// Saved networks out of range can still be forgotten here; the ones in
    /// range are forgotten from their row.
    pub(super) fn saved_away(status: &Status, cx: &mut Context<Self>) -> Option<AnyElement> {
        let away: Vec<_> = status
            .saved
            .iter()
            .filter(|s| !status.networks.iter().any(|n| n.ssid == s.ssid))
            .collect();
        if away.is_empty() {
            return None;
        }
        let mut parts = vec![Self::heading(t!("Saved, not in range")).into_any_element()];
        parts.extend(away.into_iter().map(|saved| {
            let id = saved.id.clone();
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().min_w(px(160.0)).child(saved.name()))
                .child(
                    Button::new(t!("Forget"))
                        .id(format!("forget-{}", saved.id))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(wifi) = &this.network.wifi {
                                wifi.forget(id.clone());
                            }
                            cx.notify();
                        })),
                )
                .into_any_element()
        }));
        Some(Self::section(parts).into_any_element())
    }
}
