//! Rebindable keyboard shortcuts, written `shortcut.<id> = Super+Shift+M`.
//!
//! A shortcut is a sequence of up to [`Keys::MAX`] chords, as in VS Code
//! and Zed: `shortcut.snap_left = Super+W Left` is Super+W, then Left.
//! After the first chord the shell waits for the next one and shows what
//! can follow it, so a family of related shortcuts can share one easy
//! prefix instead of each taking a chord of its own.
//!
//! The families (Super+1…9, Super+Shift+1…9, Super+arrows, Alt+Tab) stay
//! fixed: they are one rule over ten keys each, and a per-key table for them
//! would be noise.

mod chord;
mod key;
mod list;
mod modifiers;
#[cfg(test)]
mod tests;
mod text;

pub use chord::{Chord, Keys};
pub use key::KeyName;
pub use list::{Group, Shortcut};
pub use modifiers::{Modifier, Modifiers};
use text::EDITION;

/// What a sequence of chords typed so far means.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Resolved {
    /// It is a whole shortcut, and no longer one starts with it.
    Shortcut(Shortcut),
    /// It begins one or more longer shortcuts: wait for the next chord.
    Prefix,
    /// Nothing starts with it.
    Unbound,
}

/// The keys for each rebindable shortcut. `None` turns one off.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Shortcuts {
    keys: [Option<Keys>; Shortcut::ALL.len()],
    edition: u8,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            keys: Shortcut::ALL.map(|s| Some(s.default_keys())),
            edition: EDITION,
        }
    }
}

impl Shortcuts {
    /// The keys bound to `shortcut`.
    #[must_use]
    pub fn get(&self, shortcut: Shortcut) -> Option<Keys> {
        self.keys[shortcut as usize]
    }

    /// Binds `shortcut` to `keys`, or turns it off with `None`.
    pub fn set(&mut self, shortcut: Shortcut, keys: Option<Keys>) {
        self.keys[shortcut as usize] = keys;
    }

    /// Every bound shortcut and its keys, in [`Shortcut::ALL`]'s order.
    pub fn bound(&self) -> impl Iterator<Item = (Shortcut, Keys)> + '_ {
        Shortcut::ALL
            .into_iter()
            .filter_map(|s| self.get(s).map(|k| (s, k)))
    }

    /// What `typed` means. A shortcut that is also the start of a longer
    /// one waits for the next chord like a prefix would; the Settings app
    /// flags it as a clash, since it can then never run.
    pub fn resolve(&self, typed: &[Chord]) -> Resolved {
        if typed.is_empty() {
            return Resolved::Unbound;
        }
        let mut whole = None;
        for (shortcut, keys) in self.bound() {
            if !keys.starts_with(typed) {
                continue;
            }
            if keys.chords().len() > typed.len() {
                return Resolved::Prefix;
            }
            whole = whole.or(Some(shortcut));
        }
        whole.map_or(Resolved::Unbound, Resolved::Shortcut)
    }

    /// The shortcut exactly `chord` triggers, ignoring sequences. When two
    /// share a chord, the first in [`Shortcut::ALL`] wins.
    #[must_use]
    pub fn lookup(&self, chord: Chord) -> Option<Shortcut> {
        match self.resolve(&[chord]) {
            Resolved::Shortcut(s) => Some(s),
            _ => None,
        }
    }

    /// What may follow `typed`: each shortcut it begins, with the keys left
    /// to press. The shell shows these while it waits.
    pub fn continuations<'a>(
        &'a self,
        typed: &'a [Chord],
    ) -> impl Iterator<Item = (Shortcut, &'a [Chord])> + 'a {
        Shortcut::ALL.into_iter().filter_map(move |s| {
            let keys = self.keys[s as usize].as_ref()?;
            (keys.starts_with(typed) && keys.chords().len() > typed.len())
                .then(|| (s, &keys.chords()[typed.len()..]))
        })
    }

    /// Shortcuts that can never run: they share their keys with another
    /// one, or their keys begin another one's.
    #[must_use]
    pub fn clashes(&self) -> Vec<Shortcut> {
        self.bound()
            .filter(|(s, keys)| {
                self.bound()
                    .any(|(other, o)| other != *s && o.starts_with(keys.chords()))
                    || self
                        .bound()
                        .any(|(other, o)| other != *s && keys.starts_with(o.chords()))
            })
            .map(|(s, _)| s)
            .collect()
    }
}
