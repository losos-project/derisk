//! The `.sig` file beside a plugin.

use miette::miette;
use ring::signature::{ED25519, UnparsedPublicKey};

use super::{SigningKey, TrustStore, hex::Hex};

/// A detached signature: algorithm, signer's public key and signature.
///
/// Written as three `name: value` lines:
///
/// ```yaml
/// algorithm: ed25519
/// public_key: <64 hex characters>
/// signature: <128 hex characters>
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    public_key: String,
    signature: String,
}

impl Signature {
    /// The only algorithm there is, written in every file so a later version
    /// can add another without guessing at an old one.
    const ALGORITHM: &str = "ed25519";
    /// Length of a raw public key, in bytes.
    pub(super) const PUBLIC_KEY_LEN: usize = 32;
    /// Length of a raw signature, in bytes.
    const SIGNATURE_LEN: usize = 64;

    /// Signs `payload` with `key`.
    #[must_use]
    pub fn create(key: &SigningKey, payload: &[u8]) -> Self {
        Self {
            public_key: key.public_key_hex(),
            signature: Hex::encode(&key.sign(payload)),
        }
    }

    /// The text of the `.sig` file.
    #[must_use]
    pub fn to_text(&self) -> String {
        format!(
            "algorithm: {}\npublic_key: {}\nsignature: {}\n",
            Self::ALGORITHM,
            self.public_key,
            self.signature
        )
    }

    /// Parses a `.sig` file, checking the algorithm and both hex fields.
    ///
    /// # Errors
    ///
    /// Fails when a field is missing, the algorithm is unknown, or a hex
    /// field is not the right length.
    pub fn from_text(text: &str) -> miette::Result<Self> {
        let field = |name: &str| {
            text.lines()
                .filter_map(|line| line.split_once(':'))
                .find(|(key, _)| key.trim() == name)
                .map(|(_, value)| value.trim().trim_matches(['\'', '"']).to_owned())
                .ok_or_else(|| miette!("The signature file has no `{name}` line."))
        };
        let algorithm = field("algorithm")?;
        if algorithm != Self::ALGORITHM {
            return Err(miette!(
                "The signature names an unknown algorithm `{algorithm}`."
            ));
        }
        let signature = Self {
            public_key: field("public_key")?,
            signature: field("signature")?,
        };
        signature.decode()?;
        Ok(signature)
    }

    /// Checks `payload` against this signature, and the signer against
    /// `trust`. Trust comes first, so a good signature from an unknown key
    /// says so rather than blaming the bytes.
    ///
    /// # Errors
    ///
    /// Fails when the signer is not trusted or the signature does not match.
    pub fn verify(&self, payload: &[u8], trust: &TrustStore) -> miette::Result<()> {
        let (public_key, signature) = self.decode()?;
        if !trust.trusts(&self.public_key) {
            return Err(miette!(
                help = trust.how_to_trust(&self.public_key),
                "The signature was made by the key {}, which is not trusted here.",
                self.public_key
            ));
        }
        UnparsedPublicKey::new(&ED25519, public_key.as_slice())
            .verify(payload, &signature)
            .map_err(|_| {
                miette!(
                    "The signature from key {} does not match the file: it changed after it was signed.",
                    self.public_key
                )
            })
    }

    /// Both hex fields as bytes, of their lengths.
    fn decode(&self) -> miette::Result<(Vec<u8>, Vec<u8>)> {
        Ok((
            Hex::decode(&self.public_key, Self::PUBLIC_KEY_LEN, "public key")?,
            Hex::decode(&self.signature, Self::SIGNATURE_LEN, "signature")?,
        ))
    }
}
