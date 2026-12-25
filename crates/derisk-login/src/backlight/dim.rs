//! The dimming's state machine.

use std::{path::Path, time::Instant};

use super::{Backlight, CLASS_DIR, HOLD, dim_level, find, set};

/// What a password field is doing, frame by frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Field {
    /// A password prompt is on screen at all.
    pub shown: bool,
    /// Its field holds something.
    pub typed: bool,
    /// What was typed is being checked.
    pub checking: bool,
}

/// The dimming for one screen's password fields.
#[derive(Debug)]
pub struct PasswordDim {
    backlight: Option<Backlight>,
    /// The level before dimming and the level dimmed to, while dimmed.
    dimmed: Option<(u32, u32)>,
    /// Since when the field has been empty, while dimmed.
    empty_since: Option<Instant>,
}

impl PasswordDim {
    /// Dims `backlight`, or nothing without one.
    #[must_use]
    pub fn new(backlight: Option<Backlight>) -> Self {
        Self {
            backlight,
            dimmed: None,
            empty_since: None,
        }
    }

    /// The panel's backlight, from [`CLASS_DIR`].
    #[must_use]
    pub fn system() -> Self {
        Self::new(find(Path::new(CLASS_DIR)))
    }

    /// Whether the screen is dimmed now.
    #[must_use]
    pub fn is_dimmed(&self) -> bool {
        self.dimmed.is_some()
    }

    /// Follows `field` at `now`. Returns the level to set the backlight to
    /// when it should change, with the backlight's name.
    pub fn update(&mut self, field: Field, now: Instant) -> Option<(String, u32)> {
        let backlight = self.backlight.as_ref()?;
        let typing = field.shown && (field.typed || (field.checking && self.dimmed.is_some()));
        if typing {
            self.empty_since = None;
            if self.dimmed.is_some() {
                return None;
            }
            let current = backlight.brightness()?;
            let level = dim_level(current, backlight.max);
            self.dimmed = Some((current, level));
            return (level < current).then(|| (backlight.name.clone(), level));
        }
        self.dimmed?;
        if field.shown {
            let since = *self.empty_since.get_or_insert(now);
            if now.duration_since(since) < HOLD {
                return None;
            }
        }
        self.restore()
    }

    /// Ends the dimming: the level to put back, unless the brightness was
    /// changed meanwhile (the brightness keys), which then stays.
    pub fn restore(&mut self) -> Option<(String, u32)> {
        self.empty_since = None;
        let (before, level) = self.dimmed.take()?;
        let backlight = self.backlight.as_ref()?;
        (before != level && backlight.brightness() == Some(level))
            .then(|| (backlight.name.clone(), before))
    }
}

/// A screen that goes away dimmed (the greeter exiting as the session
/// starts) leaves the backlight as it found it.
impl Drop for PasswordDim {
    fn drop(&mut self) {
        if let Some((name, level)) = self.restore() {
            let _ = set(&name, level);
        }
    }
}
