//! Where each key goes: the lock screen, a dialog, a shortcut or a window.

use derisk_actions::{
    action::Action,
    keys::{Modifier, Modifiers, Step},
};
use mcsapi_compositor::{self as compositor, KeyInput, KeyRoute, Keysym};

use super::{layout_key::layout_key, session::Session};

impl Session {
    pub(super) fn key(&mut self, key: &KeyInput) -> KeyRoute {
        // Tracked before anything can return early, so a release behind
        // the lock screen still lets go of Super+drag.
        if matches!(key.sym, Keysym::Super_L | Keysym::Super_R) {
            self.shell.set_move_modifier(key.pressed);
        }
        if !key.pressed
            && let Some(i) = self.swallowed.iter().position(|s| *s == key.sym)
        {
            self.swallowed.swap_remove(i);
            return KeyRoute::Consume;
        }
        // Volume and the other F-row keys, even over a dialog: they are
        // not typed into a field. While locked, mcsapi currently forwards
        // every key to the locker first, so this runs only if it asks.
        if let Some(route) = self.hardware_key(key) {
            return route;
        }
        // Every key goes to the lock screen's field: no shortcut, and no
        // client.
        if self.lock.is_locked() {
            self.super_tap.cancel();
            return KeyRoute::Client;
        }
        // So do polkit's dialog, so nothing typed into it reaches a window
        // or triggers a shortcut, and a choice, a report or a hung window's
        // card, so Enter answers it.
        if self.dialog_open() {
            self.super_tap.cancel();
            return self.sheet_key(key);
        }
        let is_super = matches!(key.sym, Keysym::Super_L | Keysym::Super_R);
        if self.super_tap.key(is_super, key.pressed) {
            // A tap while a sequence waits takes it back, rather than
            // opening the overview over a half-typed shortcut.
            if self.sequence.is_pending() {
                self.cancel_sequence();
            } else {
                self.dispatch(vec![Action::Overview { visible: None }]);
            }
            return KeyRoute::Consume;
        }
        if is_super {
            return KeyRoute::Consume;
        }
        // The confirmation dialog takes every key until it is answered.
        if self.shell.pending_confirmation().is_some() {
            return self.sheet_key(key);
        }
        // Super+B moves keyboard focus into the top bar; Tab and Shift+Tab
        // walk it, Escape hands the keyboard back to the window.
        let logo = compositor::Modifier::Logo;
        if key.mods.holds(logo) && !Self::is_command(key) && key.sym == Keysym::b {
            if key.pressed {
                self.bar_focus();
            }
            return KeyRoute::Consume;
        }
        if self.shortcut_key(key) {
            return KeyRoute::Consume;
        }
        if let Some(route) = self.guide_key(key) {
            return route;
        }
        if self.shell.palette_visible() {
            if key.pressed && key.sym == Keysym::Escape {
                self.dispatch(vec![Action::Palette {
                    visible: Some(false),
                }]);
                return KeyRoute::Consume;
            }
            return self.palette_key(key);
        }
        if self.bar_key(key) {
            return KeyRoute::Consume;
        }
        let overview = self.shell.overview_visible();
        if overview && (self.widgets_key(key) || self.stage_key(key)) {
            return KeyRoute::Consume;
        }
        // With no window to type into, the search button has the focus (the
        // startup's dot lands there): typing opens the palette with it. The
        // overview is the same, since the assistant lives in the palette.
        if (overview || self.shell.focused().is_none())
            && key.pressed
            && !Self::is_command(key)
            && key
                .text
                .is_some_and(|c| !(c.is_control() || overview && c.is_whitespace()))
        {
            self.dispatch(vec![Action::Palette {
                visible: Some(true),
            }]);
            return self.palette_key(key);
        }
        if self.shell.overview_visible() {
            if key.pressed && key.sym == Keysym::Escape {
                self.dispatch(vec![Action::Overview {
                    visible: Some(false),
                }]);
                return KeyRoute::Consume;
            }
            return KeyRoute::Chrome;
        }
        KeyRoute::Client
    }

    /// Whether Ctrl or Alt is held, so that the key types nothing.
    fn is_command(key: &KeyInput) -> bool {
        [compositor::Modifier::Control, compositor::Modifier::Alt]
            .into_iter()
            .any(|modifier| key.mods.holds(modifier))
    }

    /// Carries out the shortcut a press ends, or keeps what is typed of one so
    /// far. Returns whether the key was for that.
    fn shortcut_key(&mut self, key: &KeyInput) -> bool {
        if !key.pressed {
            return false;
        }
        let mods: Modifiers = [
            (Modifier::Super, compositor::Modifier::Logo),
            (Modifier::Shift, compositor::Modifier::Shift),
            (Modifier::Ctrl, compositor::Modifier::Control),
            (Modifier::Alt, compositor::Modifier::Alt),
        ]
        .into_iter()
        .filter_map(|(modifier, held)| key.mods.holds(held).then_some(modifier))
        .collect();
        let step = match layout_key(key.sym) {
            Some(k) => self.sequence.press(&self.shortcuts, mods, k),
            // Shift, Ctrl and the like between two chords of a sequence
            // are how the next chord is typed, not the end of it.
            None if self.sequence.is_pending() => return true,
            None => Step::Unbound,
        };
        if step == Step::Unbound {
            return false;
        }
        self.swallow(key.sym);
        self.guide_hint();
        if let Step::Action(action) = step {
            self.dispatch(vec![action]);
        }
        true
    }

    /// Forgets a multi-key shortcut typed so far, and its hint.
    fn cancel_sequence(&mut self) {
        self.sequence.cancel();
        self.guide_hint();
    }

    /// Remembers a key whose press the shell took, so its release is
    /// swallowed too. A release lost to a focus change must not pile up.
    pub(super) fn swallow(&mut self, sym: Keysym) {
        if self.swallowed.len() >= 8 {
            self.swallowed.remove(0);
        }
        self.swallowed.push(sym);
    }
}
