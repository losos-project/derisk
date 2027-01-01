//! The Users page: everyone with an account here, their details, and the
//! form that adds someone.

use derisk_accounts::users::Person;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Spinner, Tokens};

use crate::{SettingsWindow, field::Field};
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn users(&mut self, cx: &mut Context<Self>) -> AnyElement {
        self.app.users_ui().update();
        let ui = self.app.users_ui();
        let busy = ui.busy().map(str::to_owned);
        let status = ui.status().cloned();
        let people = ui.people().to_vec();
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
        if !self.app.users_ui().me_admin() {
            parts.push(
                Frame::note(
                    cx,
                    t!("Adding, removing and changing someone asks for an administrator's password."),
                )
                .w_full()
                .into_any_element(),
            );
        }
        for person in &people {
            parts.push(self.person(person, busy.is_none(), cx));
        }
        if people.is_empty() {
            parts.push(Frame::note(cx, t!("No accounts could be read.")).into_any_element());
        }
        parts.push(self.add_form(busy.is_none(), cx));
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .children(parts)
            .into_any_element()
    }

    /// A person's picture, name and role, with their details when open.
    fn person(&mut self, person: &Person, free: bool, cx: &mut Context<Self>) -> AnyElement {
        let ui = self.app.users_ui();
        let (me, open) = (ui.is_me(person), ui.is_open(person));
        let t = Tokens::get(cx);
        let role = if person.admin {
            t!("Administrator")
        } else {
            t!("Standard")
        };
        let line = if me {
            t!(
                "%{user_name} · %{role} · You",
                user_name = person.user_name,
                role
            )
        } else {
            format!("{} · {role}", person.user_name)
        };
        let mut head = div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .size(px(36.0))
                    .flex_none()
                    .rounded_full()
                    .bg(Frame::tint(t.primary))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(person.initial()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().child(person.display_name().to_owned()))
                    .child(Frame::note(cx, line)),
            );
        if person.homed {
            let target = person.clone();
            head = head.child(
                Button::new(if open { t!("Done") } else { t!("Edit") })
                    .id(format!("edit-{}", person.user_name))
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.app.users_ui().toggle(&target);
                        this.type_into(Field::Rename, target.real_name.clone(), cx);
                        cx.notify();
                    })),
            );
        }
        let mut parts = vec![head.into_any_element()];
        if !person.homed {
            parts.push(
                Frame::note(cx, t!("This account is managed outside derisk.")).into_any_element(),
            );
        } else if open {
            parts.push(self.details(person, free, cx));
        }
        Self::section(parts).into_any_element()
    }
}
