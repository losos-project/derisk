//! Wallpapers from [Wallhaven](https://wallhaven.cc), through its free API.
//!
//! Nothing is asked of it until a [`Client`] is told to, and it is sent only
//! the [`Search`]: no account, no key. Only pictures rated safe for work are
//! asked for and shown. They belong to their authors, so a kept file is named
//! after the picture's page ([`Picture::page`]).

#![deny(missing_docs)]

mod answer;
mod client;
mod fault;
mod picture;
mod search;

pub use answer::Answer;
pub use client::Client;
pub use fault::Fault;
pub use picture::{Kind, Picture};
pub use search::{Order, Search};
