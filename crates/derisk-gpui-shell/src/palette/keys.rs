//! The palette's keys.

use gpui::{Context, Keystroke, Subscription, Window};

use super::{Body, Did, PaletteView, Place, Press};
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

    /// How the picked row stands to those around it.
    fn picked(&self) -> Option<Place> {
        match &self.palette.as_ref()?.body {
            Body::Search(rows, at) => rows.get(*at).map(|row| row.place),
            Body::Chat(_) => None,
        }
    }

    /// The key of the picked row, if that is a notification.
    fn picked_goes(&self) -> Option<String> {
        match &self.palette.as_ref()?.body {
            Body::Search(rows, at) => rows.get(*at).filter(|row| row.dismisses()),
            Body::Chat(_) => None,
        }
        .map(|row| row.key.clone())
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
        let picked = self.picked();
        let press = match stroke.key.as_str() {
            "tab" if held.shift => Press::Up,
            "down" | "tab" => Press::Down,
            "up" => Press::Up,
            "n" if held.control => Press::Down,
            "p" if held.control => Press::Up,
            "enter" => Press::Enter,
            "backspace" if empty => Press::Back,
            "left" if !held.modified() && matches!(picked, Some(Place::Open | Place::Within)) => {
                Press::Fold
            }
            "right" if at_end && !held.modified() && picked == Some(Place::Folded) => Press::Open,
            "delete" if at_end => match self.picked_goes() {
                Some(key) => Press::Dismiss(key),
                None => return false,
            },
            _ => return false,
        };
        self.stepped = matches!(press, Press::Down | Press::Up | Press::Fold);
        self.reply(Did::Pressed(press));
        true
    }
}
