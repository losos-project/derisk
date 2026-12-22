//! The palette's keys.

use gpui::{Context, Keystroke, Subscription, Window};

use super::{Did, PaletteView, Press};
use crate::overlay::Hand;

impl PaletteView {
    /// Catches the keys that are not for the field before it binds them.
    pub(super) fn watch_keys(cx: &mut Context<Self>) -> Subscription {
        let this = cx.entity().downgrade();
        cx.intercept_keystrokes(move |event, window, cx| {
            let stroke = &event.keystroke;
            let taken = this.update(cx, |this, cx| this.key(stroke, window, cx));
            if taken.unwrap_or_default() {
                cx.stop_propagation();
            }
        })
    }

    /// Whether the palette took the key.
    fn key(&mut self, stroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.window != Some(window.window_handle()) || self.palette.is_none() {
            return false;
        }
        if let Some(hand) = Hand::of(stroke) {
            self.hand = hand;
            return true;
        }
        let held = stroke.modifiers;
        let empty = self.input.read(cx).text().is_empty();
        let press = match stroke.key.as_str() {
            "down" => Press::Down,
            "up" => Press::Up,
            "tab" if held.shift => Press::Up,
            "tab" => Press::Down,
            "n" if held.control => Press::Down,
            "p" if held.control => Press::Up,
            "enter" => Press::Enter,
            "backspace" if empty => Press::Back,
            _ => return false,
        };
        self.stepped = matches!(press, Press::Down | Press::Up);
        self.reply(Did::Pressed(press));
        true
    }
}
