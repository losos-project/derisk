//! Keeping the index in step with home and the other folders indexed: one
//! walk at the start, then a shallow walk of each folder inotify says
//! something changed in.
//!
//! inotify only says which folder to look at again. Looking again compares
//! each entry's stamp with the one it was indexed with, so a missed or
//! merged event costs nothing but a later look, a move is a removal from
//! one folder and an addition to another, and when the kernel's queue
//! overflows the whole of home is walked again, which skips everything
//! unchanged.

mod events;
mod sync;
#[cfg(test)]
mod tests;

use std::{
    collections::{BTreeMap, HashMap},
    path::PathBuf,
    time::{Duration, Instant},
};

use crossbeam_channel::{Receiver, RecvTimeoutError};
use inotify::{WatchDescriptor, Watches};
use tantivy::IndexWriter;
use tracing::{debug, info};

pub use events::{Change, read};

use super::store::{Error, Store};

/// How long the folders that changed are gathered after the first change,
/// so a program writing many files is looked at once.
const SETTLE: Duration = Duration::from_millis(300);

/// The most a stream of changes is gathered before it is looked at anyway.
const GATHER: Duration = Duration::from_secs(2);

/// Entries indexed between commits on a long walk, so the first one is
/// searchable as it goes rather than at its end.
const BATCH: usize = 2000;

/// The one writer of the index.
pub struct Indexer<'a> {
    store: &'a Store,
    writer: IndexWriter,
    watches: Watches,
    /// Each watched folder by its watch, and the watch by the folder.
    folders: HashMap<i32, (WatchDescriptor, PathBuf)>,
    watched: HashMap<PathBuf, i32>,
    /// Whether the last watch could not be added, said once.
    full: bool,
    /// Entries written since the last commit.
    pending: usize,
}

impl<'a> Indexer<'a> {
    /// The indexer of `store`, adding its watches to `watches`.
    ///
    /// # Errors
    ///
    /// When the index's writer cannot be had.
    pub fn new(store: &'a Store, watches: Watches) -> Result<Self, Error> {
        Ok(Self {
            store,
            writer: store.writer()?,
            watches,
            folders: HashMap::new(),
            watched: HashMap::new(),
            full: false,
            pending: 0,
        })
    }

    /// Walks the whole of home and the other folders indexed, indexing
    /// what is new or changed since the index was last written and
    /// forgetting what is gone, and what is under a folder Settings no
    /// longer names.
    ///
    /// # Errors
    ///
    /// When the index cannot be read or written.
    pub fn walk(&mut self) -> Result<(), Error> {
        let started = Instant::now();
        for dropped in self.store.dropped() {
            info!(folder = %dropped.display(), "no longer indexed");
            for (path, stamp) in self.store.indexed(&dropped, true)? {
                self.store.remove(&self.writer, &path, stamp.folder);
                self.written()?;
            }
        }
        for root in self.store.roots().to_vec() {
            // A disk not mounted yet keeps what was indexed from it until
            // it is, rather than losing it at every login without it.
            if !root.is_dir() {
                info!(folder = %root.display(), "not there to index");
                continue;
            }
            self.watch(&root);
            self.sync(&root, true)?;
        }
        self.commit()?;
        self.store.walked()?;
        info!(
            folders = self.folders.len(),
            seconds = started.elapsed().as_secs_f32(),
            "files are indexed"
        );
        Ok(())
    }

    /// Follows `changes` until the reading thread ends.
    ///
    /// # Errors
    ///
    /// When the index cannot be read or written.
    pub fn follow(&mut self, changes: &Receiver<Change>) -> Result<(), Error> {
        while let Ok(first) = changes.recv() {
            let started = Instant::now();
            // Each folder to look at, and whether to look under it too.
            let mut dirty = BTreeMap::new();
            let mut again = self.note(&first, &mut dirty);
            while started.elapsed() < GATHER {
                match changes.recv_timeout(SETTLE) {
                    Ok(change) => again |= self.note(&change, &mut dirty),
                    Err(RecvTimeoutError::Timeout) => break,
                    Err(RecvTimeoutError::Disconnected) => return self.commit(),
                }
            }
            if again {
                info!("inotify's queue overflowed: walking home again");
                self.walk()?;
                continue;
            }
            for (dir, tree) in dirty {
                self.sync(&dir, tree)?;
            }
            self.commit()?;
        }
        self.commit()
    }

    /// Counts one entry written, committing every [`BATCH`].
    fn written(&mut self) -> Result<(), Error> {
        self.pending += 1;
        if self.pending >= BATCH {
            self.commit()?;
        }
        Ok(())
    }

    /// Commits what was written and makes it searchable.
    fn commit(&mut self) -> Result<(), Error> {
        if self.pending == 0 {
            return Ok(());
        }
        debug!(entries = self.pending, "committing");
        self.writer.commit()?;
        self.store.reload()?;
        self.pending = 0;
        Ok(())
    }
}
