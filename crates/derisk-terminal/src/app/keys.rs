//! The keyboard: the window's own shortcuts, and every other key as the
//! bytes the shell reads.

use alacritty_terminal::grid::Scroll;
use winit::event::{ElementState, KeyEvent};

use super::{App, act::Act};
use crate::input;

impl App<'_> {
    pub(super) fn key(&mut self, event: &KeyEvent) {
        if event.state != ElementState::Pressed {
            return;
        }
        let mode = *self.term.mode();
        if let Some(act) = Act::of_key(&event.logical_key, self.modifiers, mode) {
            self.carry_out(act);
            return;
        }
        let Some(bytes) = input::encode(
            &event.logical_key,
            event.text.as_deref(),
            self.modifiers,
            mode,
        ) else {
            return;
        };
        // Typing brings the view back to the prompt and ends a selection,
        // as every terminal does.
        if self.term.grid().display_offset() != 0 {
            self.term.scroll_display(Scroll::Bottom);
            self.redraw();
        }
        if self.term.selection.take().is_some() {
            self.redraw();
        }
        self.send(bytes);
    }
}
