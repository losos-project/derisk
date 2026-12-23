//! The Disk page's choice.

use std::collections::BTreeSet;

use derisk_install::install::{Disk, human_size};

/// The disks offered, and the ones picked to be erased and installed onto.
#[derive(Clone, Debug, Default)]
pub struct DiskChoice {
    /// The disks, once the backend listed them.
    pub listed: Option<Vec<Disk>>,
    /// Whether the backend can put one system on several of them.
    pub several: bool,
    /// The device nodes picked. The backend lists the disks again on every
    /// visit to the page, where a disk plugged in since may move the others.
    picked: BTreeSet<String>,
}

impl DiskChoice {
    /// Takes in the backend's list. The only disk there is needs no picking.
    pub(crate) fn list(&mut self, disks: Vec<Disk>) {
        self.picked
            .retain(|path| disks.iter().any(|d| d.path == *path));
        if let [only] = disks.as_slice() {
            self.picked.insert(only.path.clone());
        }
        self.listed = Some(disks);
    }

    /// Sets whether several can be picked. Where they cannot, more than one
    /// picked before is none picked: which one was meant is a guess.
    pub(crate) fn allow_several(&mut self, several: bool) {
        self.several = several;
        if !several && self.picked.len() > 1 {
            self.picked.clear();
        }
    }

    /// Takes a click on the disk at `index`: it is picked in place of the
    /// one before, or where several can be, added or taken out.
    pub fn click(&mut self, index: usize) {
        let Some(disk) = self.listed.as_ref().and_then(|disks| disks.get(index)) else {
            return;
        };
        let path = disk.path.clone();
        if !self.several {
            self.picked.clear();
        } else if self.picked.remove(&path) {
            return;
        }
        self.picked.insert(path);
    }

    /// The disks picked, in the list's order.
    pub fn chosen(&self) -> impl Iterator<Item = &Disk> {
        self.listed
            .iter()
            .flatten()
            .filter(|disk| self.picked.contains(&disk.path))
    }

    /// Where in the list the disks picked are.
    pub fn rows(&self) -> impl Iterator<Item = usize> {
        self.listed
            .iter()
            .flatten()
            .enumerate()
            .filter(|(_, disk)| self.picked.contains(&disk.path))
            .map(|(index, _)| index)
    }

    /// The size of the disks picked, together.
    #[must_use]
    pub fn total_text(&self) -> String {
        human_size(self.chosen().map(|disk| disk.size).sum())
    }

    /// The disks picked as a few words, once there are any.
    #[must_use]
    pub fn summary(&self) -> Option<String> {
        let first = self.chosen().next()?;
        Some(match self.chosen().count() {
            1 => format!("{} ({})", first.title(), first.size_text()),
            count => format!("{count} disks ({} together)", self.total_text()),
        })
    }
}
