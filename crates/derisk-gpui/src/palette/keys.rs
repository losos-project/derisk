//! The palette's keys, and whose hand presses them.

use gpui::{Context, Keystroke, Subscription, Window};

use super::{Did, PaletteView, Press};

/// Who presses. The session says so in the order of the input itself, so
/// what an agent did is never taken for the person's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    /// Real input.
    Person,
    /// Input an agent injected.
    Agent,
}

impl Hand {
    /// The key that says the input after it is this hand's. No keyboard has
    /// it, and the session names every key it passes on itself.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Person => "derisk-hand-person",
            Self::Agent => "derisk-hand-agent",
        }
    }

    fn of(key: &str) -> Option<Self> {
        let hands = [Self::Person, Self::Agent];
        hands.into_iter().find(|hand| hand.key() == key)
    }
}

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
        if let Some(hand) = Hand::of(&stroke.key) {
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
            "c" | "x" if held.control => {
                self.copied(window, cx);
                return false;
            }
            _ => return false,
        };
        self.stepped = matches!(press, Press::Down | Press::Up);
        self.reply(Did::Pressed(press));
        true
    }

    /// Tells the session what the field is about to copy, since only it can
    /// give the clipboard to other apps.
    fn copied(&self, window: &mut Window, cx: &mut Context<Self>) {
        let before = cx.read_from_clipboard();
        cx.defer_in(window, move |this, _, cx| {
            let now = cx.read_from_clipboard();
            if now != before
                && let Some(text) = now.and_then(|item| item.text())
            {
                this.reply(Did::Copied(text));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::Hand;

    #[test]
    fn only_the_marks_name_a_hand() {
        assert_eq!(Hand::of(Hand::Agent.key()), Some(Hand::Agent));
        assert_eq!(Hand::of(Hand::Person.key()), Some(Hand::Person));
        assert_eq!(Hand::of("enter"), None);
    }
}
