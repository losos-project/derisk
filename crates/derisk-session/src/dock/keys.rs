//! The keyboard while the app's actions are pulled up.

use mcsapi_compositor::{KeyInput, Keysym};

use crate::{Session, overlay::Key};

impl Session {
    /// Pulls the focused app's actions up for the keyboard, on a screen where
    /// the top bar has no menus. Returns whether there are any.
    pub(crate) fn dock_focus(&mut self) -> bool {
        if self.shell.dock().is_none() || self.shell.actions().is_empty() {
            return false;
        }
        self.redraw = true;
        self.shell.open_actions(true);
        self.dock.link.input(Key::press("tab"));
        true
    }

    /// Gives a key to the actions while they are pulled up: Escape folds
    /// them. Returns whether they had it.
    pub(crate) fn dock_key(&mut self, key: &KeyInput) -> bool {
        let open = self.shell.actions_open();
        if open && key.pressed && key.sym == Keysym::Escape {
            self.redraw = true;
            self.shell.open_actions(false);
        } else if open {
            for input in Key(key).inputs() {
                self.dock.link.input(input);
            }
        }
        open
    }
}
