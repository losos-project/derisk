//! Where a person's key and trusted keys live.

use std::path::{Path, PathBuf};

use miette::miette;

/// The folders under `$XDG_CONFIG_HOME` (or `$HOME/.config`) that signing uses.
#[derive(Debug, Clone)]
pub struct Locations {
    config: PathBuf,
}

impl Locations {
    /// The signing key, under the config folder.
    const KEY_FILE: &str = "derisk/signing.key";

    /// The person's config folder: `$XDG_CONFIG_HOME` when absolute, else
    /// `$HOME/.config`.
    ///
    /// # Errors
    ///
    /// Fails when neither names an absolute folder.
    pub fn from_environment() -> miette::Result<Self> {
        let absolute = |name: &str| {
            std::env::var_os(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
        };
        let config = absolute("XDG_CONFIG_HOME")
            .or_else(|| absolute("HOME").map(|home| home.join(".config")))
            .ok_or_else(|| miette!("Neither $XDG_CONFIG_HOME nor $HOME is an absolute folder."))?;
        Ok(Self { config })
    }

    /// The signing key's path.
    #[must_use]
    pub fn key(&self) -> PathBuf {
        self.config.join(Self::KEY_FILE)
    }

    /// The folder of trusted keys.
    #[must_use]
    pub fn trusted(&self) -> PathBuf {
        self.config.join(crate::TRUST_DIR)
    }

    /// The `.sig` path of the plugin at `plugin`.
    #[must_use]
    pub fn signature_of(plugin: &Path) -> PathBuf {
        let mut name = plugin.as_os_str().to_owned();
        name.push(".sig");
        PathBuf::from(name)
    }
}
