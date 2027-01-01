//! How a password crosses the session bus to gnome-keyring and GPG without
//! anyone else on it reading it. `README.md` says how.

#![no_std]
#![deny(missing_docs)]

extern crate alloc;

mod error;
mod exchange;
mod group;
mod note;

pub use error::Error;
pub use exchange::Exchange;
