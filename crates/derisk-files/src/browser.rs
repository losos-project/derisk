//! What Files browses: the open folder's listing, its order and its
//! selection.

mod clipboard;
mod edit;
mod history;

use std::{
    collections::BTreeSet,
    io,
    path::{Path, PathBuf},
};

use crate::fs_ops::{self, Entry, Kind, Trash};

/// Column the listing is sorted by. Folders always come first.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SortKey {
    /// Case-insensitive name.
    #[default]
    Name,
    /// Size in bytes.
    Size,
    /// Modification time.
    Modified,
}

/// Whether a paste copies or moves.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClipboardOp {
    /// Leave the originals in place.
    Copy,
    /// Move the originals; the clipboard empties after pasting.
    Cut,
}

/// The file manager's state, independent of any UI.
#[derive(Debug)]
pub struct Browser {
    cwd: PathBuf,
    entries: Vec<Entry>,
    back: Vec<PathBuf>,
    forward: Vec<PathBuf>,
    /// Show dot files.
    pub show_hidden: bool,
    sort: SortKey,
    descending: bool,
    /// Case-insensitive substring filter on names.
    pub filter: String,
    selection: BTreeSet<PathBuf>,
    clipboard: Option<(ClipboardOp, Vec<PathBuf>)>,
    trash: Option<Trash>,
}

impl Browser {
    /// Opens `dir`, using the home trash.
    ///
    /// # Errors
    /// When `dir` cannot be listed.
    pub fn new(dir: impl Into<PathBuf>) -> io::Result<Self> {
        Self::with_trash(dir, Trash::home())
    }

    /// Opens `dir` with an explicit trash (or none, which disables trashing).
    ///
    /// # Errors
    /// When `dir` cannot be listed.
    pub fn with_trash(dir: impl Into<PathBuf>, trash: Option<Trash>) -> io::Result<Self> {
        let cwd = derisk_sys::path::absolute(dir.into())?;
        let entries = fs_ops::list(&cwd)?;
        let mut browser = Self {
            cwd,
            entries,
            back: Vec::new(),
            forward: Vec::new(),
            show_hidden: false,
            sort: SortKey::Name,
            descending: false,
            filter: String::new(),
            selection: BTreeSet::new(),
            clipboard: None,
            trash,
        };
        browser.sort_entries();
        Ok(browser)
    }

    /// The current directory.
    #[must_use]
    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    /// The trash, when available.
    #[must_use]
    pub fn trash(&self) -> Option<&Trash> {
        self.trash.as_ref()
    }

    /// Entries to show: sorted, filtered, and without dot files unless
    /// [`Browser::show_hidden`] is set.
    pub fn visible(&self) -> impl Iterator<Item = &Entry> {
        let filter = self.filter.to_lowercase();
        self.entries.iter().filter(move |entry| {
            (self.show_hidden || !entry.is_hidden())
                && (filter.is_empty() || entry.name.to_lowercase().contains(&filter))
        })
    }

    /// Current sort column and direction.
    #[must_use]
    pub fn sort(&self) -> (SortKey, bool) {
        (self.sort, self.descending)
    }

    /// Sorts by `key`; choosing the current key again flips the direction.
    pub fn sort_by(&mut self, key: SortKey) {
        if self.sort == key {
            self.descending = !self.descending;
        } else {
            self.sort = key;
            self.descending = false;
        }
        self.sort_entries();
    }

    fn sort_entries(&mut self) {
        let (key, descending) = (self.sort, self.descending);
        self.entries.sort_by(|a, b| {
            let folders_first = (a.kind != Kind::Directory).cmp(&(b.kind != Kind::Directory));
            let by_name = || a.name.to_lowercase().cmp(&b.name.to_lowercase());
            let order = match key {
                SortKey::Name => by_name(),
                SortKey::Size => a.size.cmp(&b.size).then_with(by_name),
                SortKey::Modified => a.modified.cmp(&b.modified).then_with(by_name),
            };
            folders_first.then(if descending { order.reverse() } else { order })
        });
    }

    /// Re-reads the current directory, keeping the selection that still exists.
    ///
    /// # Errors
    /// When the directory cannot be listed any more.
    pub fn refresh(&mut self) -> io::Result<()> {
        self.entries = fs_ops::list(&self.cwd)?;
        self.sort_entries();
        let entries = &self.entries;
        self.selection
            .retain(|path| entries.iter().any(|entry| &entry.path == path));
        Ok(())
    }

    /// Selected paths.
    #[must_use]
    pub fn selection(&self) -> &BTreeSet<PathBuf> {
        &self.selection
    }

    /// Whether `path` is selected.
    #[must_use]
    pub fn is_selected(&self, path: &Path) -> bool {
        self.selection.contains(path)
    }

    /// Selects only `path`, or toggles it when `extend` is set.
    pub fn select(&mut self, path: &Path, extend: bool) {
        if extend {
            if !self.selection.remove(path) {
                self.selection.insert(path.to_owned());
            }
        } else {
            self.selection.clear();
            self.selection.insert(path.to_owned());
        }
    }

    /// Selects every visible entry.
    pub fn select_all(&mut self) {
        self.selection = self.visible().map(|entry| entry.path.clone()).collect();
    }

    /// Clears the selection.
    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
