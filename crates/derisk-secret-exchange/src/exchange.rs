//! The dialog's side, from its first word to the password.

use alloc::{string::String, vec::Vec};

use aes::Aes128;
use cbc::{
    Encryptor,
    cipher::{BlockModeEncrypt as _, KeyIvInit as _, block_padding::Pkcs7},
};
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::{Error, group::Group, note::Note};

/// The keys for one program that asks.
pub struct Exchange {
    group: Group,
    private: Zeroizing<Vec<u8>>,
    public: Vec<u8>,
    key: Option<Zeroizing<[u8; 16]>>,
}

impl Exchange {
    /// A new pair of numbers, for which there is no key yet.
    ///
    /// # Errors
    /// When the system gives no random numbers.
    pub fn new() -> Result<Self, Error> {
        let (group, private) = (Group::new(), Group::private()?);
        let public = group.public(&private);
        Ok(Self {
            group,
            private,
            public,
            key: None,
        })
    }

    /// What the other side is told, first and whenever there is no password.
    #[must_use]
    pub fn hello(&self) -> String {
        Note::new().with("public", &self.public).into_text()
    }

    /// Hears what the other side says, which the key is made with the first
    /// time.
    ///
    /// # Errors
    /// When no key can be made with it.
    pub fn hear(&mut self, said: &str) -> Result<(), Error> {
        if self.key.is_some() {
            return Ok(());
        }
        let peer = Note::value(said, "public").ok_or(Error::Peer)?;
        let shared = self.group.shared(&self.private, &peer);
        let mut key = Zeroizing::new([0; 16]);
        Hkdf::<Sha256>::new(None, &shared.ok_or(Error::Peer)?)
            .expand(&[], key.as_mut())
            .map_err(|_| Error::Peer)?;
        self.key = Some(key);
        Ok(())
    }

    /// The `password`, for the other side alone.
    ///
    /// # Errors
    /// When the other side was not heard yet.
    pub fn send(&self, password: &str) -> Result<String, Error> {
        let key = self.key.as_ref().ok_or(Error::Early)?;
        let mut start = [0; 16];
        getrandom::fill(&mut start).map_err(|_| Error::Random)?;
        let cipher = Encryptor::<Aes128>::new_from_slices(key.as_ref(), &start);
        let cipher = cipher.map_err(|_| Error::Cipher)?;
        let secret = cipher.encrypt_padded_vec::<Pkcs7>(password.as_bytes());
        let note = Note::new().with("public", &self.public);
        Ok(note.with("secret", &secret).with("iv", &start).into_text())
    }
}
