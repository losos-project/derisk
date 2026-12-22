//! What the lock screen shows, and the keys it answers.

use gpui::{
    Context, Div, IntoElement, ParentElement, Render, Styled, Subscription, Window, div, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Input};

use super::LockView;
use crate::login::LoginLook;

impl LockView {
    /// Enter sends what was typed, and any key wakes the reader. The field
    /// binds Enter itself, which gpui dispatches instead of key listeners,
    /// so the keystroke is caught before bindings are matched.
    pub(super) fn watch_keys(&mut self, cx: &mut Context<Self>) {
        let this = cx.entity().downgrade();
        self.keys = Some(cx.intercept_keystrokes(move |event, _, cx| {
            let enter = event.keystroke.key == "enter" && !event.keystroke.modifiers.modified();
            let _ = this.update(cx, |this, cx| {
                this.wake_reader();
                if enter && this.lock.login.editable() {
                    if let Some(request) = this.lock.login.submit() {
                        this.send_auth(request);
                    }
                    cx.notify();
                }
            });
            if enter {
                cx.stop_propagation();
            }
        }) as Subscription);
    }

    fn column(&self, cx: &mut Context<Self>) -> Div {
        let (text, error) = self.lock.message();
        let mut column = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .child(LoginLook::who(self.user.clone()))
            .child(
                div().w_full().child(
                    Input::new(&self.field)
                        .padding(10.0, 7.0)
                        .width(LoginLook::column_width()),
                ),
            )
            .child(LoginLook::status(cx, text.to_owned(), error));
        if self.switch {
            column = column.child(
                div().pt(px(16.0 + 3.0)).child(
                    Button::new("Switch user")
                        .id("switch-user")
                        .variant(ButtonVariant::Secondary)
                        .on_click(|_, _, _| Self::switch_user()),
                ),
            );
        }
        column
    }
}

impl Render for LockView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let column = self.column(cx);
        LoginLook::screen(cx, &self.clock, Self::picture(), column)
    }
}
