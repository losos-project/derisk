//! What every derisk window drawn with GPUI is made of.
//!
//! - [`ThemeWatch`] and [`theme`]: the desktop's theme, followed while the
//!   window is open.
//! - [`frame`]: pages, headers and cards, the same in every app.
//! - [`menus`]: the keys of an app's menus, and the keyboard for them.
//! - [`login`]: the look the login screen shares with the session's overlays.
//! - [`glyph`]: icons by name; [`say`]: what screen readers are told; and
//!   [`walk`]: going through a window with the arrow keys.
//! - [`run_view`]: opens a view in a window of its own.

#![deny(missing_docs)]

pub mod frame;
pub mod glyph;
pub mod login;
pub mod menus;
#[cfg(not(target_family = "wasm"))]
mod run;
pub mod say;
pub mod theme;
pub mod walk;
mod watch;

#[cfg(not(target_family = "wasm"))]
pub use run::{launch, run_view};
pub use watch::ThemeWatch;
