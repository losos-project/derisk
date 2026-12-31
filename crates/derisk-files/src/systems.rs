//! The files of the other systems on this computer, such as Windows and
//! Ubuntu, and of its apps' own folders.
//!
//! LosOS's `losos-router` lists them and opens one as a folder (its
//! docs/router.md), starting the system if it is off. On a computer without
//! that program there are none.

use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

use crate::tool::Tool;

/// A system, or a folder of apps, whose files can be opened.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SystemFiles {
    key: String,
    name: String,
    /// Where they are, once they are open.
    folder: Option<PathBuf>,
}

impl SystemFiles {
    /// The ones there are now. It asks each system, so call it off the UI
    /// thread.
    #[must_use]
    pub fn found() -> Vec<Self> {
        Tool(OsStr::new("losos-router"))
            .run(&["systems"])
            .map(|listing| Self::listed(&listing))
            .unwrap_or_default()
    }

    /// The ones in what `losos-router systems` prints: one a line, with its
    /// key, its name and its folder, separated by tabs.
    #[must_use]
    pub fn listed(listing: &str) -> Vec<Self> {
        listing
            .lines()
            .filter_map(|line| {
                let mut fields = line.split('\t');
                Some(Self {
                    key: fields.next()?.to_owned(),
                    name: fields.next().filter(|name| !name.is_empty())?.to_owned(),
                    folder: fields
                        .next()
                        .filter(|folder| !folder.is_empty())
                        .map(PathBuf::from),
                })
            })
            .collect()
    }

    /// What people call it.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// What the system is known by, such as `windows`.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// The symbolic icon for it, unless it is a system with a picture.
    #[must_use]
    pub fn icon(&self) -> &'static str {
        match self.key.as_str() {
            "flatpak" => "applications-all",
            "downloads" => "folder-download",
            "terminal" => "utilities-terminal",
            _ => "computer",
        }
    }

    /// Whether `path` is in it.
    #[must_use]
    pub fn holds(&self, path: &Path) -> bool {
        let folder = self.folder.as_ref();
        folder.is_some_and(|folder| path.starts_with(folder))
    }

    /// Opens its files, and gives the folder they are at. It waits for the
    /// system to start, so call it off the UI thread.
    ///
    /// # Errors
    /// When they were not opened, with why.
    pub fn open(&self) -> Result<PathBuf, String> {
        let folder = Tool(OsStr::new("losos-router")).run(&["files", &self.key])?;
        Ok(PathBuf::from(folder.trim_end_matches('\n')))
    }

    /// The same, open at `folder`.
    pub(crate) fn at(&self, folder: &Path) -> Self {
        Self {
            folder: Some(folder.to_owned()),
            ..self.clone()
        }
    }
}
