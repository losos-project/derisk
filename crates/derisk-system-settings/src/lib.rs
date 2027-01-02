//! The machine's own settings, which its services hold rather than derisk's
//! settings file.
//!
//! - [`system`]: updates, resets and what this machine is.
//! - [`computer`] and [`updates`]: its parts, and whether the system has a
//!   newer version.
//! - [`backup`], [`bluetooth`], [`keyboard`], [`printers`] and [`profiles`]:
//!   backups, devices, layouts and power.
//! - `network`, `encrypted_dns`, `phones` and `schizo`: Wi-Fi, DNS over TLS,
//!   phones and Tor, which the browser demo builds without.

#![deny(missing_docs)]

mod admin;
pub mod backup;
pub mod bluetooth;
pub mod computer;
#[cfg(not(target_family = "wasm"))]
pub mod encrypted_dns;
#[cfg(not(target_family = "wasm"))]
mod found;
pub mod keyboard;
#[cfg(not(target_family = "wasm"))]
pub mod network;
#[cfg(not(target_family = "wasm"))]
pub mod phones;
pub mod printers;
pub mod profiles;
#[cfg(not(target_family = "wasm"))]
pub mod schizo;
pub mod system;
pub mod updates;
