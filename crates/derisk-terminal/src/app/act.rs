//! What the window does itself, whether by a key or from the menus.

use alacritty_terminal::{grid::Scroll, term::TermMode};
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::App;
use crate::input;

/// Copying, pasting, scrolling back and the font size.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Act {
    Copy,
    Paste,
    /// Pastes what was selected last, here or in another app.
    PasteSelected,
    Larger,
    Smaller,
    NormalSize,
    PageUp,
    PageDown,
    Top,
    Bottom,
}

impl Act {
    /// What `key` does with `held` down, unless it is the shell's.
    pub(super) fn of_key(key: &Key, held: ModifiersState, mode: TermMode) -> Option<Self> {
        let (control, shift) = (held.control_key(), held.shift_key());
        // A full-screen program has nothing to scroll back to.
        let scrolls = shift && !mode.contains(TermMode::ALT_SCREEN);
        Some(match key {
            Key::Character(typed) => match typed.to_lowercase().as_str() {
                "c" if control && shift => Self::Copy,
                "v" if control && shift => Self::Paste,
                // foot's bindings, which the terminal it replaces taught.
                "+" | "=" if control => Self::Larger,
                "-" if control => Self::Smaller,
                "0" if control => Self::NormalSize,
                _ => return None,
            },
            Key::Named(NamedKey::Insert) if shift => Self::PasteSelected,
            Key::Named(NamedKey::PageUp) if scrolls => Self::PageUp,
            Key::Named(NamedKey::PageDown) if scrolls => Self::PageDown,
            Key::Named(NamedKey::Home) if scrolls => Self::Top,
            Key::Named(NamedKey::End) if scrolls => Self::Bottom,
            _ => return None,
        })
    }
}

impl App<'_> {
    pub(super) fn carry_out(&mut self, act: Act) {
        match act {
            Act::Copy => {
                if let (Some(text), Some(clipboard)) =
                    (self.term.selection_to_string(), &self.clipboard)
                {
                    clipboard.store(text);
                }
            }
            Act::Paste => self.paste(self.clipboard.as_ref().and_then(|c| c.load().ok())),
            Act::PasteSelected => {
                self.paste(self.clipboard.as_ref().and_then(|c| c.load_primary().ok()));
            }
            Act::Larger => self.set_zoom(self.zoom * 1.1),
            Act::Smaller => self.set_zoom(self.zoom / 1.1),
            Act::NormalSize => self.set_zoom(1.0),
            Act::PageUp => self.scroll(Scroll::PageUp),
            Act::PageDown => self.scroll(Scroll::PageDown),
            Act::Top => self.scroll(Scroll::Top),
            Act::Bottom => self.scroll(Scroll::Bottom),
        }
    }

    fn paste(&self, text: Option<String>) {
        if let Some(text) = text {
            self.send(input::paste(&text, *self.term.mode()));
        }
    }

    fn scroll(&mut self, to: Scroll) {
        self.term.scroll_display(to);
        self.redraw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shell_keeps_its_own_keys() {
        let control = ModifiersState::CONTROL;
        let both = control | ModifiersState::SHIFT;
        let act = |key, held| Act::of_key(&Key::Character(key), held, TermMode::empty());
        assert_eq!(act("c".into(), control), None, "that interrupts");
        assert_eq!(act("C".into(), both), Some(Act::Copy));
        assert_eq!(act("-".into(), control), Some(Act::Smaller));

        let up = Key::Named(NamedKey::PageUp);
        let shift = ModifiersState::SHIFT;
        let within = |mode| Act::of_key(&up, shift, mode);
        assert_eq!(within(TermMode::empty()), Some(Act::PageUp));
        assert_eq!(within(TermMode::ALT_SCREEN), None);
    }
}
