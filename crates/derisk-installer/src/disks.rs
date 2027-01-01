//! The Disk page's choice.

use derisk_install::install::{Disk, human_size};
use derisk_words::t;

/// The disks offered, and the ones picked to be erased and installed onto.
#[derive(Clone, Debug, Default)]
pub struct DiskChoice {
    /// The disks, once the backend listed them.
    pub listed: Option<Vec<Disk>>,
    /// Whether the backend can put one system on several of them.
    pub several: bool,
    /// The disks picked, whole: the backend lists the disks again on every
    /// visit to the page, where a disk plugged in since may have another's
    /// device node.
    picked: Vec<Disk>,
}

impl DiskChoice {
    /// Takes in the backend's list. The only disk there is needs no picking.
    pub(crate) fn list(&mut self, disks: Vec<Disk>) {
        self.picked.retain(|disk| disks.contains(disk));
        if let [only] = disks.as_slice() {
            self.picked = vec![only.clone()];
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

    /// Whether there are several to turn on: a click on the only disk there is
    /// does not take it out.
    #[must_use]
    pub fn can_join(&self) -> bool {
        self.several && self.listed.as_ref().is_some_and(|disks| disks.len() > 1)
    }

    /// Takes a click on the disk at `index`: it is picked in place of the
    /// one before, or where several can be, added or taken out.
    pub fn click(&mut self, index: usize) {
        let Some(disk) = self.listed.as_ref().and_then(|disks| disks.get(index)) else {
            return;
        };
        let disk = disk.clone();
        if !self.can_join() {
            self.picked = vec![disk];
        } else if let Some(at) = self.picked.iter().position(|d| *d == disk) {
            self.picked.remove(at);
        } else {
            self.picked.push(disk);
        }
    }

    /// The disks picked, in the list's order.
    pub fn chosen(&self) -> impl Iterator<Item = &Disk> {
        self.listed
            .iter()
            .flatten()
            .filter(|disk| self.picked.contains(disk))
    }

    /// Where in the list the disks picked are.
    pub fn rows(&self) -> impl Iterator<Item = usize> {
        self.listed
            .iter()
            .flatten()
            .enumerate()
            .filter(|(_, disk)| self.picked.contains(disk))
            .map(|(index, _)| index)
    }

    /// The disks picked as a few words, once there are any.
    #[must_use]
    pub fn summary(&self) -> Option<String> {
        let first = self.chosen().next()?;
        Some(match self.chosen().count() {
            1 => format!("{} ({})", first.title(), first.size_text()),
            count => {
                let size = self.chosen().map(|disk| disk.size).sum();
                t!(
                    "%{count} disks (%{size} together)",
                    count,
                    size = human_size(size)
                )
            }
        })
    }
}
