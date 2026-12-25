//! The on-screen keyboard's place in the bar.

use serde::{Deserialize, Serialize};

/// What the bar shows of the on-screen keyboard. It is part of the
/// [`Bar`](crate::Bar)'s own JSON object, hence the longer names there.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Keyboard {
    /// Whether a touch screen is in use or the keyboard shows, which gives
    /// the bar a button for it.
    #[serde(rename = "keyboard_button")]
    pub button: bool,
    /// Whether the keyboard is showing.
    #[serde(rename = "keyboard")]
    pub showing: bool,
}
