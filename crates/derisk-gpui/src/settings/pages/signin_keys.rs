//! The Sign-in page's security keys.

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant};

use crate::{
    frame::Frame,
    settings::{SettingsWindow, field::Field},
};

impl SettingsWindow {
    pub(super) fn keys(&mut self, free: bool, cx: &mut Context<Self>) -> AnyElement {
        let account = self.app.signin_ui().account().clone();
        let mut parts = vec![Self::heading("Security keys").into_any_element()];
        if !account.homed {
            parts.push(
                Frame::note(cx, "Security keys need an account made by LosOS setup.")
                    .into_any_element(),
            );
            return Self::section(parts).into_any_element();
        }
        parts.push(
            Frame::note(
                cx,
                "A FIDO2 security key (a passkey on a key) unlocks your account at login and on \
                 the lock screen in place of your password: plug it in, enter its PIN and touch it.",
            )
            .w_full()
            .into_any_element(),
        );
        parts.push(
            div()
                .child(match account.keys {
                    0 => "No security key is set up.".to_owned(),
                    1 => "One security key is set up.".to_owned(),
                    n => format!("{n} security keys are set up."),
                })
                .into_any_element(),
        );
        parts.push(
            self.text_row(cx, "Your password", Field::KeyPassword)
                .into_any_element(),
        );
        parts.push(
            self.text_row(cx, "Key PIN", Field::KeyPin)
                .into_any_element(),
        );
        let ready = free && !self.typed(Field::KeyPassword, cx).is_empty();
        let mut row = div().flex().flex_wrap().gap(px(8.0)).child(
            Button::new("Set up the key plugged in")
                .enabled(ready)
                .on_click(cx.listener(|this, _, _, cx| {
                    let (password, pin) = (
                        this.typed(Field::KeyPassword, cx),
                        this.typed(Field::KeyPin, cx),
                    );
                    this.app.signin_ui().set_up_key(&password, &pin);
                    this.type_into(Field::KeyPassword, String::new(), cx);
                    this.type_into(Field::KeyPin, String::new(), cx);
                    cx.notify();
                })),
        );
        if account.keys > 0 {
            row = row.child(
                Button::new("Remove keys")
                    .variant(ButtonVariant::Outline)
                    .enabled(ready)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let password = this.typed(Field::KeyPassword, cx);
                        this.app.signin_ui().remove_keys(&password);
                        this.type_into(Field::KeyPassword, String::new(), cx);
                        this.type_into(Field::KeyPin, String::new(), cx);
                        cx.notify();
                    })),
            );
        }
        parts.push(row.into_any_element());
        parts.push(
            Frame::note(
                cx,
                "Setting up a key replaces the one set up before. Your password keeps working.",
            )
            .w_full()
            .into_any_element(),
        );
        Self::section(parts).into_any_element()
    }
}
