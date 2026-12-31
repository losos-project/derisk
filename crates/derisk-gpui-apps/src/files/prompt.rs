//! The dialog that asks for a name or a drive's password.

use gpui::{
    AnyElement, Context, Div, Focusable as _, IntoElement, ParentElement, Styled, Window, div, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Dialog, ErrorAlert, Input, Tokens};

use super::Files;

impl Files {
    /// The open prompt's dialog, with why the last try failed.
    pub(super) fn prompt_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let prompt = self.app.prompt.as_ref()?;
        let this = cx.weak_entity();
        let buttons = div()
            .flex()
            .justify_end()
            .gap(px(8.0))
            .child(
                Button::new("Cancel")
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(|this, _, _, cx| this.cancel_prompt(cx))),
            )
            .child(
                Button::new("OK").on_click(cx.listener(|this, _, window, cx| {
                    this.submit(window, cx);
                })),
            );
        let dialog = Dialog::new(true, prompt.kind.label())
            .on_close(move |_, cx| {
                this.update(cx, Self::cancel_prompt).ok();
            })
            .child(
                Self::dialog_column()
                    .child(Input::new(&self.prompt))
                    .children(self.reason(cx))
                    .child(buttons),
            );
        Some(dialog.into_any_element())
    }

    /// What a dialog holds, as wide as the dialog is inside its padding.
    pub(super) fn dialog_column() -> Div {
        div().w(px(370.0)).flex().flex_col().gap(px(12.0))
    }

    /// Why the last try failed, in one line.
    fn reason(&self, cx: &Context<Self>) -> Option<Div> {
        let error = self.app.error()?;
        let reason = error.causes().last().map(ToString::to_string);
        let reason = reason.unwrap_or_else(|| error.to_string());
        Some(div().text_color(Tokens::get(cx).destructive).child(reason))
    }

    /// Why the last thing failed, until the person dismisses it.
    pub(super) fn error_alert(&self, cx: &mut Context<Self>) -> Option<ErrorAlert> {
        let error = self.app.error()?;
        Some(
            ErrorAlert::new(error).on_dismiss(cx.listener(|this, (): &(), _, cx| {
                this.app.error = None;
                this.app.status = None;
                cx.notify();
            })),
        )
    }

    /// Closes the prompt without doing what it asks, and forgets why it
    /// failed.
    pub(super) fn cancel_prompt(&mut self, cx: &mut Context<Self>) {
        self.app.prompt = None;
        self.app.error = None;
        self.app.status = None;
        self.sync(cx);
    }

    /// Does what the prompt asks.
    pub(super) fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((drive, password)) = self.app.take_password() {
            self.prompt.update(cx, |input, cx| input.set_text("", cx));
            self.open_drive(drive, Some(password), window, cx);
            return;
        }
        self.app.submit_prompt();
        self.sync(cx);
    }

    pub(super) fn action(&mut self, action: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.app.error = None;
        self.app.run_action(Some(action));
        self.show_prompt(window, cx);
    }

    /// Shows the prompt that the app has open, if any, ready to be typed in.
    pub(super) fn show_prompt(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync(cx);
        if self.app.prompt.is_some() {
            self.prompt.update(cx, |input, cx| input.focus(window, cx));
        }
    }

    /// Whether what is typed goes in the prompt's field.
    pub(super) fn is_prompt_focused(&self, window: &Window, cx: &Context<Self>) -> bool {
        self.prompt.focus_handle(cx).is_focused(window)
    }
}
