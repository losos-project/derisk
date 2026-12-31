//! How flatpak is set up on the computer, as it says itself, for whatever
//! installs apps with it: the Store, and the browsers in Settings.
//!
//! Neither has a remote's name, address or folder in its code.

#![deny(missing_docs)]

mod remote;
mod setup;

pub use remote::Remote;
pub use setup::Setup;
