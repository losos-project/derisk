//! Ed25519 signatures on plugins a person installs, and the keys they trust.
//!
//! A plugin travels with a detached `<plugin>.wasm.sig`, which covers the
//! exact bytes of the file. A signature counts only when its signer's public
//! key is in the [`TrustStore`]: a perfect signature from an unknown key is
//! refused. The `.sig` format is the one pm wrote, so signatures made before
//! pm was dropped still verify.

mod hex;
mod key;
mod locations;
mod signature;
mod trust;

#[cfg(test)]
mod tests;

pub use key::SigningKey;
pub use locations::Locations;
pub use signature::Signature;
pub use trust::TrustStore;
