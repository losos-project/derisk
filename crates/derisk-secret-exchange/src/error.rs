//! Why a password could not be handed over.

/// What went wrong.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
    /// The system gave no random numbers.
    #[error("there are no random numbers to make a key of")]
    Random,
    /// The other side said nothing that makes a key.
    #[error("the other side sent no usable public key")]
    Peer,
    /// A password was to be sent before there was a key.
    #[error("there is no key yet")]
    Early,
    /// The password could not be encrypted.
    #[error("the password could not be encrypted")]
    Cipher,
}
