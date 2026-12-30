//! What is installed, as the derisk shell sees it.
//!
//! - [`desktop`]: apps and their actions from freedesktop `.desktop` files.
//! - [`host`]: where the computer's own programs run.
//! - [`packed`]: derisk's own apps as Flatpaks.
//! - [`apps`]: an app's name and icon, looked up by the app ID its windows
//!   carry.

#![deny(missing_docs)]

pub mod apps;
pub mod desktop;
pub mod host;
#[cfg(unix)]
pub mod packed;
