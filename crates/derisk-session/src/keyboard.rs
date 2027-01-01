//! The keyboard: the layouts localed saved, which a running session follows,
//! and the F-row keys.

use std::path::Path;

use derisk_actions::keys::SuperTap;
use derisk_install::locale::{Keyboard, X11_KEYBOARD_CONF, saved_keyboard};
use derisk_services::hardware::{Hardware, Keys};
use mcsapi_compositor::{Command, Keysym};

use super::Session;

/// The session's part of it.
pub(super) struct Layer {
    /// The layouts as they were saved when last read. The display manager
    /// started the session with them.
    saved: Keyboard,
    /// What carries out the F-row keys, once the compositor runs.
    hardware: Option<Keys>,
    super_tap: SuperTap,
    /// Keys whose press the shell took for a shortcut or an F-row key:
    /// their releases are the shell's too, so a window never sees a
    /// release without a press.
    swallowed: Vec<Keysym>,
}

impl Layer {
    pub(super) fn new() -> Self {
        Self {
            saved: Self::read(),
            hardware: None,
            super_tap: SuperTap::default(),
            swallowed: Vec::new(),
        }
    }

    /// Has `keys` carry out the F-row keys from now on.
    pub(super) fn start(&mut self, keys: Keys) {
        self.hardware = Some(keys);
    }

    /// Carries out the F-row key `key`.
    pub(super) fn carry(&self, key: Hardware) {
        if let Some(keys) = &self.hardware {
            keys.press(key);
        }
    }

    /// Whether this key event completes a tap of Super.
    pub(super) fn tapped(&mut self, is_super: bool, pressed: bool) -> bool {
        self.super_tap.key(is_super, pressed)
    }

    /// Something else happened while Super was held: no tap.
    pub(super) fn no_tap(&mut self) {
        self.super_tap.cancel();
    }

    /// Whether the shell took `sym`, which is held since.
    pub(super) fn holds(&self, sym: Keysym) -> bool {
        self.swallowed.contains(&sym)
    }

    /// Remembers a key whose press the shell took, so its release is
    /// swallowed too. A release lost to a focus change must not pile up.
    pub(super) fn swallow(&mut self, sym: Keysym) {
        if self.swallowed.len() >= 8 {
            self.swallowed.remove(0);
        }
        self.swallowed.push(sym);
    }

    /// Whether the release of `sym` is the shell's.
    pub(super) fn release(&mut self, sym: Keysym) -> bool {
        let held = self.swallowed.iter().position(|held| *held == sym);
        held.map(|i| self.swallowed.swap_remove(i)).is_some()
    }

    fn read() -> Keyboard {
        saved_keyboard(Path::new(X11_KEYBOARD_CONF))
    }

    /// The command that makes the compositor type in `saved`, unless it does.
    fn follow(&mut self, saved: Keyboard) -> Option<Command> {
        if self.saved == saved {
            return None;
        }
        let command = Command::Keymap {
            layout: saved.layout.clone(),
            variant: saved.variant.clone(),
            options: saved.session_options(),
        };
        self.saved = saved;
        Some(command)
    }
}

impl Session {
    /// Types in the layouts chosen since, in Settings or with `localectl`.
    pub(super) fn take_keyboard(&mut self) {
        if self.execute {
            self.commands.extend(self.keyboard.follow(Layer::read()));
        }
    }
}

#[cfg(test)]
mod tests;
