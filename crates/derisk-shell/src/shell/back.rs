//! Going back: one step out of whatever is on the screen.

use super::{Shell, error::Error, overlays::Overlay};
use derisk_actions::action::Effect;

impl Shell {
    /// [`Action::Back`](derisk_actions::action::Action::Back): what covers the
    /// windows goes first, the topmost one. Then it is the focused app's turn,
    /// and an app that says it has nowhere to go back to leaves the overview.
    pub(super) fn back(&mut self) -> Result<Vec<Effect>, Error> {
        if self.pending_confirmation().is_some() {
            return self.confirm(false);
        }
        if self.actions_open() {
            self.open_actions(false);
            return Ok(Vec::new());
        }
        if self.tutorial_visible() {
            return Ok(self.show_tutorial(Some(false)));
        }
        if self.hide_topmost() {
            return Ok(Vec::new());
        }
        let Some(window) = self.focused() else {
            return Ok(Vec::new());
        };
        let window = window.get();
        match self.menus.back(window) {
            Some((item, true)) => self.activate_menu(Some(window), item),
            // An app that does not list its menus is only asked with the key.
            None if !self.menus.says_all(window) => Ok(vec![Effect::Back { window }]),
            _ => {
                self.show(Overlay::Overview, Some(true));
                Ok(Vec::new())
            }
        }
    }
}
