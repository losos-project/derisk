//! What the caller of a phone is to do.

use std::net::SocketAddr;

use rustls::pki_types::CertificateDer;

/// Whom a call is for.
pub struct Errand {
    /// Where the phone may be.
    addresses: Vec<SocketAddr>,
    /// Its certificate, if it is paired.
    expected: Option<CertificateDer<'static>>,
}

impl Errand {
    pub(super) const fn new(
        addresses: Vec<SocketAddr>,
        expected: Option<CertificateDer<'static>>,
    ) -> Self {
        Self {
            addresses,
            expected,
        }
    }

    /// Where the phone may be.
    #[must_use]
    pub const fn addresses(&self) -> &[SocketAddr] {
        self.addresses.as_slice()
    }

    /// Its certificate, if it is paired.
    #[must_use]
    pub const fn expected(&self) -> Option<&CertificateDer<'static>> {
        self.expected.as_ref()
    }
}
