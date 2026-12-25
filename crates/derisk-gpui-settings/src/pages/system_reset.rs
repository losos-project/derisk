//! The System page's factory reset.

use derisk_system_settings::system::Reset;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant};

use crate::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn factory_reset(&mut self, reset: &Reset, cx: &mut Context<Self>) -> AnyElement {
        let mut parts = vec![Self::heading("Factory reset").into_any_element()];
        if reset.mode == "pending" {
            parts.push(
                div()
                    .child("A factory reset happens the next time this machine starts.")
                    .into_any_element(),
            );
            return Self::section(parts).into_any_element();
        }
        if !reset.supported {
            parts.push(
                Frame::note(
                    cx,
                    "This machine cannot be reset from here: the request is kept in UEFI \
                     firmware, and this machine did not start with UEFI.",
                )
                .w_full()
                .into_any_element(),
            );
            return Self::section(parts).into_any_element();
        }
        parts.push(
            Frame::note(
                cx,
                "Erases every account, every file and every setting, then restarts. The system \
                 itself stays as it is now, with its updates.",
            )
            .w_full()
            .into_any_element(),
        );
        let ui = self.app.system_ui();
        let (resetting, confirming) = (ui.resetting(), ui.confirming());
        if let Some(error) = ui.reset_error().map(str::to_owned) {
            parts.push(Self::failure(cx, error).into_any_element());
        }
        if resetting {
            parts.push(
                self.working("Asking for a factory reset…", cx)
                    .into_any_element(),
            );
        } else if confirming {
            parts.push(
                Self::failure(
                    cx,
                    "Everything on this machine will be erased. This cannot be undone.",
                )
                .into_any_element(),
            );
            parts.push(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(
                        Button::new("Erase everything and restart")
                            .variant(ButtonVariant::Destructive)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.app.system_ui().reset_now();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("Cancel")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.app.system_ui().confirm_reset(false);
                                cx.notify();
                            })),
                    )
                    .into_any_element(),
            );
        } else {
            parts.push(
                div()
                    .flex()
                    .child(
                        Button::new("Reset this machine…")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.app.system_ui().confirm_reset(true);
                                cx.notify();
                            })),
                    )
                    .into_any_element(),
            );
        }
        Self::section(parts).into_any_element()
    }
}
