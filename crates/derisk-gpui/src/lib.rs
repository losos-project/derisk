//! The derisk core apps drawn with GPUI.
//!
//! Each app is a [`Program`]. It runs as its own process and opens an ordinary
//! Wayland (or X11) window, so the compositor manages it like any other
//! client, and `derisk session` starts the binary beside its own.
//!
//! The windows are crates of their own: `derisk-gpui-apps` and
//! `derisk-gpui-settings` have the apps', `derisk-gpui-flows` the login and
//! lock screens', the installer's and the setup's, and `derisk-gpui-shell`
//! what the session draws over the desktop. `derisk-gpui-kit` is what they
//! are all made of. This crate opens each by its name.
//!
//! [`ask`] is the portal's consent dialog, run as `derisk-gpui ask` so the
//! portal can show it from its D-Bus service by spawning a process, and
//! [`pick`] its color and area pickers, run as `derisk-gpui pick`. Its file
//! picker is Files, run as `derisk-gpui choose`.
//!
//! ```console
//! $ cargo run -p derisk-gpui --features gpui -- org.derisk.calculator
//! $ cargo run -p derisk-gpui --features gpui -- ask --title "Take a screenshot?"
//! ```

#![deny(missing_docs)]

mod actions;
pub mod ask;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
mod choose;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
mod open;
pub mod pick;
pub mod program;
#[cfg(feature = "gpui")]
mod view;

#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub use choose::choose;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub use open::{run, run_with};
pub use program::Program;
#[cfg(feature = "gpui")]
pub use view::Root;
