//! The Backups page's sign-in to LosOS cloud and LosOS Git.

use derisk_system_settings::backup::{Prompt, Status, state::BackupUi};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant};

use crate::{SettingsWindow, field::Field};
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    /// The code to check against LosOS Login, and the link to it.
    pub(super) fn login_step(prompt: Prompt, cx: &mut Context<Self>) -> AnyElement {
        let link = prompt.link.clone();
        Self::section(vec![
            Frame::note(
                cx,
                t!(
                    "Open LosOS Login and sign in there. Check that it shows this code, then \
                 approve LosOS Desktop backups."
                ),
            )
            .w_full()
            .into_any_element(),
            Self::heading(prompt.code).into_any_element(),
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(
                    Button::new(t!("Open LosOS Login")).on_click(move |_, _, _| {
                        BackupUi::open_login(&link);
                    }),
                )
                .child(Frame::note(cx, prompt.link).min_w_0())
                .into_any_element(),
        ])
        .into_any_element()
    }

    pub(super) fn accounts(
        &mut self,
        status: &Status,
        free: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut parts = vec![Self::heading(t!("Sign in")).into_any_element()];
        for (which, title, signed_in) in [
            ("cloud", t!("LosOS cloud"), &status.cloud),
            ("git", t!("LosOS Git"), &status.git),
        ] {
            let mut row = div().flex().flex_wrap().items_center().gap(px(8.0));
            row = match signed_in {
                Some(login) => row
                    .child(div().min_w_0().child(t!(
                        "%{title}: signed in as %{login}",
                        title,
                        login
                    )))
                    .child(
                        Button::new(t!("Sign out"))
                            .id(which)
                            .variant(ButtonVariant::Outline)
                            .enabled(free)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.app.backup_ui().sign_out(which);
                                cx.notify();
                            })),
                    ),
                None => row.child(t!("%{title}: not signed in", title)),
            };
            parts.push(row.into_any_element());
        }
        parts.push(
            Frame::note(
                cx,
                t!(
                    "Sign in with LosOS Login, the box's own sign-in, in your browser, with your \
                 password and your second factor if you have one. This computer gets an app \
                 password for LosOS cloud and a token for LosOS Git of its own, which the box \
                 lists under your account; your password is never typed here."
                ),
            )
            .w_full()
            .into_any_element(),
        );
        let label = if status.cloud.is_some() || status.git.is_some() {
            t!("Sign in again with LosOS Login")
        } else {
            t!("Sign in with LosOS Login")
        };
        parts.push(
            div()
                .flex()
                .child(
                    Button::new(label)
                        .enabled(free)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.backup_ui().sign_in_box();
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        parts.push(self.cloud_password(free, cx));
        Self::section(parts).into_any_element()
    }

    /// The fallback for a box whose LosOS Login cannot sign backups in yet.
    fn cloud_password(&mut self, free: bool, cx: &mut Context<Self>) -> AnyElement {
        let (name, secret) = (
            self.typed(Field::CloudName, cx),
            self.typed(Field::CloudPassword, cx),
        );
        let ready = free && !name.trim().is_empty() && !secret.is_empty();
        Self::section(vec![
            Self::heading(t!("Sign in with a password instead")).into_any_element(),
            Frame::note(
                cx,
                t!(
                    "For a box whose LosOS Login cannot sign backups in yet: LosOS cloud only, and \
                 not for an account with a second factor."
                ),
            )
            .w_full()
            .into_any_element(),
            self.text_row(cx, t!("Name"), Field::CloudName)
                .into_any_element(),
            self.text_row(cx, t!("Password"), Field::CloudPassword)
                .into_any_element(),
            div()
                .flex()
                .child(
                    Button::new(t!("Sign in to LosOS cloud"))
                        .enabled(ready)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let name = this.typed(Field::CloudName, cx);
                            let secret = this.typed(Field::CloudPassword, cx);
                            this.app.backup_ui().sign_in_cloud(&name, &secret);
                            this.type_into(Field::CloudPassword, String::new(), cx);
                            cx.notify();
                        })),
                )
                .into_any_element(),
        ])
        .into_any_element()
    }
}
