//! What the session asks of the programs around it, each kept off its
//! thread.
//!
//! - [`machines`]: virtual machines, and the windows that come from them.
//! - [`box_search`] and [`file_search`]: the palette's searches of LosOS
//!   boxes and of the file index.
//! - [`computer`]: the screenshots and accessibility trees agents are given.
//! - [`focus`] and [`power`]: GameMode's focus mode and the power profiles.
//! - [`ready`]: the Flatpak apps kept started, for the next click.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod box_search;
pub mod computer;
pub mod file_search;
pub mod focus;
pub mod machines;
pub mod power;
pub mod ready;
