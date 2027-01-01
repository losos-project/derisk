//! What the session asks of the programs around it, each kept off its
//! thread.
//!
//! - [`machines`]: virtual machines, and the windows that come from them.
//! - [`box_search`] and [`file_search`]: the palette's searches of LosOS
//!   boxes and of the file index.
//! - [`computer`]: the screenshots and accessibility trees agents are given.
//! - [`focus`] and [`power`]: GameMode's focus mode and the power profiles.
//! - [`hardware`]: volume, brightness, media, the touchpad and the display
//!   keys on a laptop's F-row.
//! - [`indicators`]: the units that the top bar has an icon for.
//! - [`ready`]: the Flatpak apps kept started, for the next click.

#![deny(missing_docs)]

pub mod box_search;
pub mod computer;
pub mod file_search;
pub mod focus;
pub mod hardware;
pub mod indicators;
pub mod machines;
pub mod power;
pub mod ready;

// The private bus the notification server is tested on.
#[cfg(test)]
#[path = "../../derisk-notifications/src/notifications/test_bus.rs"]
mod test_bus;
