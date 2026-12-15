//! The Users page's open person: name, role and removal.

use derisk_settings::users::Person;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, ToggleGroup};

use crate::{
    frame::Frame,
    settings::{SettingsWindow, field::Field},
};

impl SettingsWindow {
    /// What can be changed about `person`.
    pub(super) fn details(
        &mut self,
        person: &Person,
        free: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let blocked = self.app.users_ui().last_admin(person);
        let typed = self.typed(Field::Rename, cx);
        let changed = typed.trim() != person.real_name.trim()
            && !typed.trim().is_empty()
            && !typed.contains([':', '\n']);
        let input = self.field(Field::Rename, cx);
        let target = person.clone();
        let name = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child("Full name")
            .child(Input::new(&input).width(240.0))
            .child(
                Button::new("Save name")
                    .enabled(changed && free)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let text = this.typed(Field::Rename, cx);
                        this.app.users_ui().rename(&target, &text);
                        cx.notify();
                    })),
            );
        let target = person.clone();
        let role = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child("Account type")
            .child(
                ToggleGroup::new(
                    "role",
                    ["Administrator", "Standard"],
                    Some(usize::from(!person.admin)),
                )
                .on_select(cx.listener(
                    move |this, pick: &Option<usize>, _, cx| {
                        let admin = *pick == Some(0);
                        let stuck = !admin && this.app.users_ui().last_admin(&target).is_some();
                        if free && pick.is_some() && admin != target.admin && !stuck {
                            this.app.users_ui().set_admin(&target, admin);
                        }
                        cx.notify();
                    },
                )),
            );
        let mut parts = vec![name.into_any_element(), role.into_any_element()];
        parts.push(self.removal(person, blocked, free, cx));
        div()
            .pl(px(48.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .children(parts)
            .into_any_element()
    }

    /// The note and buttons that remove `person` or sign them out.
    fn removal(
        &mut self,
        person: &Person,
        blocked: Option<&'static str>,
        free: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ui = self.app.users_ui();
        let (me, confirming) = (ui.is_me(person), ui.confirming());
        let name = person.display_name().to_owned();
        let target = person.clone();
        let (note, label, danger): (String, String, bool) = if me {
            (
                "You cannot remove your own account. Your password is on the Sign-in page."
                    .to_owned(),
                String::new(),
                false,
            )
        } else if let Some(why) = blocked {
            (why.to_owned(), String::new(), false)
        } else if person.in_use && confirming {
            (
                "Signing them out closes their apps and their virtual machines. Anything they \
                 have not saved is lost."
                    .to_owned(),
                format!("Sign {name} out"),
                true,
            )
        } else if person.in_use {
            (
                format!("{name} is signed in. Their account can be removed once they sign out."),
                "Sign them out…".to_owned(),
                false,
            )
        } else if confirming {
            (
                "Their account and everything in their home folder will be deleted, their \
                 virtual machines too. This cannot be undone."
                    .to_owned(),
                format!("Remove {name}"),
                true,
            )
        } else {
            (String::new(), "Remove account…".to_owned(), false)
        };
        let mut row = div().flex().flex_wrap().items_center().gap(px(8.0));
        if !label.is_empty() {
            let (in_use, now) = (person.in_use, confirming);
            row = row.child(
                Button::new(label)
                    .id(format!("remove-{}", person.user_name))
                    .variant(if danger {
                        ButtonVariant::Destructive
                    } else {
                        ButtonVariant::Outline
                    })
                    .enabled(free)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        match (now, in_use) {
                            (false, _) => this.app.users_ui().ask(),
                            (true, true) => this.app.users_ui().sign_out(&target),
                            (true, false) => this.app.users_ui().remove(&target),
                        }
                        cx.notify();
                    })),
            );
            if confirming {
                row = row.child(
                    Button::new("Keep")
                        .variant(ButtonVariant::Outline)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.users_ui().keep();
                            cx.notify();
                        })),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(Frame::note(cx, note).w_full())
            .child(row)
            .into_any_element()
    }
}
