//! The keyboard on its way to a dialog.

use derisk_keyboard::Output;
use mcsapi_compositor::{KeyInput, KeyRoute, Keysym, smithay_gpui::Input};

use super::Act;
use crate::{Session, overlay::Key};

impl Session {
    /// Gives a key to the dialog on screen. An agent's only cancels it, with
    /// Escape.
    pub(crate) fn sheet_key(&mut self, key: &KeyInput) -> KeyRoute {
        if self.shell.synthetic_input() {
            if key.pressed && key.sym == Keysym::Escape {
                self.sheet_act(Act::Cancel, 0, String::new());
            }
            return KeyRoute::Consume;
        }
        let key = Key(key);
        if key.pastes() {
            return KeyRoute::Chrome;
        }
        for input in key.inputs() {
            self.sheet_input(input);
        }
        KeyRoute::Consume
    }

    /// Gives what the on-screen keyboard typed to the dialog's field.
    /// Returns whether there is one. Its Enter answers nothing: only a
    /// direct tap on the button may.
    pub(crate) fn sheet_typed(&mut self, typed: &Output) -> bool {
        let field = |q: &super::Question| {
            let asked = q.sheet.asked();
            let asked = asked.is_some_and(|asked| !asked.fields().is_empty());
            asked || q.sheet.field.is_some() || q.sheet.report().is_some()
        };
        if !self.sheet.shown.as_ref().is_some_and(field) || self.shell.synthetic_input() {
            return false;
        }
        if *typed != Output::Enter {
            self.sheet_input(Key::typed(typed));
        }
        true
    }

    /// Sends one input event to the dialog's window.
    pub(super) fn sheet_input(&self, input: Input) {
        if self.sheet.ready().is_some() {
            self.sheet.link.input(input);
        }
    }
}
