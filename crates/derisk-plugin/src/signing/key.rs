//! The private key a person signs plugins with.

use std::{
    fs::{self, OpenOptions, Permissions},
    io::Write as _,
    os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _},
    path::{Path, PathBuf},
};

use miette::{IntoDiagnostic, WrapErr, miette};
use ring::{
    rand::SystemRandom,
    signature::{Ed25519KeyPair, KeyPair as _},
};

use super::hex::Hex;

/// An Ed25519 key pair on disk (PKCS#8 v2), readable by its owner alone.
///
/// The private half is never shown: `Debug` prints the public key only.
pub struct SigningKey {
    pair: Ed25519KeyPair,
    path: PathBuf,
}

impl std::fmt::Debug for SigningKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SigningKey")
            .field("path", &self.path)
            .field("public_key", &self.public_key_hex())
            .finish_non_exhaustive()
    }
}

impl SigningKey {
    /// The key at `path`, made there first if there is none.
    ///
    /// # Errors
    ///
    /// Fails when an existing file is not a private, regular PKCS#8 v2
    /// Ed25519 key, or a new key cannot be made and written.
    pub fn load_or_create(path: &Path) -> miette::Result<Self> {
        if path.exists() {
            Self::load(path)
        } else {
            Self::create(path)
        }
    }

    /// Reads and checks an existing key file.
    fn load(path: &Path) -> miette::Result<Self> {
        let shown = path.display();
        let stat = fs::metadata(path)
            .into_diagnostic()
            .wrap_err_with(|| format!("Could not stat the signing key at {shown}"))?;
        if !stat.is_file() {
            return Err(miette!("The signing key {shown} is not a regular file."));
        }
        let mode = stat.permissions().mode() & 0o7777;
        if mode & 0o077 != 0 {
            return Err(miette!(
                help = format!("Run `chmod 600 {shown}`."),
                "The signing key {shown} is open to group or others (mode {mode:04o})."
            ));
        }
        let pkcs8 = fs::read(path)
            .into_diagnostic()
            .wrap_err_with(|| format!("Could not read the signing key at {shown}"))?;
        // `from_pkcs8` insists on v2, which carries the public key, and checks
        // the two halves against each other.
        let pair = Ed25519KeyPair::from_pkcs8(&pkcs8).map_err(|source| {
            miette!("The signing key {shown} is not a usable PKCS#8 v2 Ed25519 key: {source}")
        })?;
        Ok(Self {
            pair,
            path: path.to_path_buf(),
        })
    }

    /// Makes a key and writes it at `path`, mode 0600 from the start.
    fn create(path: &Path) -> miette::Result<Self> {
        let shown = path.display();
        if let Some(parent) = path.parent().filter(|parent| !parent.exists()) {
            fs::create_dir_all(parent)
                .into_diagnostic()
                .wrap_err_with(|| format!("Could not create {}", parent.display()))?;
            fs::set_permissions(parent, Permissions::from_mode(0o700))
                .into_diagnostic()
                .wrap_err_with(|| format!("Could not restrict {}", parent.display()))?;
        }
        let document = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
            .map_err(|_| miette!("The system random number generator refused to make a key."))?;
        // `create_new` with a mode: no moment when the umask leaves the key
        // readable, and no writing into a path someone else made first.
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
            .into_diagnostic()
            .wrap_err_with(|| format!("Could not create the signing key at {shown}"))?;
        file.write_all(document.as_ref())
            .and_then(|()| file.sync_all())
            .into_diagnostic()
            .wrap_err_with(|| format!("Could not write the signing key to {shown}"))?;
        let pair = Ed25519KeyPair::from_pkcs8(document.as_ref())
            .map_err(|source| miette!("The new key did not parse back: {source}"))?;
        Ok(Self {
            pair,
            path: path.to_path_buf(),
        })
    }

    /// The public key, lowercase hex. Safe to print.
    #[must_use]
    pub fn public_key_hex(&self) -> String {
        Hex::encode(self.pair.public_key().as_ref())
    }

    /// A detached signature over `payload`.
    #[must_use]
    pub fn sign(&self, payload: &[u8]) -> Vec<u8> {
        self.pair.sign(payload).as_ref().to_vec()
    }
}
