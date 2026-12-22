//! The Privacy page: the privacy display, device access for every app,
//! history and trash, and each Flatpak app's permissions.
//!
//! The switches at the top are settings and apply on Save; a switched-off
//! device is then denied to every Flatpak app in the portal permission
//! store, and switching it back on forgets those answers so apps ask
//! again. Changes to one app's permissions apply at once, like Flatseal,
//! because they live in Flatpak's own files rather than in derisk's.
//!
//! Those files are an [`Installation`]'s: this computer's own, or those of
//! the machine Flatpak runs in, which answers a moment later and is asked
//! again every frame until it has.

mod masters;
pub mod state;
