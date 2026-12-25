//! A key with its modifiers, and sequences of them.

use std::fmt;

use super::{KeyName, Modifier, Modifiers};

/// A key with modifiers, such as `Super+Shift+M`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Chord {
    /// What is held with it.
    pub held: Modifiers,
    /// The key.
    pub key: KeyName,
}

impl Chord {
    /// A key with no modifiers.
    #[must_use]
    pub const fn bare(key: KeyName) -> Self {
        Self {
            held: Modifiers::none(),
            key,
        }
    }

    /// Parses `Super+Shift+M`: modifiers in any order and case, then one key.
    /// A chord that starts a shortcut needs Super, Ctrl or Alt, so a plain
    /// letter can never be taken away from the focused app; only keys that
    /// type nothing, such as Print and F1…F12, may go without.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::parse_any(text).filter(Chord::can_start)
    }

    /// Whether the chord may be the first of a shortcut (see [`Chord::parse`]).
    #[must_use]
    pub fn can_start(&self) -> bool {
        let held = [Modifier::Super, Modifier::Ctrl, Modifier::Alt];
        held.into_iter().any(|modifier| self.held.has(modifier)) || self.key.types_nothing()
    }

    /// Parses a chord with or without modifiers: what may follow the first
    /// chord of a sequence, when the shell already holds the keyboard.
    fn parse_any(text: &str) -> Option<Self> {
        let mut parts: Vec<&str> = text.split('+').map(str::trim).collect();
        let mut chord = Self::bare(KeyName::parse(parts.pop()?)?);
        for part in parts {
            let modifier = Modifier::parse(part)?;
            if chord.held.has(modifier) {
                return None;
            }
            chord.held = chord.held.with(modifier);
        }
        Some(chord)
    }
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.held, self.key)
    }
}

/// A shortcut's keys: one chord, or a sequence of them pressed one after
/// another (`Super+W Left`). Fixed-size, so
/// [`Shortcuts`](super::Shortcuts) stays `Copy`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Keys {
    chords: [Chord; Keys::MAX],
    len: u8,
}

impl Keys {
    /// The longest sequence: three chords is already more than anyone
    /// remembers, and VS Code stops at two.
    pub const MAX: usize = 3;

    /// One chord.
    #[must_use]
    pub fn one(chord: Chord) -> Self {
        Self {
            chords: [chord; Self::MAX],
            len: 1,
        }
    }

    /// Up to [`Keys::MAX`] chords, the first of which can start a shortcut
    /// ([`Chord::can_start`]).
    #[must_use]
    pub fn new(chords: &[Chord]) -> Option<Self> {
        let first = *chords.first()?;
        if chords.len() > Self::MAX || !first.can_start() {
            return None;
        }
        let mut keys = Self::one(first);
        keys.chords[..chords.len()].copy_from_slice(chords);
        keys.len = u8::try_from(chords.len()).ok()?;
        Some(keys)
    }

    /// Parses chords separated by spaces, as VS Code writes them, or by
    /// commas too: `Super+W Left`, `Ctrl+K, Ctrl+S`. The first chord needs
    /// a modifier, as [`Chord::parse`] says; the rest may be bare keys,
    /// since the shell already holds the keyboard by then.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let chords: Vec<Chord> = text
            .split_whitespace()
            .filter(|c| *c != ",")
            .map(|c| {
                // A separating comma, not the comma key (`Super+,`).
                let c = match c.strip_suffix(',') {
                    Some(rest) if !rest.is_empty() && !rest.ends_with('+') => rest,
                    _ => c,
                };
                Chord::parse_any(c)
            })
            .collect::<Option<_>>()?;
        Self::new(&chords)
    }

    /// The chords, in the order they are pressed.
    #[must_use]
    pub fn chords(&self) -> &[Chord] {
        &self.chords[..usize::from(self.len)]
    }

    /// Whether these keys begin with `prefix` (or are it).
    #[must_use]
    pub fn starts_with(&self, prefix: &[Chord]) -> bool {
        self.chords().starts_with(prefix)
    }
}

impl From<Chord> for Keys {
    fn from(chord: Chord) -> Self {
        Self::one(chord)
    }
}

impl fmt::Display for Keys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, chord) in self.chords().iter().enumerate() {
            if i > 0 {
                f.write_str(" ")?;
            }
            write!(f, "{chord}")?;
        }
        Ok(())
    }
}
