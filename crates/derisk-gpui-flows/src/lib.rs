//! The screens with nothing around them, each an overlay client: the login
//! screen ([`greeter`]), the [`lock`] screen, the [`installer`] and the
//! first-boot [`setup`]. They talk to the system (a Unix socket, PAM, the
//! disks), so they are not part of the browser demo.

#![deny(missing_docs)]

pub mod greeter;
pub mod installer;
pub mod lock;
pub mod setup;
#[cfg(test)]
mod tests;
mod typed_layout;
