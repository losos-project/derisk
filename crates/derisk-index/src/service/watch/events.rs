//! What inotify says: which folders are watched, and which one each event
//! asks to be looked at again.

use std::{
    collections::BTreeMap,
    ffi::OsString,
    io,
    path::{Path, PathBuf},
};

use crossbeam_channel::Sender;
use inotify::{EventMask, Inotify, WatchMask};
use tracing::{debug, warn};

use super::Indexer;

/// What each folder is watched for: entries made, written, removed or
/// moved, and the folder itself going.
fn mask() -> WatchMask {
    WatchMask::CREATE
        | WatchMask::CLOSE_WRITE
        | WatchMask::DELETE
        | WatchMask::MOVED_FROM
        | WatchMask::MOVED_TO
        | WatchMask::DELETE_SELF
        | WatchMask::MOVE_SELF
        | WatchMask::ONLYDIR
        | WatchMask::DONT_FOLLOW
        | WatchMask::EXCL_UNLINK
}

/// One inotify event, as the reading thread passes it on.
#[derive(Debug)]
pub struct Change {
    pub(super) wd: i32,
    pub(super) mask: EventMask,
    pub(super) name: Option<OsString>,
}

/// Reads inotify's events and passes them on until `changes` is dropped.
/// On its own thread, since reading blocks.
pub fn read(mut inotify: Inotify, changes: &Sender<Change>) {
    let mut buffer = vec![0; 64 << 10];
    loop {
        let events = match inotify.read_events_blocking(&mut buffer) {
            Ok(events) => events,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => {
                warn!(error = %e, "cannot read what changed under home");
                return;
            }
        };
        for event in events {
            let change = Change {
                wd: event.wd.get_watch_descriptor_id(),
                mask: event.mask,
                name: event.name.map(ToOwned::to_owned),
            };
            if changes.send(change).is_err() {
                return;
            }
        }
    }
}

/// The ignore files a walk reads. When one changes, everything under its
/// folder is looked at again, not only the folder.
const IGNORE_FILES: [&str; 2] = [".gitignore", ".ignore"];

impl Indexer<'_> {
    /// Takes in one change: the folder it happened in goes into `dirty`.
    /// Returns whether changes were lost and home has to be walked again.
    pub(super) fn note(&mut self, change: &Change, dirty: &mut BTreeMap<PathBuf, bool>) -> bool {
        if change.mask.contains(EventMask::Q_OVERFLOW) {
            return true;
        }
        if change.mask.contains(EventMask::IGNORED) {
            // The watch is gone with its folder; the folder's parent says
            // so too, and is looked at for it.
            if let Some((_, dir)) = self.folders.remove(&change.wd) {
                self.watched.remove(&dir);
            }
            return false;
        }
        let Some((_, dir)) = self.folders.get(&change.wd) else {
            return false;
        };
        if change
            .mask
            .intersects(EventMask::DELETE_SELF | EventMask::MOVE_SELF)
        {
            if let Some(parent) = dir.parent().filter(|p| self.indexed(p)) {
                dirty.entry(parent.to_owned()).or_insert(false);
            }
            return false;
        }
        let tree = change
            .name
            .as_deref()
            .is_some_and(|n| IGNORE_FILES.iter().any(|i| n == *i));
        *dirty.entry(dir.clone()).or_insert(false) |= tree;
        false
    }

    /// Watches `dir`. A folder that was moved keeps its watch, which then
    /// names it at its new path.
    pub(super) fn watch(&mut self, dir: &Path) {
        match self.watches.add(dir, mask()) {
            Ok(wd) => {
                let id = wd.get_watch_descriptor_id();
                if let Some((_, old)) = self.folders.insert(id, (wd, dir.to_owned())) {
                    self.watched.remove(&old);
                }
                self.watched.insert(dir.to_owned(), id);
            }
            // fs.inotify.max_user_watches: what is past it is indexed but
            // only looked at again on the next walk.
            Err(e) if e.raw_os_error() == Some(28) => {
                if !self.full {
                    self.full = true;
                    warn!(
                        watched = self.folders.len(),
                        "out of inotify watches: changes in further folders show at the next login"
                    );
                }
            }
            Err(e) => debug!(error = %e, dir = %dir.display(), "folder not watched"),
        }
    }

    /// Stops watching `dir` and every folder under it.
    pub(super) fn unwatch(&mut self, dir: &Path) {
        let gone: Vec<PathBuf> = self
            .watched
            .keys()
            .filter(|d| d.starts_with(dir))
            .cloned()
            .collect();
        for d in gone {
            if let Some(id) = self.watched.remove(&d)
                && let Some((wd, _)) = self.folders.remove(&id)
            {
                // Fails when the folder is already gone, which removed the
                // watch with it.
                let _ = self.watches.remove(wd);
            }
        }
    }

    /// Whether `dir` is in a folder indexed.
    fn indexed(&self, dir: &Path) -> bool {
        self.store.roots().iter().any(|root| dir.starts_with(root))
    }
}
