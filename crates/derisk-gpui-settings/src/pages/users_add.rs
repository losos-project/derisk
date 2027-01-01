//! The Users page's form that adds someone.

use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, ToggleGroup};

use crate::{SettingsWindow, field::Field};
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    /// "Add someone", or the form it opens.
    pub(super) fn add_form(&mut self, free: bool, cx: &mut Context<Self>) -> AnyElement {
        if self.app.users_ui().adding().is_none() {
            return div()
                .flex()
                .child(
                    Button::new(t!("Add someone…"))
                        .variant(ButtonVariant::Outline)
                        .enabled(free)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.users_ui().start_adding();
                            cx.notify();
                        })),
                )
                .into_any_element();
        }
        self.take_typed(cx);
        let ui = self.app.users_ui();
        let admin = ui.adding().is_some_and(|n| n.admin);
        let problem = ui.problem();
        let hint = problem.clone().unwrap_or_else(|| {
            if admin {
                t!("They can change the system and other people's accounts.").to_owned()
            } else {
                t!("They can use apps and change their own settings.").to_owned()
            }
        });
        let parts = vec![
            Self::heading(t!("Add someone")).into_any_element(),
            self.text_row(cx, t!("Full name"), Field::NewReal)
                .into_any_element(),
            self.text_row(cx, t!("User name"), Field::NewUser)
                .into_any_element(),
            self.text_row(cx, t!("Password"), Field::NewPass)
                .into_any_element(),
            self.text_row(cx, t!("Confirm"), Field::NewAgain)
                .into_any_element(),
            self.row(
                t!("Account type"),
                ToggleGroup::new(
                    "new-role",
                    [t!("Standard"), t!("Administrator")],
                    Some(usize::from(admin)),
                )
                .on_select(cx.listener(|this, pick: &Option<usize>, _, cx| {
                    if let (Some(i), Some(new)) = (pick, this.app.users_ui().adding_mut()) {
                        new.admin = *i == 1;
                    }
                    cx.notify();
                })),
            )
            .into_any_element(),
            Frame::note(cx, hint).w_full().into_any_element(),
            div()
                .flex()
                .gap(px(8.0))
                .child(
                    Button::new(t!("Add"))
                        .enabled(problem.is_none() && free)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.users_ui().add();
                            this.clear_new(cx);
                            cx.notify();
                        })),
                )
                .child(
                    Button::new(t!("Cancel"))
                        .variant(ButtonVariant::Outline)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.users_ui().cancel_adding();
                            this.clear_new(cx);
                            cx.notify();
                        })),
                )
                .into_any_element(),
        ];
        Self::section(parts).gap(px(12.0)).into_any_element()
    }

    /// Moves what is typed in the form into the person being added, and
    /// the user name derived from the full name into its field.
    fn take_typed(&mut self, cx: &mut Context<Self>) {
        let real = self.typed(Field::NewReal, cx);
        let user = self.typed(Field::NewUser, cx);
        let (pass, again) = (
            self.typed(Field::NewPass, cx),
            self.typed(Field::NewAgain, cx),
        );
        let Some(new) = self.app.users_ui().adding_mut() else {
            return;
        };
        let mut derived = None;
        if real != new.real_name {
            new.set_real_name(real);
            if !new.user_name_edited {
                derived = Some(new.user_name.clone());
            }
        }
        if derived.is_none() && user != new.user_name {
            new.user_name = user;
            new.user_name_edited = true;
        }
        new.password = pass;
        new.confirm = again;
        if let Some(name) = derived {
            self.type_into(Field::NewUser, name, cx);
        }
    }

    /// Empties the form's fields.
    fn clear_new(&mut self, cx: &mut Context<Self>) {
        for field in [
            Field::NewReal,
            Field::NewUser,
            Field::NewPass,
            Field::NewAgain,
        ] {
            self.type_into(field, String::new(), cx);
        }
    }
}
