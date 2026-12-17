//! The public keys a person trusts.

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use miette::{IntoDiagnostic, WrapErr};

use super::{Signature, hex::Hex};

/// A directory of `*.pub` files, each holding one public key as hex. An empty
/// store trusts nobody, so every check fails until a key is added.
#[derive(Debug, Clone)]
pub struct TrustStore {
    dir: PathBuf,
    keys: BTreeSet<String>,
}

impl TrustStore {
    /// Loads every `*.pub` in `dir`; a directory that is not there is an empty
    /// store.
    ///
    /// # Errors
    ///
    /// Fails when the directory cannot be read or a `*.pub` file is not one
    /// public key. A junk file is an error, not a skip: skipping it would
    /// quietly withdraw trust from a key the person believes is installed.
    pub fn load(dir: &Path) -> miette::Result<Self> {
        let mut keys = BTreeSet::new();
        if dir.exists() {
            let shown = dir.display();
            let entries = fs::read_dir(dir)
                .into_diagnostic()
                .wrap_err_with(|| format!("Could not read the trust directory {shown}"))?;
            for entry in entries {
                let path = entry.into_diagnostic()?.path();
                if path.extension().is_none_or(|extension| extension != "pub") || !path.is_file() {
                    continue;
                }
                let text = fs::read_to_string(&path)
                    .into_diagnostic()
                    .wrap_err_with(|| format!("Could not read {}", path.display()))?;
                let bytes = Hex::decode(text.trim(), Signature::PUBLIC_KEY_LEN, "public key")
                    .wrap_err_with(|| {
                        format!("The trusted key {} is not usable", path.display())
                    })?;
                keys.insert(Hex::encode(&bytes));
            }
        }
        Ok(Self {
            dir: dir.to_path_buf(),
            keys,
        })
    }

    /// Whether `public_key_hex` is trusted. Case is not significant.
    #[must_use]
    pub fn trusts(&self, public_key_hex: &str) -> bool {
        self.keys
            .iter()
            .any(|trusted| trusted.eq_ignore_ascii_case(public_key_hex))
    }

    /// Trusts `public_key_hex` from now on, as `<dir>/<key>.pub`.
    ///
    /// # Errors
    ///
    /// Fails when the key is not a public key in hex or the file cannot be
    /// written.
    pub fn add(&mut self, public_key_hex: &str, dir: &Path) -> miette::Result<()> {
        let bytes = Hex::decode(
            public_key_hex.trim(),
            Signature::PUBLIC_KEY_LEN,
            "public key",
        )?;
        let canonical = Hex::encode(&bytes);
        fs::create_dir_all(dir)
            .into_diagnostic()
            .wrap_err_with(|| format!("Could not create the trust directory {}", dir.display()))?;
        let path = dir.join(format!("{canonical}.pub"));
        fs::write(&path, format!("{canonical}\n"))
            .into_diagnostic()
            .wrap_err_with(|| format!("Could not write {}", path.display()))?;
        self.keys.insert(canonical);
        Ok(())
    }

    /// How to trust a key that was just refused.
    pub(super) fn how_to_trust(&self, public_key_hex: &str) -> String {
        let dir = self.dir.display();
        format!(
            "If the key is the publisher's, trust it: `mkdir -p {dir} && echo {public_key_hex} > {dir}/{public_key_hex}.pub`. {} key(s) are trusted now.",
            self.keys.len()
        )
    }
}
