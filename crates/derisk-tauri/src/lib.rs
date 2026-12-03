//! The Store's backend as a Tauri window.
//!
//! The catalogue, sorting, search, flatpak orders and reviews are
//! `derisk-store`'s; this crate folds its worker's events into a model and
//! hands the frontend one finished view at a time. Only [`shell`] knows
//! about windows and the Tauri builder, so a compositor host can use the
//! same [`store`] and [`commands`] without one.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod commands;
pub mod menu;
pub mod shell;
pub mod store;
pub mod theme;
