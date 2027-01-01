//! The palette's keys.

use gpui::{Context, Keystroke, Subscription, Window};

use super::{Body, Did, Kind, PaletteView, Press};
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

    /// Whether a group's rows are listed alone.
    fn is_inside(&self) -> bool {
        self.palette.as_ref().is_some_and(|p| p.inside.is_some())
    }

    /// Whether the picked row stands for more, which the arrow opens.
    fn picked_opens(&self) -> bool {
        let body = self.palette.as_ref().map(|palette| &palette.body);
        matches!(body, Some(Body::Search(rows, at)) if rows.get(*at).is_some_and(|row| row.kind == Kind::Group))
    }

    /// The key of the picked row, if that is a notification.
    fn picked_goes(&self) -> Option<String> {
        let Some(Body::Search(rows, at)) = self.palette.as_ref().map(|palette| &palette.body)
        else {
            return None;
        };
        let row = rows.get(*at).filter(|row| row.kind == Kind::Notification);
        row.map(|row| row.key.clone())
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
        let input = self.input.read(cx);
        let empty = input.text().is_empty();
        let at_end = input.cursor() == input.text().len();
        let press = match stroke.key.as_str() {
            "tab" if held.shift => Press::Up,
            "down" | "tab" => Press::Down,
            "up" => Press::Up,
            "n" if held.control => Press::Down,
            "p" if held.control => Press::Up,
            "enter" => Press::Enter,
            "backspace" if empty => Press::Back,
            "left" if empty && self.is_inside() => Press::Back,
            "right" if at_end && self.picked_opens() => Press::Open,
            "delete" if at_end => match self.picked_goes() {
                Some(key) => Press::Dismiss(key),
                None => return false,
            },
            _ => return false,
        };
        self.stepped = matches!(press, Press::Down | Press::Up);
        self.reply(Did::Pressed(press));
        true
    }
}
