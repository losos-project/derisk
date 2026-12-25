//! The keyboard: the window's own shortcuts, and every other key as the
//! bytes the shell reads.

use alacritty_terminal::{grid::Scroll, term::TermMode};
use winit::{
    event::{ElementState, KeyEvent},
    keyboard::{Key, NamedKey},
};

use super::App;
use crate::input;

impl App<'_> {
    /// The window's own keys: copy, paste, scrolling back, and the font
    /// size. `true` when `event` was one of them.
    fn shortcut(&mut self, event: &KeyEvent) -> bool {
        let mods = self.modifiers;
        let ctrl_shift = mods.control_key() && mods.shift_key();
        let character = match &event.logical_key {
            Key::Character(c) => c.to_lowercase(),
            _ => String::new(),
        };
        match (&event.logical_key, character.as_str()) {
            (_, "c") if ctrl_shift => {
                if let (Some(text), Some(clipboard)) =
                    (self.term.selection_to_string(), &self.clipboard)
                {
                    clipboard.store(text);
                }
            }
            (_, "v") if ctrl_shift => {
                if let Some(text) = self.clipboard.as_ref().and_then(|c| c.load().ok()) {
                    self.send(input::paste(&text, *self.term.mode()));
                }
            }
            (Key::Named(NamedKey::Insert), _) if mods.shift_key() => {
                if let Some(text) = self.clipboard.as_ref().and_then(|c| c.load_primary().ok()) {
                    self.send(input::paste(&text, *self.term.mode()));
                }
            }
            (
                Key::Named(
                    key @ (NamedKey::PageUp | NamedKey::PageDown | NamedKey::Home | NamedKey::End),
                ),
                _,
            ) if mods.shift_key() && !self.term.mode().contains(TermMode::ALT_SCREEN) => {
                self.term.scroll_display(match key {
                    NamedKey::PageUp => Scroll::PageUp,
                    NamedKey::PageDown => Scroll::PageDown,
                    NamedKey::Home => Scroll::Top,
                    _ => Scroll::Bottom,
                });
                self.redraw();
            }
            // foot's bindings, which the terminal it replaces taught.
            (_, "+" | "=") if mods.control_key() => self.set_zoom(self.zoom * 1.1),
            (_, "-") if mods.control_key() => self.set_zoom(self.zoom / 1.1),
            (_, "0") if mods.control_key() => self.set_zoom(1.0),
            _ => return false,
        }
        true
    }

    pub(super) fn key(&mut self, event: KeyEvent) {
        if event.state != ElementState::Pressed || self.shortcut(&event) {
            return;
        }
        let Some(bytes) = input::encode(
            &event.logical_key,
            event.text.as_deref(),
            self.modifiers,
            *self.term.mode(),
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
