//! The keys a dialog answers.

use gpui::{App, Context, Focusable as _, Subscription, Window};

use super::{ActionRole, Sheet, view::SheetView};

impl SheetView {
    /// Enter presses the focused button, Escape cancels, Tab moves between
    /// the buttons and the arrows between the rows. The field binds some of
    /// them itself, which GPUI dispatches before key listeners, so they are
    /// caught before bindings are matched.
    pub(super) fn watch_keys(cx: &mut Context<Self>) -> Subscription {
        let this = cx.entity().downgrade();
        cx.intercept_keystrokes(move |event, window, cx| {
            let stroke = &event.keystroke;
            let back = stroke.modifiers.shift;
            let taken = this.update(cx, |this, cx| {
                // Enter ends a line of a report's note while that has the keys.
                let writes = stroke.key == "enter" && this.writing(window, cx);
                !writes && this.key(&stroke.key, back, window, cx)
            });
            if taken.unwrap_or_default() {
                cx.stop_propagation();
            }
        })
    }

    /// Whether the person writes a report's note.
    fn writing(&self, window: &Window, cx: &App) -> bool {
        let note = self.note.entity().read(cx).focus_handle(cx);
        self.sheet.as_ref().is_some_and(Sheet::noted) && note.is_focused(window)
    }

    /// Whether the dialog took `key`; `back` is Shift.
    fn key(&mut self, key: &str, back: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(sheet) = &self.sheet else {
            return false;
        };
        let (buttons, rows) = (sheet.actions.len(), sheet.rows.len());
        match key {
            "enter" => {
                if let Some(action) = self.focused {
                    self.press(action, cx);
                }
            }
            "escape" => self.press_role(ActionRole::Cancel, cx),
            "tab" if buttons > 0 => {
                let step = if back { buttons - 1 } else { 1 };
                self.focused = Some(self.focused.map_or(0, |at| (at + step) % buttons));
                self.moved = true;
                if sheet.paper.is_some() {
                    window.focus(&self.focus, cx);
                }
            }
            "down" | "up" if rows > 0 => {
                self.row = match key {
                    "down" => (self.row + 1).min(rows - 1),
                    _ => self.row.saturating_sub(1),
                };
                self.list.scroll_to_item(self.row);
            }
            _ => return false,
        }
        cx.notify();
        true
    }
}
