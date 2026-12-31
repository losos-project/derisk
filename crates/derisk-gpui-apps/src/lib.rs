//! The windows of the core apps, a module each. Settings, the largest, is
//! `derisk-gpui-settings`; `derisk-gpui` opens any of them by its ID.

#![deny(missing_docs)]

pub mod calculator;
#[cfg(not(target_family = "wasm"))]
pub mod compatibility;
pub mod editor;
pub mod files;
#[cfg(not(target_family = "wasm"))]
pub mod machines;
pub mod monitor;
pub mod store;
#[cfg(not(target_family = "wasm"))]
pub mod viewer;
