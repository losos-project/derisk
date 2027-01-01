//! The phones that are paired, kept in a file.

use std::{collections::BTreeMap, fs, io, path::Path, path::PathBuf};

use rustls::pki_types::CertificateDer;
use serde::{Deserialize, Serialize};

/// What is kept of one phone.
#[derive(Clone, Deserialize, Serialize)]
struct Known {
    name: String,
    certificate: Vec<u8>,
}

/// What the file says.
#[derive(Clone, Default, Deserialize, Serialize)]
struct Kept {
    /// Whether a person has turned the service on.
    on: bool,
    /// The paired phones, by their IDs.
    phones: BTreeMap<String, Known>,
}

/// The paired phones, and whether they are called at all.
pub(super) struct Paired {
    file: PathBuf,
    kept: Kept,
}

impl Paired {
    pub(super) fn of(folder: &Path) -> io::Result<Self> {
        let file = folder.join("phones.json");
        let kept = match fs::read(&file) {
            Ok(text) => serde_json::from_slice(&text)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Kept::default(),
            Err(error) => return Err(error),
        };
        Ok(Self { file, kept })
    }

    pub(super) const fn on(&self) -> bool {
        self.kept.on
    }

    pub(super) fn turn(&mut self, on: bool) -> io::Result<()> {
        self.change(|kept| kept.on = on)
    }

    pub(super) fn has(&self, id: &str) -> bool {
        self.kept.phones.contains_key(id)
    }

    pub(super) fn certificate(&self, id: &str) -> Option<CertificateDer<'static>> {
        Some(self.kept.phones.get(id)?.certificate.clone().into())
    }

    /// Each one's ID and name.
    pub(super) fn names(&self) -> impl Iterator<Item = (&str, &str)> {
        let phones = self.kept.phones.iter();
        phones.map(|(id, known)| (id.as_str(), known.name.as_str()))
    }

    pub(super) fn add(
        &mut self,
        id: &str,
        name: &str,
        certificate: &CertificateDer<'_>,
    ) -> io::Result<()> {
        let known = Known {
            name: name.to_owned(),
            certificate: certificate.to_vec(),
        };
        self.change(|kept| kept.phones.insert(id.to_owned(), known))
    }

    pub(super) fn remove(&mut self, id: &str) -> io::Result<()> {
        if !self.has(id) {
            return Ok(());
        }
        self.change(|kept| kept.phones.remove(id))
    }

    /// Has `change` made in the file first, whole or not at all.
    fn change<Given>(&mut self, change: impl FnOnce(&mut Kept) -> Given) -> io::Result<()> {
        let mut kept = self.kept.clone();
        change(&mut kept);
        let new = self.file.with_extension("new");
        fs::write(&new, serde_json::to_vec(&kept)?)?;
        fs::rename(&new, &self.file)?;
        self.kept = kept;
        Ok(())
    }
}
