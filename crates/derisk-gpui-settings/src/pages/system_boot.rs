//! The System page's Secure Boot setup.

use derisk_system_settings::system::{Key, SecureBoot, mok_steps, open_secure_boot_docs};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant};

use crate::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn secure_boot(
        &mut self,
        status: Option<&SecureBoot>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut parts = vec![Self::heading(t!("Secure Boot")).into_any_element()];
        let Some(status) = status else {
            parts.push(
                Frame::note(
                    cx,
                    t!("This system cannot set up Secure Boot from here. A LosOS release signed for \
                     Secure Boot can."),
                )
                .w_full()
                .into_any_element(),
            );
            return Self::section(parts).into_any_element();
        };
        let ui = self.app.system_ui();
        let (free, error) = (!ui.securing(), ui.secure_error().map(str::to_owned));
        match (status.on, status.key) {
            (true, _) => parts.push(
                div()
                    .child(t!(
                        "Secure Boot is on. The firmware starts only what LosOS's key signed."
                    ))
                    .into_any_element(),
            ),
            (false, Key::Enrolled) => {
                parts.push(
                    div()
                        .child(t!(
                            "LosOS's key is enrolled. Turn Secure Boot on in the firmware's \
                             settings to finish."
                        ))
                        .into_any_element(),
                );
                parts.push(
                    Frame::note(
                        cx,
                        t!("The machine restarts into its firmware's settings. Secure Boot is often \
                         under Security or Boot."),
                    )
                    .w_full()
                    .into_any_element(),
                );
                parts.push(Self::step(
                    cx,
                    t!("Restart into firmware settings"),
                    free,
                    |ui| {
                        ui.firmware_settings();
                    },
                ));
            }
            (false, Key::Requested) => parts.extend(Self::requested(status, free, cx)),
            (false, Key::Missing) => {
                parts.push(div().child(t!("Secure Boot is off.")).into_any_element());
                parts.push(
                    Frame::note(
                        cx,
                        t!(
                            "With it on, the firmware refuses to start a system nobody signed. \
                         Setting it up asks for an administrator's password, then takes one \
                         restart and a code typed into a blue screen."
                        ),
                    )
                    .w_full()
                    .into_any_element(),
                );
                parts.push(Self::step(cx, t!("Set up Secure Boot…"), free, |ui| {
                    ui.enroll();
                }));
            }
        }
        if !free {
            parts.push(gpui::IntoElement::into_any_element(
                mcsapi_components_gpui::Spinner::new(),
            ));
        }
        if let Some(error) = error {
            parts.push(Self::failure(cx, error).into_any_element());
        }
        parts.push(
            div()
                .flex()
                .child(
                    Button::new(t!("How Secure Boot works on LosOS"))
                        .variant(ButtonVariant::Link)
                        .on_click(|_, _, _| open_secure_boot_docs()),
                )
                .into_any_element(),
        );
        Self::section(parts).into_any_element()
    }

    /// The steps once a request to enroll the key is waiting.
    fn requested(status: &SecureBoot, free: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(code) = &status.code else {
            return vec![
                div()
                    .child(t!(
                        "A request to enroll LosOS's key is waiting, but its code is gone."
                    ))
                    .into_any_element(),
                Self::step(
                    cx,
                    t!("Start over"),
                    free,
                    derisk_system_settings::system::state::SystemUi::enroll,
                ),
            ];
        };
        let mut parts = vec![
            div()
                .child(t!(
                    "LosOS's key is ready to enroll. Write down this code first:"
                ))
                .into_any_element(),
            div()
                .text_size(px(28.0))
                .child(code.clone())
                .into_any_element(),
        ];
        for (i, step) in mok_steps(code).iter().enumerate() {
            parts.push(div().child(format!("{}. {step}", i + 1)).into_any_element());
        }
        parts.push(
            Frame::note(cx, t!("Then come back here to turn Secure Boot on.")).into_any_element(),
        );
        parts.push(
            div()
                .flex()
                .gap(px(8.0))
                .child(
                    Button::new(t!("Restart now"))
                        .enabled(free)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.system_ui().restart();
                            cx.notify();
                        })),
                )
                .child(
                    Button::new(t!("Cancel"))
                        .variant(ButtonVariant::Outline)
                        .enabled(free)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.system_ui().cancel_enroll();
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        parts
    }

    /// A button that asks the system for one step.
    fn step(
        cx: &mut Context<Self>,
        label: &'static str,
        free: bool,
        run: fn(&mut derisk_system_settings::system::state::SystemUi),
    ) -> AnyElement {
        div()
            .flex()
            .child(
                Button::new(label)
                    .enabled(free)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        run(this.app.system_ui());
                        cx.notify();
                    })),
            )
            .into_any_element()
    }
}
