//! Following key presses over time: a shortcut of several chords, and a
//! bare tap of Super.

use derisk_settings_model::{Chord, Resolved, Shortcut, Shortcuts};

use super::{Key, Modifiers, action, actions::fixed, chord};
use crate::action::Action;

/// What one key press did to a [`Sequence`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Step {
    /// A shortcut is complete: perform this.
    Action(Action),
    /// The press began or continued a sequence; the shell waits for more.
    Pending,
    /// A sequence was under way and this press ended it without a match
    /// (or was Escape). The press is the shell's all the same.
    Cancelled,
    /// Not a shortcut: the key belongs to the focused window.
    Unbound,
}

/// The chords of a multi-key shortcut typed so far, like VS Code's
/// `Ctrl+K` waiting for its second chord.
///
/// While one is under way every key press belongs to the shell: the next
/// chord either completes a shortcut, continues a longer one, or cancels
/// the sequence, so a half-typed shortcut never leaks a letter into the
/// window.
#[derive(Clone, Debug, Default)]
pub struct Sequence {
    typed: Vec<Chord>,
}

impl Sequence {
    /// The chords pressed so far; empty when no sequence is under way.
    #[must_use]
    pub fn typed(&self) -> &[Chord] {
        &self.typed
    }

    /// Whether a sequence is waiting for its next chord.
    #[must_use]
    pub fn is_pending(&self) -> bool {
        !self.typed.is_empty()
    }

    /// Forgets a sequence under way.
    pub fn cancel(&mut self) {
        self.typed.clear();
    }

    /// Whether one press of `key` is all of `shortcut`.
    #[must_use]
    pub fn is_all_of(shortcut: Shortcut, all: &Shortcuts, mods: Modifiers, key: Key) -> bool {
        all.lookup(chord(mods, key)) == Some(shortcut)
    }

    /// Feeds a key press.
    pub fn press(&mut self, shortcuts: &Shortcuts, mods: Modifiers, key: Key) -> Step {
        if self.typed.is_empty() {
            if let Some(action) = fixed(mods, key) {
                return Step::Action(action);
            }
        } else if key == Key::Escape && mods == Modifiers::default() {
            self.typed.clear();
            return Step::Cancelled;
        }
        let first = self.typed.is_empty();
        self.typed.push(chord(mods, key));
        match shortcuts.resolve(&self.typed) {
            Resolved::Shortcut(shortcut) => {
                self.typed.clear();
                Step::Action(action(shortcut))
            }
            Resolved::Prefix => Step::Pending,
            Resolved::Unbound => {
                self.typed.clear();
                if first {
                    Step::Unbound
                } else {
                    Step::Cancelled
                }
            }
        }
    }
}

/// Detects a bare tap of the Super key (press and release with nothing in
/// between), which toggles the overview like GNOME and Windows.
#[derive(Clone, Copy, Debug, Default)]
pub struct SuperTap {
    armed: bool,
}

impl SuperTap {
    /// Feeds a key event; `is_super` says whether it is a Super key.
    /// Returns `true` when a release completes a tap.
    pub fn key(&mut self, is_super: bool, pressed: bool) -> bool {
        match (is_super, pressed) {
            (true, true) => {
                self.armed = true;
                false
            }
            (true, false) => std::mem::take(&mut self.armed),
            (false, _) => {
                self.armed = false;
                false
            }
        }
    }

    /// Cancels a pending tap (for example on a pointer click while held).
    pub fn cancel(&mut self) {
        self.armed = false;
    }
}
