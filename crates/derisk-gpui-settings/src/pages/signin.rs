//! The Sign-in page: the password, fingerprints, verification codes and
//! security keys. Each applies at once, as none of it is derisk's setting.

use derisk_accounts::{
    signin::Expiry,
    signin::{FINGERS, Reader, finger_label},
};
use derisk_words::{Words, t};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Select, Spinner};

use crate::{SettingsWindow, field::Field};
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn signin(&mut self, cx: &mut Context<Self>) -> AnyElement {
        self.app.signin_ui().update();
        let ui = self.app.signin_ui();
        let busy = ui.busy().map(str::to_owned);
        let status = ui.status().cloned();
        let mut parts = Vec::new();
        if let Some(line) = &busy {
            parts.push(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(Spinner::new())
                    .child(div().flex_1().min_w_0().child(line.clone()))
                    .into_any_element(),
            );
        } else if let Some((line, failed)) = status {
            parts.push(if failed {
                Self::failure(cx, line).into_any_element()
            } else {
                Frame::subheading(cx, line).into_any_element()
            });
        }
        parts.push(self.password(busy.is_none(), cx));
        parts.push(self.fingerprints(busy.is_none(), cx));
        parts.push(self.codes(busy.is_none(), cx));
        parts.push(self.keys(busy.is_none(), cx));
        div()
            .flex()
            .flex_col()
            .gap(px(24.0))
            .children(parts)
            .into_any_element()
    }

    fn password(&mut self, free: bool, cx: &mut Context<Self>) -> AnyElement {
        let account = self.app.signin_ui().account().clone();
        let mut parts = vec![Self::heading(t!("Password")).into_any_element()];
        if !account.homed {
            parts.push(
                Frame::note(cx, t!("Your account's password is managed outside derisk."))
                    .into_any_element(),
            );
            return Self::section(parts).into_any_element();
        }
        let line = match account.expiry {
            Some(Expiry::Expired) => t!(
                "Your password has expired. Change it now, or you'll be asked at your next login."
            )
            .to_owned(),
            Some(Expiry::InDays(0)) => t!("Your password expires today.").to_owned(),
            Some(Expiry::InDays(1)) => t!("Your password expires tomorrow.").to_owned(),
            Some(Expiry::InDays(days)) => t!("Your password expires in %{days} days.", days),
            _ => t!("Your password does not expire.").to_owned(),
        };
        parts.push(Frame::note(cx, line).into_any_element());
        let (current, new, again) = (
            self.typed(Field::Current, cx),
            self.typed(Field::New, cx),
            self.typed(Field::Again, cx),
        );
        parts.push(
            self.text_row(cx, t!("Current password"), Field::Current)
                .into_any_element(),
        );
        parts.push(
            self.text_row(cx, t!("New password"), Field::New)
                .into_any_element(),
        );
        parts.push(
            self.text_row(cx, t!("Again"), Field::Again)
                .into_any_element(),
        );
        if !again.is_empty() && new != again {
            parts.push(Frame::note(cx, t!("The new passwords do not match.")).into_any_element());
        }
        let ready = free && !current.is_empty() && !new.is_empty() && new == again;
        parts.push(
            div()
                .flex()
                .child(
                    Button::new(t!("Change password"))
                        .enabled(ready)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let current = this.typed(Field::Current, cx);
                            let new = this.typed(Field::New, cx);
                            this.app.signin_ui().change_password(&current, &new);
                            for field in [Field::Current, Field::New, Field::Again] {
                                this.type_into(field, String::new(), cx);
                            }
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        Self::section(parts).into_any_element()
    }

    fn fingerprints(&mut self, free: bool, cx: &mut Context<Self>) -> AnyElement {
        let mut parts = vec![Self::heading(t!("Fingerprints")).into_any_element()];
        let enrolled = if let Some(Reader::Enrolled(fingers)) = self.app.signin_ui().reader() {
            fingers.clone()
        } else {
            parts.push(Frame::note(cx, t!("No fingerprint reader was found.")).into_any_element());
            return Self::section(parts).into_any_element();
        };
        parts.push(
            Frame::note(
                cx,
                t!(
                    "A fingerprint unlocks the lock screen and answers administrator prompts. \
                 Logging in still takes your password, which is what unlocks your files."
                ),
            )
            .w_full()
            .into_any_element(),
        );
        parts.push(if enrolled.is_empty() {
            div().child(t!("No fingerprints yet.")).into_any_element()
        } else {
            let names: Vec<&str> = enrolled.iter().map(|f| finger_label(f)).collect();
            div().child(names.join(", ")).into_any_element()
        });
        let finger = self.app.signin_ui().finger();
        let mut row = div().flex().flex_wrap().items_center().gap(px(8.0)).child(
            Select::new(
                "finger",
                FINGERS.iter().map(|(_, l)| Words::of(l).to_owned()),
                Some(finger),
            )
            .on_change(cx.listener(|this, pick: &Option<usize>, _, cx| {
                if let Some(i) = pick {
                    this.app.signin_ui().choose_finger(*i);
                }
                cx.notify();
            })),
        );
        row = row.child(
            Button::new(t!("Add fingerprint"))
                .enabled(free)
                .on_click(cx.listener(move |this, _, _, cx| {
                    let finger = this.app.signin_ui().finger();
                    this.app.signin_ui().add_fingerprint(finger);
                    cx.notify();
                })),
        );
        if !enrolled.is_empty() {
            row = row.child(
                Button::new(t!("Remove all"))
                    .id("remove-fingers")
                    .variant(ButtonVariant::Outline)
                    .enabled(free)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.app.signin_ui().remove_fingerprints();
                        cx.notify();
                    })),
            );
        }
        parts.push(row.into_any_element());
        Self::section(parts).into_any_element()
    }
}
