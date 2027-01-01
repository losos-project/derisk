//! The room that the display leaves the bar.

use serde::{Deserialize, Serialize};

/// What the display leaves the bar and its menus, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Room {
    #[serde(default, rename = "room")]
    under: f32,
    #[serde(default)]
    notch: f32,
    #[serde(default)]
    tight: bool,
}

impl Room {
    /// The screen has this much `under` the bar, and a `notch` this wide in
    /// the middle of it, or 0 without one.
    #[must_use]
    pub const fn new(under: f32, notch: f32) -> Self {
        Self {
            under,
            notch,
            tight: false,
        }
    }

    /// The same on a screen that is `tight`: too narrow for anything of the
    /// focused window on the bar but its app's name.
    #[must_use]
    pub const fn tight(self, tight: bool) -> Self {
        Self { tight, ..self }
    }

    /// Whether the bar has room for the app's name alone.
    #[must_use]
    pub const fn is_tight(self) -> bool {
        self.tight
    }

    /// How much of the screen is under the bar, for its menus, or 0 from a
    /// session that does not say.
    #[must_use]
    pub const fn under(self) -> f32 {
        self.under
    }

    /// How wide the display's notch is, in the middle of the bar, or 0
    /// without one.
    #[must_use]
    pub const fn notch(self) -> f32 {
        self.notch
    }
}
