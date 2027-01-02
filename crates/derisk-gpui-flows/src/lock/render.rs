//! What the lock screen shows, and the keys it answers.

use derisk_words::t;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Render, Styled, Subscription, Window, div,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, Measure, OsdHost};

use super::LockView;
use derisk_gpui_kit::login::LoginLook;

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

    /// What is under the clock, from top to bottom.
    fn column(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (text, error) = self.lock.message();
        let field = Input::new(&self.field)
            .padding(10.0, 7.0)
            .width(LoginLook::column_width());
        let mut column = vec![
            LoginLook::who(self.user.clone()).into_any_element(),
            div().flex_none().w_full().child(field).into_any_element(),
            self.typed.clone().into_any_element(),
            LoginLook::status(cx, text.to_owned(), error).into_any_element(),
        ];
        if self.switch {
            let switch = Button::new(t!("Switch user"))
                .id("switch-user")
                .variant(ButtonVariant::Secondary)
                .on_click(|_, _, _| Self::switch_user());
            let room = Measure::space(19.0);
            let switch = div().flex_none().pt(room).child(switch);
            column.push(switch.into_any_element());
        }
        column
    }
}

impl Render for LockView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let column = self.column(cx);
        LoginLook::screen(cx, &self.clock, Self::wallpaper(), column).child(OsdHost)
    }
}
