//! Looking at a folder again: indexing what is new or changed in it and
//! forgetting what is gone.

use std::path::Path;

use ignore::WalkBuilder;
use tracing::debug;

use super::Indexer;
use crate::service::{
    store::{Error, Stamp},
    text,
};

impl Indexer<'_> {
    /// Brings `dir`'s entries in the index up to date: its direct entries,
    /// or with `tree` everything under it. Hidden entries, symlinks and
    /// what ignore files leave out are not indexed, and are forgotten if
    /// they were.
    pub(super) fn sync(&mut self, dir: &Path, tree: bool) -> Result<(), Error> {
        let mut indexed = self.store.indexed(dir, tree)?;
        let mut walk = WalkBuilder::new(dir);
        walk.max_depth((!tree).then_some(1))
            // Ignore files in the folders above apply, as they do on the
            // first walk, which started above this one.
            .parents(true)
            .follow_links(false);
        let mut new_folders = Vec::new();
        for entry in walk.build() {
            let entry = match entry {
                Ok(entry) => entry,
                Err(e) => {
                    debug!(error = %e, "not indexed");
                    continue;
                }
            };
            if entry.depth() == 0 {
                continue;
            }
            let path = entry.path();
            let Some(kind) = entry.file_type() else {
                continue;
            };
            if !(kind.is_dir() || kind.is_file()) {
                continue;
            }
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            let stamp = Stamp::of(&metadata);
            let was = indexed.remove(path);
            if stamp.folder {
                self.watch(path);
                // A folder new to a shallow look has never been walked.
                if was.is_none() && !tree {
                    new_folders.push(path.to_owned());
                }
            }
            if was == Some(stamp) {
                continue;
            }
            let text = if stamp.folder || stamp.size == 0 {
                None
            } else {
                text::read(path).unwrap_or_else(|e| {
                    debug!(error = %e, path = %path.display(), "text not read");
                    None
                })
            };
            self.store.put(&self.writer, path, stamp, text.as_deref())?;
            self.written()?;
        }
        // What is indexed and was not walked is gone, hidden, a symlink now
        // or ignored, unless another folder indexed holds it: a hidden one
        // in home that Settings names is walked from there.
        for (path, stamp) in indexed {
            if self.claimed(dir, &path) {
                continue;
            }
            self.store.remove(&self.writer, &path, stamp.folder);
            if stamp.folder {
                self.unwatch(&path);
            }
            self.written()?;
        }
        for folder in new_folders {
            self.sync(&folder, true)?;
        }
        Ok(())
    }

    /// Whether `path` is under a folder indexed in its own right inside
    /// `dir`, whose own walk keeps it.
    fn claimed(&self, dir: &Path, path: &Path) -> bool {
        self.store
            .roots()
            .iter()
            .any(|root| root != dir && root.starts_with(dir) && path.starts_with(root))
    }
}
