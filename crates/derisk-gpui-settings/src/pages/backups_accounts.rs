//! The Backups page's sign-in to LosOS cloud and LosOS Git.

use derisk_system_settings::backup::{Prompt, Status, state::BackupUi};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Collapsible, Measure};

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
                .gap(Measure::space(8.0))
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
        let sign_in = |label: &'static str, cx: &mut Context<Self>| {
            Button::new(label)
                .enabled(free)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.app.backup_ui().sign_in_box();
                    cx.notify();
                }))
        };
        let known = status.cloud.is_some() || status.git.is_some();
        let mut parts = vec![if known {
            let again = sign_in(t!("Sign in again"), cx).variant(ButtonVariant::Outline);
            Frame::actions("accounts", t!("Accounts"), [again]).into_any_element()
        } else {
            Self::heading(t!("Accounts")).into_any_element()
        }];
        for (which, title, signed_in) in [
            ("cloud", t!("LosOS cloud"), &status.cloud),
            ("git", t!("LosOS Git"), &status.git),
        ] {
            let Some(login) = signed_in else {
                let line = div().px(Measure::space(8.0));
                let line = line.child(t!("%{title}: no account", title));
                parts.push(line.into_any_element());
                continue;
            };
            let disconnect = Button::new(t!("Disconnect"))
                .id(which)
                .variant(ButtonVariant::Outline)
                .enabled(free)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.app.backup_ui().sign_out(which);
                    cx.notify();
                }));
            let account = Frame::actions(format!("account-{which}"), title, [disconnect]);
            parts.push(account.detail(login.clone()).into_any_element());
        }
        if !known {
            let first = div().flex().child(sign_in(t!("Sign in"), cx));
            parts.push(first.into_any_element());
        }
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
        let form = Self::section(vec![
            self.text_row(cx, t!("Login"), Field::CloudName)
                .into_any_element(),
            self.text_row(cx, t!("Secret"), Field::CloudPassword)
                .into_any_element(),
            div()
                .flex()
                .child(
                    Button::new(t!("Connect"))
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
        ]);
        Collapsible::new("cloud-password", t!("With a password instead"))
            .child(form)
            .into_any_element()
    }
}
