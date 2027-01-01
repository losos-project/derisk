//! Enter, Escape and Tab, in the box over the text and in the dialogs.

use derisk_editor::Asking;
use gpui::{Context, Focusable as _, Subscription, Window};

use super::Editor;

impl Editor {
    /// Watches for these keys. The fields bind Enter themselves, so the
    /// keystroke is caught before bindings are matched.
    pub(super) fn watch_keys(cx: &mut Context<Self>) -> Subscription {
        let this = cx.entity().downgrade();
        cx.intercept_keystrokes(move |event, window, cx| {
            let key = event.keystroke.key.as_str();
            let used = this.update(cx, |this, cx| match key {
                "tab" => this.next_field(window, cx),
                _ if event.keystroke.modifiers.modified() => false,
                "enter" => this.key(true, window, cx),
                "escape" => this.key(false, window, cx),
                _ => false,
            });
            if used.unwrap_or_default() {
                cx.stop_propagation();
            }
        })
    }

    /// Goes from one field of the dialog to the other. Whether there are two.
    fn next_field(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.app.asking != Some(Asking::Replacement) {
            return false;
        }
        let finding = self.find.focus_handle(cx).is_focused(window);
        let field = if finding { &self.replace } else { &self.find };
        window.focus(&field.focus_handle(cx), cx);
        true
    }

    /// Handles Enter (`enter`) or Escape. Whether the view used the key.
    fn key(&mut self, enter: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if let Some(asking) = self.app.asking {
            if !enter {
                self.stop_asking(cx);
                return true;
            }
            // On a button of the dialog, Enter presses that button.
            let fields = [&self.target, &self.find, &self.replace];
            let typing = fields.map(|field| field.focus_handle(cx).is_focused(window));
            let typing = typing.contains(&true);
            if typing {
                self.submit(asking, cx);
            }
            return typing;
        }
        if !self.location.focus_handle(cx).is_focused(window) {
            return false;
        }
        if enter {
            self.app.go_to_typed();
        } else {
            self.app.stop_finding();
            window.focus(&self.text.focus_handle(cx), cx);
        }
        self.sync(cx);
        true
    }

    /// Does what the dialog `asking` offers.
    pub(super) fn submit(&mut self, asking: Asking, cx: &mut Context<Self>) {
        match asking {
            Asking::Target => self.app.save_as(),
            Asking::Replacement => self.app.replace_all(),
        }
        self.sync(cx);
    }

    /// Closes the dialog, and forgets why saving failed.
    pub(super) fn stop_asking(&mut self, cx: &mut Context<Self>) {
        self.app.asking = None;
        self.app.error = None;
        cx.notify();
    }
}
