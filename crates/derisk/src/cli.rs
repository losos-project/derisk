//! The commands `derisk` takes, one function each, and what they share.

pub mod agent;
pub mod client;
pub mod headless;
pub mod hosted;
pub mod logging;
pub mod usage;

/// What a command returns; `main` turns the error into a report.
pub type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
