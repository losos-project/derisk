//! Phones on the desktop. `derisk-connect.service` speaks KDE Connect's
//! protocol with the phones a person has paired. This library is what
//! Settings asks it over its socket, one JSON object a line each way.

#![deny(missing_docs)]

mod ask;
mod client;
mod phone;
#[cfg(feature = "service")]
pub mod service;

pub use ask::{Answer, Ask};
pub use client::{Client, Socket};
pub use phone::{Phone, Standing};
