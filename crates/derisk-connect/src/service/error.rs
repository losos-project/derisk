//! What can go wrong with a phone.

use std::io;

/// Why a phone could not be talked to.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The network or a file.
    #[error(transparent)]
    Io(#[from] io::Error),
    /// TLS.
    #[error(transparent)]
    Tls(#[from] rustls::Error),
    /// This computer's certificate could not be made.
    #[error("cannot make a certificate: {0}")]
    Making(#[from] rcgen::Error),
    /// The phone's certificate cannot be read, or is not the one it had.
    #[error("the phone's certificate is not the one it was paired with")]
    Certificate,
    /// It is not who the network said it is, or speaks another protocol.
    #[error("the phone did not say who it is")]
    Identity,
    /// The bus.
    #[error(transparent)]
    Bus(#[from] zbus::Error),
}
