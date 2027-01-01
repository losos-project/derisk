//! What every derisk window drawn with GPUI is made of.
//!
//! - [`ThemeWatch`] and [`theme`]: the desktop's theme, followed while the
//!   window is open.
//! - [`frame`]: pages, headers and groups, the same in every app.
//! - [`menus`]: the keys of an app's menus, and the keyboard for them.
//! - [`AddressBox`]: the one box over a page, for paths and searches.
//! - [`Sidebar`]: the pages of an app, beside the one shown or folded away.
//! - [`RightClick`]: the menu of a right click; [`Question`]: the dialog
//!   that asks before something is lost.
//! - [`login`]: the look the login screen shares with the session's overlays.
//! - [`glyph`]: icons by name; [`say`]: what screen readers are told; and
//!   [`walk`]: going through a window with the arrow keys.
//! - `reading`, with the feature of that name: what a test reads in a
//!   window, such as the words that are there twice.
//! - [`run_view`]: opens a view in a window of its own.

#![deny(missing_docs)]

mod address;
pub mod frame;
pub mod glyph;
pub mod login;
pub mod menus;
mod question;
#[cfg(all(feature = "reading", not(target_family = "wasm")))]
pub mod reading;
mod right_click;
#[cfg(not(target_family = "wasm"))]
mod run;
pub mod say;
mod sidebar;
pub mod theme;
pub mod tint;
pub mod walk;
mod watch;

pub use address::AddressBox;
pub use question::Question;
pub use right_click::{RightClick, RightClicked};
#[cfg(not(target_family = "wasm"))]
pub use run::{Needed, launch, run_view};
pub use sidebar::{CloseSidebar, Sidebar};
pub use watch::ThemeWatch;
