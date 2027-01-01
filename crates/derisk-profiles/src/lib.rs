//! Who makes an app: their accounts on forges and social networks, and what
//! they posted there. The search starts from the app's ID read backwards, as
//! whoever owns `io.github.someone` or `example.com` made the app, and goes on
//! to what that one names as its own. Nothing is guessed from a similar name.

#![deny(missing_docs)]

mod account;
mod address;
mod fault;
mod feed;
mod finder;
mod forge;
mod html;
mod lead;
mod origin;
mod page;
mod plain;
mod post;
mod profile;
mod reading;
mod service;
mod web;
#[cfg(not(target_family = "wasm"))]
mod wire;

pub use account::Account;
pub use address::Address;
pub use fault::Fault;
pub use feed::Feed;
pub use finder::Finder;
pub use lead::{Lead, Proof};
pub use page::Page;
pub use plain::Plain;
pub use post::Post;
pub use profile::Profile;
pub use service::Service;
pub use web::{Answer, Web};
#[cfg(not(target_family = "wasm"))]
pub use wire::Wire;
