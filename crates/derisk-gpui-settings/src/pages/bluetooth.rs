//! The Bluetooth page: the adapter, the devices paired with it, and the
//! ones nearby.

use derisk_system_settings::bluetooth::{self, Device};
use derisk_words::t;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Spinner, Switch};

use crate::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn bluetooth(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let ui = &mut self.bluetooth;
        ui.poll();
        if ui.snapshot().is_none() && !ui.reading() {
            ui.refresh();
        }
        let Some(snapshot) = ui.snapshot().cloned() else {
            return Spinner::new().into_any_element();
        };
        let Some(adapter) = snapshot.adapter.clone() else {
            self.idle();
            return Frame::note(
                cx,
                t!("No Bluetooth adapter was found, or Bluetooth is not running on this machine."),
            )
            .into_any_element();
        };
        let mut parts = Vec::new();
        let running = self.bluetooth.running().map(str::to_owned);
        if let Some(label) = &running {
            parts.push(self.working(label, cx).into_any_element());
        } else {
            self.idle();
            if let Some(status) = self.bluetooth.status() {
                parts.push(Self::failure(cx, status.to_owned()).into_any_element());
            }
        }
        let busy = running.is_some();
        parts.push(
            Self::line(
                Switch::new("bluetooth", adapter.powered)
                    .label(t!("Bluetooth"))
                    .enabled(!busy)
                    .on_change(cx.listener(|this, on: &bool, _, cx| {
                        this.bluetooth.run(bluetooth::power(*on));
                        cx.notify();
                    })),
            )
            .into_any_element(),
        );
        if !adapter.name.is_empty() {
            parts.push(
                Frame::note(
                    cx,
                    t!(
                        "Visible to devices pairing with it as %{name}",
                        name = adapter.name
                    ),
                )
                .into_any_element(),
            );
        }
        if adapter.powered {
            parts.extend(Self::devices(&snapshot.devices, busy, cx));
        }
        Self::section(parts).into_any_element()
    }

    fn devices(devices: &[Device], busy: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut parts = vec![
            Self::heading(t!("My devices"))
                .mt(px(8.0))
                .into_any_element(),
        ];
        let paired: Vec<&Device> = devices.iter().filter(|d| d.paired).collect();
        if paired.is_empty() {
            parts.push(Frame::note(cx, t!("Nothing is paired yet.")).into_any_element());
        }
        parts.extend(
            paired
                .into_iter()
                .map(|device| Self::paired_row(device, busy, cx)),
        );
        parts.push(Self::nearby(devices, busy, cx));
        parts
    }

    fn paired_row(device: &Device, busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let status = if device.connected {
            t!("Connected")
        } else {
            t!("Not connected")
        };
        let toggle = if device.connected {
            t!("Disconnect")
        } else {
            t!("Connect")
        };
        let (for_toggle, for_forget) = (device.clone(), device.clone());
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(div().min_w(px(160.0)).child(device.name.clone()))
            .child(Frame::note(cx, status))
            .child(
                Button::new(toggle)
                    .id(format!("toggle-{}", device.address))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .enabled(!busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let job = if for_toggle.connected {
                            bluetooth::disconnect(&for_toggle)
                        } else {
                            bluetooth::connect(&for_toggle)
                        };
                        this.bluetooth.run(job);
                        cx.notify();
                    })),
            )
            .child(
                Button::new(t!("Forget"))
                    .id(format!("forget-{}", device.address))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .enabled(!busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.bluetooth.run(bluetooth::forget(&for_forget));
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    fn nearby(devices: &[Device], busy: bool, cx: &mut Context<Self>) -> AnyElement {
        let mut parts: Vec<AnyElement> = vec![
            div()
                .mt(px(8.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(Self::heading(t!("Nearby")))
                .child(
                    Button::new(t!("Look for devices"))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .enabled(!busy)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.bluetooth.run(bluetooth::scan());
                            cx.notify();
                        })),
                )
                .into_any_element(),
        ];
        parts.push(
            Frame::note(
                cx,
                t!(
                    "Put the device in pairing mode first. Devices that show a code to type are \
                 not supported yet."
                ),
            )
            .into_any_element(),
        );
        let found: Vec<&Device> = devices
            .iter()
            .filter(|d| !d.paired && !d.unnamed())
            .collect();
        parts.extend(found.into_iter().map(|device| {
            let pair = device.clone();
            let row: Div = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(div().min_w(px(160.0)).child(device.name.clone()))
                .child(
                    Button::new(t!("Pair"))
                        .id(format!("pair-{}", device.address))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .enabled(!busy)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.bluetooth.run(bluetooth::pair(&pair));
                            cx.notify();
                        })),
                );
            row.into_any_element()
        }));
        Self::section(parts).into_any_element()
    }
}
