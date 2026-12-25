//! Reading a JSON file whole, and replacing one by rename.

use std::{fs, io::Write as _, path::Path};

use miette::{Context as _, IntoDiagnostic as _, Result};
use serde::{Serialize, de::DeserializeOwned};

pub(super) fn read<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let bytes = fs::read(path)
        .into_diagnostic()
        .with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_slice(&bytes)
        .into_diagnostic()
        .with_context(|| format!("parsing {}", path.display()))
}

pub(super) fn read_or_default<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .into_diagnostic()
            .with_context(|| format!("parsing {}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(error) => Err(error)
            .into_diagnostic()
            .with_context(|| format!("reading {}", path.display())),
    }
}

pub(super) fn write<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let temporary = path.with_extension(format!("json.{}.tmp", std::process::id()));
    let mut file = fs::File::create(&temporary)
        .into_diagnostic()
        .with_context(|| format!("creating {}", temporary.display()))?;
    file.write_all(&serde_json::to_vec_pretty(value).into_diagnostic()?)
        .into_diagnostic()?;
    file.sync_all().into_diagnostic()?;
    fs::rename(&temporary, path)
        .into_diagnostic()
        .with_context(|| format!("replacing {}", path.display()))
}

pub(super) fn update<T: Serialize + DeserializeOwned + Default, R>(
    path: &Path,
    edit: impl FnOnce(&mut T) -> R,
) -> Result<R> {
    let mut value = read_or_default::<T>(path)?;
    let result = edit(&mut value);
    write(path, &value)?;
    Ok(result)
}
