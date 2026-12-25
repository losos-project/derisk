//! Fingers and the pointer on the keyboard.

use std::collections::HashMap;

use derisk_nearest::Nearest;
use mcsapi::Geometry;

use super::{Key, Keyboard, Output};

/// What can be tapped.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    /// A key.
    Key(Key),
    /// A word in the strip, counted from the left.
    Word(usize),
}

/// What the pointer did since the last look.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Finger {
    /// Where it is.
    pub at: Option<(f32, f32)>,
    /// Where it went down, if it did. It may have moved on since.
    pub pressed: Option<(f32, f32)>,
    /// Whether it was lifted.
    pub released: bool,
}

/// Turns taps into typing. A key types when the finger is lifted from it;
/// one that slid off types nothing.
#[derive(Debug, Default)]
pub struct Touch {
    held: Option<Target>,
    /// Whether the finger is still on what it holds.
    on: bool,
    /// When Backspace deletes again, in seconds.
    again: Option<f64>,
    /// Whether it did while held.
    repeated: bool,
    typed: HashMap<Key, u64>,
}

impl Touch {
    /// How long Backspace is held before it repeats, in seconds.
    const PAUSE: f64 = 0.45;
    /// Between two of its repeats.
    const REPEAT: f64 = 0.06;
    /// Between a key's edge and its cell's, at the sides and over it.
    pub const GAP: (f32, f32) = (2.5, 4.0);

    /// What is under the finger.
    #[must_use]
    pub fn down(&self) -> Option<Target> {
        self.held.filter(|_| self.on)
    }

    /// How often `key` was typed.
    #[must_use]
    pub fn typed(&self, key: Key) -> u64 {
        self.typed.get(&key).copied().unwrap_or_default()
    }

    /// Whether time alone will type something.
    #[must_use]
    pub fn repeats(&self) -> bool {
        self.again.is_some()
    }

    /// Lets go of everything.
    pub fn lift(&mut self) {
        (self.held, self.on, self.again) = (None, false, None);
    }

    /// Follows the finger over `keyboard`, which fills `area`, and returns
    /// what that typed. `now` is in seconds.
    pub fn follow(
        &mut self,
        keyboard: &mut Keyboard,
        area: Geometry,
        finger: Finger,
        now: f64,
    ) -> Vec<Output> {
        let under = finger.at.and_then(|at| Self::under(keyboard, area, at));
        if let Some(at) = finger.pressed {
            self.lift();
            self.held = Self::under(keyboard, area, at);
            self.repeated = false;
        }
        self.on = self.held.is_some() && self.held == under;
        if finger.released {
            let tapped = self.down().filter(|_| !self.repeated);
            self.lift();
            return tapped.map_or_else(Vec::new, |target| self.tap(keyboard, target));
        }
        if self.down() != Some(Target::Key(Key::Backspace)) {
            self.again = None;
            return Vec::new();
        }
        match self.again {
            Some(at) if now >= at => {
                self.again = Some(now + Self::REPEAT);
                self.repeated = true;
                keyboard.press(Key::Backspace)
            }
            Some(_) => Vec::new(),
            None => {
                self.again = Some(now + Self::PAUSE);
                Vec::new()
            }
        }
    }

    fn tap(&mut self, keyboard: &mut Keyboard, target: Target) -> Vec<Output> {
        match target {
            Target::Key(key) => {
                *self.typed.entry(key).or_default() += 1;
                keyboard.press(key)
            }
            Target::Word(index) => {
                let word = keyboard.suggestions().into_iter().nth(index);
                word.map_or_else(Vec::new, |word| keyboard.choose(&word))
            }
        }
    }

    fn under(keyboard: &Keyboard, area: Geometry, at: (f32, f32)) -> Option<Target> {
        let words = Keyboard::suggestion_cells(area).into_iter().enumerate();
        let word = words
            .filter(|(_, cell)| Self::inside(*cell, (0.0, 0.0), at))
            .map(|(index, _)| Target::Word(index));
        let keys = keyboard
            .keys(area)
            .filter(|(_, cell)| Self::inside(*cell, Self::GAP, at))
            .map(|(key, _)| Target::Key(key));
        word.chain(keys).next()
    }

    fn inside(cell: Geometry, gap: (f32, f32), at: (f32, f32)) -> bool {
        let within = |at: f32, from: i32, size: i32, gap: f32| {
            let (start, end): (f32, f32) = (from.nearest(), (from + size).nearest());
            at >= start + gap && at < end - gap
        };
        within(at.0, cell.loc.x, cell.size.w, gap.0) && within(at.1, cell.loc.y, cell.size.h, gap.1)
    }
}
