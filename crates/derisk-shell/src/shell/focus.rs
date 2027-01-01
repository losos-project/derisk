//! Which window has the keyboard, and which ask for it.

use std::collections::BTreeSet;

use mcsapi::WindowId;

use super::{Shell, error::Error};
use derisk_actions::action::Effect;

impl Shell {
    /// The focused, visible window on the active workspace.
    #[must_use]
    pub fn focused(&self) -> Option<WindowId> {
        self.desktop
            .active()
            .focused()
            .filter(|w| !self.is_minimized(*w) && !self.is_waiting(*w))
    }

    /// Focuses `window`, or the modal dialog open over it, which keeps the
    /// keyboard until it closes. Returns the window focused.
    pub(super) fn focus(&mut self, window: WindowId) -> Result<WindowId, Error> {
        let ws = self
            .workspace_of(window)
            .ok_or(Error::UnknownWindow(window.get()))?;
        self.show_workspace(ws)?;
        let info = self.info_mut(window)?;
        info.minimized = false;
        info.picked();
        self.raise(window);
        let target = match self.modal_over(window) {
            Some(dialog) => {
                let info = self.info_mut(dialog)?;
                info.minimized = false;
                info.picked();
                self.raise(dialog);
                dialog
            }
            None => window,
        };
        self.desktop.focus(target)?;
        Ok(target)
    }

    /// The windows, the last used one first.
    pub(crate) fn last_used(&self) -> impl Iterator<Item = WindowId> + '_ {
        self.stack.iter().rev().copied()
    }

    pub(super) fn raise(&mut self, window: WindowId) {
        self.stack.retain(|w| *w != window);
        self.stack.push(window);
    }

    /// The modal dialog open over `window`, the innermost when a dialog
    /// opened another.
    fn modal_over(&self, window: WindowId) -> Option<WindowId> {
        let mut over = None;
        let mut at = window;
        // Bounded by the number of windows, should a client make a cycle.
        for _ in 0..self.windows.len() {
            let Some(next) = self
                .windows
                .iter()
                .find(|(_, i)| i.modal && i.parent == Some(at))
                .map(|(w, _)| *w)
            else {
                break;
            };
            over = Some(next);
            at = next;
        }
        over
    }

    /// Focuses the next visible window, or the previous one, as the person
    /// asked: one that waits for them counts too.
    pub(super) fn focus_visible(&mut self, forward: bool) {
        let count = self.desktop.active().windows().len();
        for _ in 0..count {
            let next = if forward {
                self.desktop.focus_next()
            } else {
                self.desktop.focus_previous()
            };
            let next = next.filter(|w| !self.is_minimized(*w));
            if let Some(w) = next {
                if let Some(info) = self.windows.get_mut(&w) {
                    info.picked();
                }
                self.raise(w);
                return;
            }
        }
    }

    /// Gives the keyboard to the window used last of those that show, when
    /// the one that had it went away: that one is in front already, so no
    /// other comes up over what the person sees. Never to one that waits
    /// for them.
    pub(super) fn focus_last_used(&mut self) {
        let here: BTreeSet<WindowId> = self.desktop.active().windows().collect();
        let shows =
            |w: &WindowId| here.contains(w) && !self.is_minimized(*w) && !self.is_waiting(*w);
        let next = self.last_used().find(shows);
        if let Some(next) = next {
            let _ = self.desktop.focus(next);
        }
    }

    /// [`Action::Minimize`](derisk_actions::action::Action::Minimize).
    pub(super) fn minimize(&mut self, window: Option<u64>) -> Result<Vec<Effect>, Error> {
        let w = self.target(window)?;
        self.info_mut(w)?.minimized = true;
        if self.desktop.active().focused() == Some(w) {
            self.focus_last_used();
        }
        Ok(Vec::new())
    }

    /// Asks for the person's attention on `window`, or stops asking. A
    /// focused window needs none; focusing it later clears it.
    ///
    /// # Errors
    /// There is no such window.
    pub fn set_attention(&mut self, window: WindowId, on: bool) -> Result<(), Error> {
        let focused = self.focused() == Some(window);
        self.info_mut(window)?.attention = on && !focused;
        Ok(())
    }

    /// Windows asking for attention, oldest first. One focused since, by
    /// whatever means, no longer is.
    pub fn wanting_attention(&self) -> impl Iterator<Item = WindowId> + '_ {
        let focused = self.focused();
        self.windows
            .iter()
            .filter(move |(w, i)| i.attention && Some(**w) != focused)
            .map(|(w, _)| *w)
    }
}
