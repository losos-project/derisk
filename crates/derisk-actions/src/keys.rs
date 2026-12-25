//! Keyboard shortcuts, as a mapping from the keys pressed to an [`Action`].
//!
//! The compositor host translates keysyms into [`Key`] and feeds every
//! press to a [`Sequence`] before forwarding it to the focused client. Keys
//! that start, continue or finish a shortcut are consumed by the shell.
//!
//! | Keys | Action |
//! | --- | --- |
//! | Super+Space | Toggle the command palette |
//! | Super (tap), Super+A | Toggle the overview |
//! | Super+/ | Show the keyboard shortcuts |
//! | Super+D | Show the desktop, or bring the windows back |
//! | Print | Take a screenshot |
//! | Super+←/→/↑/↓ | Snap, maximize, restore or minimize (Windows-style) |
//! | Super+1…9 | Switch workspace |
//! | Super+Shift+1…9 | Move the focused window to a workspace (one past the last opens a new one) |
//! | Super+Ctrl+←/→ | Previous / next workspace |
//! | Super+Ctrl+Shift+←/→ | Move the focused window to the previous / next workspace |
//! | Super+J / Super+K, Alt+Tab | Focus next / previous |
//! | Super+Shift+Enter | Promote to the main pane |
//! | Super+Q, Alt+F4 | Close |
//! | Super+H | Minimize |
//! | Alt+F10 | Maximize or restore |
//! | Super+F / Super+T | Float / tile |
//! | Super+Shift+T | Keep on top |
//! | Super+M / Super+Shift+M | Monocle / tall layout |
//! | Super+W then ←/→/Q/E/Z/C | Snap to a half or a quarter |
//! | Super+Enter, Super+E, Super+I | A terminal, Files, Settings |
//! | Super+O then E/M/C/V | Text Editor, System Monitor, Calculator, Machines |
//! | Super+L | Lock |
//! | Super+X then S/O/R/P | Suspend, log out, restart, power off |
//!
//! Everything but the families (digits, arrows, Alt+Tab, Alt+F4) can be
//! rebound in the Settings app, to one chord or a sequence of up to three
//! (see [`derisk_settings_model::Keys`]); see [`Sequence`].

use derisk_settings_model::{Chord, KeyName, Shortcuts};

use crate::action::Action;
use derisk_geom::snap::Direction;

mod actions;
mod sequence;
pub use actions::{TERMINAL, action};
pub use sequence::{Sequence, Step, SuperTap};

use actions::fixed;

/// Modifier state for a chord.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Mods {
    /// Super (logo) key.
    pub logo: bool,
    /// Shift.
    pub shift: bool,
    /// Control.
    pub ctrl: bool,
    /// Alt.
    pub alt: bool,
}

/// A key, independent of keyboard layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Key {
    /// An arrow key.
    Arrow(Direction),
    /// A digit 0–9 (top row or keypad).
    Digit(u8),
    /// A letter, lowercase.
    Letter(char),
    /// Enter or Return.
    Enter,
    /// Tab.
    Tab,
    /// Escape.
    Escape,
    /// The space bar.
    Space,
    /// Any other key a shortcut can name: punctuation, Print, F1…F12 and
    /// the editing keys.
    Other(KeyName),
}

impl Key {
    fn name(self) -> KeyName {
        match self {
            Key::Arrow(Direction::Left) => KeyName::Left,
            Key::Arrow(Direction::Right) => KeyName::Right,
            Key::Arrow(Direction::Up) => KeyName::Up,
            Key::Arrow(Direction::Down) => KeyName::Down,
            Key::Digit(d) => KeyName::Digit(d),
            Key::Letter(c) => KeyName::Letter(c),
            Key::Enter => KeyName::Enter,
            Key::Tab => KeyName::Tab,
            Key::Escape => KeyName::Escape,
            Key::Space => KeyName::Space,
            Key::Other(name) => name,
        }
    }
}

fn chord(mods: Mods, key: Key) -> Chord {
    Chord {
        logo: mods.logo,
        shift: mods.shift,
        ctrl: mods.ctrl,
        alt: mods.alt,
        key: key.name(),
    }
}

/// The action bound to a single chord with the default shortcuts, if any.
#[must_use]
pub fn binding(mods: Mods, key: Key) -> Option<Action> {
    binding_with(&Shortcuts::default(), mods, key)
}

/// The action bound to a single chord, with the rebindable shortcuts taken
/// from `shortcuts` (the Settings app's Shortcuts page). A rebound shortcut
/// leaves its old chord free. A chord that only starts a sequence binds
/// nothing on its own; [`Sequence`] waits for the rest.
#[must_use]
pub fn binding_with(shortcuts: &Shortcuts, mods: Mods, key: Key) -> Option<Action> {
    fixed(mods, key).or_else(|| shortcuts.lookup(chord(mods, key)).map(action))
}
