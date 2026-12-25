//! Plugins loaded from files: the system's, which only root can write, and
//! the person's own, which are signed.

use std::{
    fs,
    os::unix::fs::MetadataExt as _,
    path::{Path, PathBuf},
};

use miette::{IntoDiagnostic as _, Result, WrapErr as _, miette};

use crate::{Kind, Origin, Plugins, Signature, TRUST_DIR, TrustStore, plugins::reasons};

/// Largest plugin file loaded, so a stray file cannot stall the session
/// compiling it.
const MAX_PLUGIN_BYTES: u64 = 32 << 20;

impl<K: Kind> Plugins<K> {
    /// Loads the system's plugins from [`Kind::DIR`] under each of
    /// `data_dirs` (`$XDG_DATA_DIRS`): only files, in folders, that root
    /// owns and nobody else can write, since such a file is as trusted as
    /// derisk itself. Returns why each refused file was refused.
    pub fn load_system<'a>(
        &mut self,
        data_dirs: impl IntoIterator<Item = &'a Path>,
    ) -> Vec<miette::Report> {
        let mut errors = Vec::new();
        for dir in data_dirs.into_iter().map(|d| d.join(K::DIR)) {
            for path in plugin_files(&dir) {
                let result = root_only(&dir)
                    .and_then(|()| root_only(&path))
                    .and_then(|()| read_plugin(&path))
                    .and_then(|bytes| self.add(&bytes, Origin::System(path.clone())));
                if let Err(error) = result {
                    errors.push(miette!(
                        "not loading {}: {}",
                        path.display(),
                        reasons(&error)
                    ));
                }
            }
        }
        errors
    }

    /// Loads the person's plugins from `dir`, each with a `.sig` beside it
    /// by a key in `trust`. Returns why each refused file was refused.
    pub fn load_signed(&mut self, dir: &Path, trust: &TrustStore) -> Vec<miette::Report> {
        let mut errors = Vec::new();
        for path in plugin_files(dir) {
            let result = read_plugin(&path)
                .and_then(|bytes| verify(&path, &bytes, trust).map(|()| bytes))
                .and_then(|bytes| self.add(&bytes, Origin::Signed(path.clone())));
            if let Err(error) = result {
                errors.push(miette!(
                    "not loading {}: {}",
                    path.display(),
                    reasons(&error)
                ));
            }
        }
        errors
    }
}

/// The `.wasm` files in `dir`, sorted, so plugins load in a stable order.
fn plugin_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(read) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = read
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "wasm"))
        .collect();
    files.sort();
    files
}

/// Reads a plugin file, refusing one too large to be a plugin.
fn read_plugin(path: &Path) -> Result<Vec<u8>> {
    let size = fs::metadata(path).into_diagnostic()?.len();
    if size > MAX_PLUGIN_BYTES {
        return Err(miette!(
            "it is {size} bytes, more than the {MAX_PLUGIN_BYTES} a plugin may be"
        ));
    }
    fs::read(path).into_diagnostic()
}

/// Whether `path` is root's and nobody else's to write. A symlink is
/// judged by what it points at, which is how a Nix profile installs one.
fn root_only(path: &Path) -> Result<()> {
    let meta = fs::metadata(path).into_diagnostic()?;
    if meta.uid() != 0 || meta.mode() & 0o022 != 0 {
        return Err(miette!(
            help = "A system plugin must be owned by root and writable by nobody else; \
                    install your own under $XDG_DATA_HOME, signed.",
            "{} can be written by someone other than root",
            path.display()
        ));
    }
    Ok(())
}

/// Checks `bytes`, already read from `path`, against `path.sig`. The bytes
/// verified are the bytes compiled: the file is not read twice.
fn verify(path: &Path, bytes: &[u8], trust: &TrustStore) -> Result<()> {
    let mut sig = path.as_os_str().to_owned();
    sig.push(".sig");
    let sig = PathBuf::from(sig);
    let text = fs::read_to_string(&sig)
        .into_diagnostic()
        .wrap_err_with(|| {
            format!(
                "it has no signature at {}; sign it with `derisk-sign {}`; it trusts the key in \
             $XDG_CONFIG_HOME/{TRUST_DIR}",
                sig.display(),
                path.display()
            )
        })?;
    Signature::from_text(&text)?.verify(bytes, trust)
}

#[cfg(test)]
mod tests;
