//! What explains the desktop, drawn by GPUI inside the compositor: the tour,
//! the list of shortcuts, and the keys that may follow a shortcut's first
//! ones. Here is what they show and what the person did to them.

mod ask;
mod paint;
#[cfg(test)]
mod tests;

use derisk_actions::action::Action;
use derisk_gpui_shell::guide::{Drawn, Guide, GuideView, Hint, HintView, Press};
use derisk_shell_ui::tutorial;
use mcsapi_compositor::{KeyInput, KeyRoute, Keysym};

use super::{Session, overlay::Link};

/// Which of the two cards that dim the desktop is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Open {
    Tour,
    Help,
}

/// The session's part of them.
#[derive(Default)]
pub(super) struct Layer {
    pub(super) link: Link<GuideView>,
    pub(super) hints: Link<HintView>,
    open: Option<Open>,
    /// What the window was last told to show.
    shown: Option<Guide>,
    hint: Option<Hint>,
    /// Counts the times either was opened.
    opening: u64,
    /// Counts the hints.
    hinted: u64,
    /// The step of the tour.
    step: usize,
}

impl Session {
    /// The card that is open. The tour is over the shortcuts.
    fn guide_open(&self) -> Option<Open> {
        if self.shell.tutorial_visible() {
            Some(Open::Tour)
        } else {
            self.shell.shortcut_help_visible().then_some(Open::Help)
        }
    }

    /// Gives a key to the open card, which has them all: the arrows and
    /// Enter step through the tour, and Escape closes either.
    pub(super) fn guide_key(&mut self, key: &KeyInput) -> Option<KeyRoute> {
        let open = self.guide_open()?;
        let press = match (open, key.sym) {
            (_, Keysym::Escape) => Some(Press::Close),
            (Open::Tour, Keysym::Right | Keysym::Return | Keysym::KP_Enter) => Some(Press::Next),
            (Open::Tour, Keysym::Left) => Some(Press::Back),
            _ => None,
        };
        if let Some(press) = press.filter(|_| key.pressed) {
            self.guide_press(open, press);
        }
        Some(KeyRoute::Consume)
    }

    /// Takes what was pressed in the picture `drawn`, unless another is on
    /// screen by now.
    pub(super) fn guide_reply(&mut self, (drawn, press): (Drawn, Press)) {
        let shown = self.guide.shown.as_ref().map(|guide| guide.drawn);
        if let Some(open) = self.guide.open.filter(|_| shown == Some(drawn)) {
            self.guide_press(open, press);
        }
    }

    fn guide_press(&mut self, open: Open, press: Press) {
        self.redraw = true;
        let last = self.guide.step + 1 >= tutorial::STEPS.len();
        match press {
            Press::Back => self.guide.step = self.guide.step.saturating_sub(1),
            Press::Next if open == Open::Tour && !last => self.guide.step += 1,
            Press::Next | Press::Close => {
                let visible = Some(false);
                self.dispatch(vec![match open {
                    Open::Tour => Action::Tutorial { visible },
                    Open::Help => Action::ShortcutHelp { visible },
                }]);
            }
        }
    }
}
