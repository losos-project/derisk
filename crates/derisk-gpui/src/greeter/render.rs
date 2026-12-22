//! What the login screen shows, and the keys it answers.

use derisk_login::greetd::Phase;
use gpui::{Context, Div, IntoElement, ParentElement, Render, Styled, Subscription, Window, div};
use mcsapi_components_gpui::Input;

use super::{Greeter, stage::Stage};
use crate::{login::LoginLook, theme::DesktopTheme};

impl Greeter {
    /// Enter sends what was typed, and Escape goes back to the name. The
    /// field binds Enter itself, which gpui dispatches instead of key
    /// listeners, so the keystroke is caught before bindings are matched.
    pub(super) fn watch_keys(&mut self, cx: &mut Context<Self>) {
        let this = cx.entity().downgrade();
        self.keys = Some(cx.intercept_keystrokes(move |event, window, cx| {
            let key = event.keystroke.key.as_str();
            if (key != "enter" && key != "escape") || event.keystroke.modifiers.modified() {
                return;
            }
            let enter = key == "enter";
            let _ = this.update(cx, |this, cx| this.key(enter, window, cx));
            cx.stop_propagation();
        }) as Subscription);
    }

    fn key(&mut self, enter: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.login.editable() {
            return;
        }
        if !enter {
            let request = self.login.back();
            self.send(request, cx);
        } else if let Some(user) = self.typed_user_with_session() {
            self.switch_to(user);
        } else {
            let request = self.login.submit();
            self.send(request, cx);
        }
        self.follow_question(window, cx);
        cx.notify();
    }

    /// A name typed for someone signed in already goes to their session
    /// too, the same as picking them.
    fn typed_user_with_session(&self) -> Option<usize> {
        if *self.login.phase() != Phase::User {
            return None;
        }
        let name = self.login.username.trim();
        self.users
            .iter()
            .position(|u| u.name == name && u.session.is_some())
    }

    /// The column under the clock.
    fn column(&self, cx: &mut Context<Self>) -> Div {
        let mut column = div().w_full().flex().flex_col().items_center();
        if self.shown.stage() == Stage::User {
            if self.offers_people() {
                column = column.child(self.people(cx));
            }
        } else {
            column = column.child(LoginLook::who(self.login.username.clone()));
        }
        let field = div()
            .relative()
            .w_full()
            .child(
                Input::new(&self.field)
                    .padding(10.0, 7.0)
                    .width(LoginLook::column_width()),
            )
            .child(self.probe.element());
        let (text, error) = match self.login.notice() {
            Some(notice) => (notice.text.clone(), notice.error),
            None => (self.login.status().to_owned(), false),
        };
        column
            .child(field)
            .child(LoginLook::status(cx, text, error))
    }
}

impl Render for Greeter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let column = self.column(cx);
        let screen = LoginLook::screen(cx, &self.clock, None, column);
        match cx.try_global::<DesktopTheme>() {
            Some(theme) if self.arrival.moving() => screen.child(self.arrival.element(&theme.0)),
            _ => screen,
        }
    }
}
