//! The top bar without a pointer: Super+B gives it the keys, Tab and the
//! arrows walk it, Enter and Space press, and Escape gives them back.

use mcsapi_compositor::{
    KeyInput, Keysym,
    smithay_gpui::{Input, Request, WindowId},
};

use crate::{Session, overlay::Key};

impl Session {
    /// Gives the bar the keys, at its first button.
    pub(crate) fn bar_focus(&mut self) {
        self.bar.keys = true;
        self.redraw = true;
        // A click left the focus where it was.
        for key in ["escape", "tab"] {
            self.bar_send(self.bar.root, Key::press(key));
        }
    }

    /// Takes them back.
    pub(super) fn bar_leave(&mut self) {
        if std::mem::take(&mut self.bar.keys) {
            self.redraw = true;
            self.bar_send(self.bar.root, Key::press("escape"));
        }
    }

    /// Gives a key to the bar, or to the menu that is open on top of it.
    /// Returns whether it has the keys.
    pub(crate) fn bar_key(&mut self, key: &KeyInput) -> bool {
        let menu = self.bar.placed.iter().rfind(|placed| placed.grab);
        let menu = menu.map(|placed| placed.window);
        // An open menu has them too when the mouse opened it.
        if !self.bar.keys && menu.is_none() {
            return false;
        }
        if key.sym == Keysym::Escape {
            match (menu, &self.bar.handle) {
                _ if !key.pressed => {}
                (Some(menu), Some(handle)) => handle.send(Request::Close(menu)),
                _ => self.bar_leave(),
            }
            return true;
        }
        for input in Key(key).inputs() {
            self.bar_send(menu.or(self.bar.root), input);
        }
        true
    }

    fn bar_send(&self, window: Option<WindowId>, input: Input) {
        if let (Some(handle), Some(window)) = (&self.bar.handle, window) {
            handle.send(Request::Input { window, input });
        }
    }
}
