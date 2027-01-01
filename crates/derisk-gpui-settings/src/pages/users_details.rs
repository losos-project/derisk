//! The Users page's open person: name, role and removal.

use derisk_accounts::users::Person;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, Measure, ToggleGroup};

use crate::{SettingsWindow, field::Field};
use derisk_gpui_kit::frame::Frame;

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
            .gap(Measure::space(8.0))
            .child(t!("Name"))
            .child(Input::new(&input).width(240.0))
            .child(
                Button::new(t!("Save"))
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
            .gap(Measure::space(8.0))
            .child(t!("Type"))
            .child(
                ToggleGroup::new(
                    "role",
                    [t!("Administrator"), t!("Standard")],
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
            .pl(Measure::space(48.0))
            .flex()
            .flex_col()
            .gap(Measure::space(10.0))
            .children(parts)
            .into_any_element()
    }

    /// The note and the button that remove `person` or sign them out.
    fn removal(
        &mut self,
        person: &Person,
        blocked: Option<&'static str>,
        free: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let is_me = self.app.users_ui().is_me(person);
        let name = person.display_name();
        let (note, label) = if is_me {
            let why =
                t!("You cannot remove your own account. Your password is on the Sign-in page.");
            (why.to_owned(), None)
        } else if let Some(why) = blocked {
            (why.to_owned(), None)
        } else if person.in_use {
            let why = t!(
                "%{name} is signed in. Their account can be removed once they sign out.",
                name
            );
            (why, Some(t!("Log them out…")))
        } else {
            (String::new(), Some(t!("Remove account…")))
        };
        let button = label.map(|label| {
            Button::new(label)
                .id(format!("remove-{}", person.user_name))
                .variant(ButtonVariant::Outline)
                .enabled(free)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.app.users_ui().ask();
                    cx.notify();
                }))
        });
        Frame::group()
            .items_start()
            .child(Frame::note(cx, note).w_full())
            .children(button)
            .into_any_element()
    }
}
