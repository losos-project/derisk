//! The code that a person compares on both screens before pairing.

use std::fmt::Write;

use rustls::pki_types::CertificateDer;
use sha2::{Digest, Sha256};
use webpki::EndEntityCert;

use super::Error;

/// The code of one pairing.
pub struct Code;

impl Code {
    /// The start of a hash over both public keys, the greater first, and when
    /// the pairing was asked for.
    ///
    /// # Errors
    /// When a certificate has no public key in it.
    pub fn of(
        mine: &CertificateDer<'_>,
        theirs: &CertificateDer<'_>,
        timestamp: i64,
    ) -> Result<String, Error> {
        let (mine, theirs) = (Self::public_key(mine)?, Self::public_key(theirs)?);
        let (greater, lesser) = if mine < theirs {
            (theirs, mine)
        } else {
            (mine, theirs)
        };
        let hash = Sha256::new()
            .chain_update(greater)
            .chain_update(lesser)
            .chain_update(timestamp.to_string())
            .finalize();
        Ok(hash.iter().take(4).fold(String::new(), |mut code, byte| {
            let _ = write!(code, "{byte:02X}");
            code
        }))
    }

    fn public_key(certificate: &CertificateDer<'_>) -> Result<Vec<u8>, Error> {
        let certificate = EndEntityCert::try_from(certificate).map_err(|_| Error::Certificate)?;
        Ok(certificate.subject_public_key_info().to_vec())
    }
}
