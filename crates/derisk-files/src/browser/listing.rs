//! Reading the open folder, which files of it are listed, and their order.

use std::{io, path::Path};

use super::{Browser, SortKey};
use crate::{
    fs_ops::{self, Entry, Kind},
    picking::Kinds,
};

impl Browser {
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

    pub(super) fn sort_entries(&mut self) {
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
        self.entries = self.list(&self.cwd)?;
        self.sort_entries();
        let entries = &self.entries;
        self.selection
            .retain(|path| entries.iter().any(|entry| &entry.path == path));
        Ok(())
    }

    /// What is in `dir`: every folder, and the files that are listed.
    pub(super) fn list(&self, dir: &Path) -> io::Result<Vec<Entry>> {
        let mut entries = fs_ops::list(dir)?;
        if let Some(kinds) = &self.kinds {
            entries.retain(|entry| kinds.admit(entry));
        }
        Ok(entries)
    }

    /// Lists only files of `kinds` from now on, or all without any.
    ///
    /// # Errors
    /// When the open folder cannot be listed any more.
    pub fn list_only(&mut self, kinds: Option<Kinds>) -> io::Result<()> {
        self.kinds = kinds;
        self.refresh()
    }
}
