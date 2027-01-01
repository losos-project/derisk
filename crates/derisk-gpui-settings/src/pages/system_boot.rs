//! The System page's Secure Boot setup.

use derisk_system_settings::system::{
    Key, SecureBoot, mok_steps, open_secure_boot_docs, state::SystemUi,
};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Measure};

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
            (true, _) => {
                parts = vec![Self::stands(t!("On"), None)];
            }
            (false, Key::Enrolled) => {
                let says = t!(
                    "LosOS's key is enrolled. Turn Secure Boot on in the firmware's settings to \
                     finish."
                );
                let label = t!("Restart into firmware settings");
                let restart = Self::step(cx, label, free, |ui| {
                    ui.firmware_settings();
                });
                parts = vec![Self::stands(t!("Off"), Some(restart))];
                parts.push(Frame::note(cx, says).w_full().into_any_element());
            }
            (false, Key::Requested) => parts = Self::requested(status, free, cx),
            (false, Key::Missing) => {
                let set_up = Self::step(cx, t!("Set up…"), free, |ui| {
                    ui.enroll();
                });
                parts = vec![Self::stands(t!("Off"), Some(set_up))];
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
        Self::section(parts).into_any_element()
    }

    /// Whether Secure Boot is on, which opens to the `next` step and the
    /// documentation.
    fn stands(state: &'static str, next: Option<Button>) -> AnyElement {
        let docs = Button::new(t!("How it works"))
            .variant(ButtonVariant::Link)
            .on_click(|_, _, _| open_secure_boot_docs());
        let actions = next.into_iter().chain([docs]);
        Frame::actions("secure-boot", t!("Secure Boot"), actions)
            .detail(state)
            .into_any_element()
    }

    /// The steps once a request to enroll the key is waiting.
    fn requested(status: &SecureBoot, free: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(code) = &status.code else {
            let says = t!("A request to enroll LosOS's key is waiting, but its code is gone.");
            let over = Self::step(cx, t!("Start over"), free, SystemUi::enroll);
            return vec![
                Self::stands(t!("Off"), Some(over)),
                Frame::note(cx, says).w_full().into_any_element(),
            ];
        };
        let mut parts = vec![
            Self::heading(t!("Secure Boot")).into_any_element(),
            div()
                .child(t!(
                    "LosOS's key is ready to enroll. Write down this code first:"
                ))
                .into_any_element(),
            div()
                .text_size(Measure::text(28.0))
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
                .gap(Measure::space(8.0))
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
        run: fn(&mut SystemUi),
    ) -> Button {
        Button::new(label)
            .variant(ButtonVariant::Outline)
            .enabled(free)
            .on_click(cx.listener(move |this, _, _, cx| {
                run(this.app.system_ui());
                cx.notify();
            }))
    }
}
