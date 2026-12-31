//! The computer's own drives that are not open, such as a second disk or
//! another system's partition, and opening one.
//!
//! LosOS mounts none of them by itself. `losos-files` lists them and opens
//! one once an administrator has agreed (its docs/files-machine.md). On a
//! system without that program there are none.

use std::{collections::BTreeSet, ffi::OsStr, ffi::OsString, path::Path, path::PathBuf};

use crate::{Drive, tool::Tool};

/// A drive that can be opened.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClosedDrive {
    device: String,
    name: String,
    filesystem: String,
}

impl ClosedDrive {
    /// The ones there are now. It runs a program, so call it off the UI
    /// thread.
    #[must_use]
    pub fn found() -> Vec<Self> {
        Tool(OsStr::new("losos-files"))
            .run(&["drives"])
            .map(|listing| Self::listed(&listing))
            .unwrap_or_default()
    }

    /// The drives in what `losos-files drives` prints: one a line, with its
    /// device, its name and its filesystem first, separated by tabs.
    #[must_use]
    pub fn listed(listing: &str) -> Vec<Self> {
        listing
            .lines()
            .filter_map(|line| {
                let mut fields = line.split('\t');
                Some(Self {
                    device: fields.next()?.to_owned(),
                    name: fields.next().filter(|name| !name.is_empty())?.to_owned(),
                    filesystem: fields.next().unwrap_or_default().to_owned(),
                })
            })
            .collect()
    }

    /// Its label, or its size when it has none.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether it is encrypted, so that it needs its password.
    #[must_use]
    pub fn is_encrypted(&self) -> bool {
        matches!(self.filesystem.as_str(), "crypto_LUKS" | "BitLocker")
    }

    /// The symbolic icon for it.
    #[must_use]
    pub fn icon(&self) -> &'static str {
        match self.filesystem.as_str() {
            "iso9660" | "udf" => "media-optical",
            _ => "drive-harddisk",
        }
    }

    /// Opens it, with its `password` if it is encrypted, and gives the folder
    /// it is at. It waits for an administrator and for the drive, so call it
    /// off the UI thread.
    ///
    /// # Errors
    /// When it was not opened, with why.
    pub fn open(&self, password: Option<&str>) -> Result<PathBuf, String> {
        let tool = Tool(OsStr::new("losos-files"));
        let folder = tool.run_with(&["open", &self.device], password)?;
        Ok(PathBuf::from(folder.trim_end_matches('\n')))
    }
}

/// What [`ClosedDrive::found`] depends on. It is cheap to look at, so the
/// program only has to run again when this has changed.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Devices {
    there: BTreeSet<OsString>,
    open: BTreeSet<OsString>,
    mounted: Vec<Drive>,
}

impl Devices {
    /// The block devices, those that are open in LosOS's files machine, and
    /// what is mounted for the person.
    #[must_use]
    pub fn now() -> Self {
        Self {
            there: Self::names(Path::new("/sys/class/block")),
            open: Self::names(Path::new("/run/losos-files-drives")),
            mounted: Drive::mounted(),
        }
    }

    fn names(folder: &Path) -> BTreeSet<OsString> {
        derisk_sys::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .filter_map(|entry| Some(entry.ok()?.file_name()))
            .collect()
    }
}
