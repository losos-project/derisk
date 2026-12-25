//! The index on disk: one tantivy document per file or folder under home
//! and the other folders Settings names, and searching it.

mod entries;
mod schema;
mod search;
mod words;

use std::{
    fs,
    path::{Path, PathBuf},
};

use schema::{Fields, schema};
use tantivy::{Index, IndexReader, IndexWriter, ReloadPolicy};
use words::{WORDS, words};

pub use entries::Stamp;

/// Written beside the index; an index with another one, or none, is
/// deleted and built again. Raised whenever the schema or the analyzer
/// below changes, since an old index would answer differently, or when
/// [`super::text::read`] reads files it did not, which an index keeping their
/// stamps would never read again. 2: PDFs and office documents.
const VERSION: &str = "2";

/// Written beside the index after each whole walk: the folders it was
/// walked from, a line each, so the next start knows which were dropped.
const ROOTS: &str = "ROOTS";

/// Empties `dir`, leaving `dir` itself: under `CacheDirectory=` it is a
/// mount in a read-only home, which cannot be removed or made again.
pub(super) fn clear(dir: &Path) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

/// What can go wrong with the index.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// tantivy could not read or write it.
    #[error("the index: {0}")]
    Index(#[from] tantivy::TantivyError),
    /// Its directory could not be made or cleared.
    #[error("the index's directory: {0}")]
    Io(#[from] std::io::Error),
}

/// The index, opened once and shared by the thread that writes it and the
/// ones that search it.
pub struct Store {
    index: Index,
    reader: IndexReader,
    fields: Fields,
    dir: PathBuf,
    /// Home first, then the other folders indexed.
    roots: Vec<PathBuf>,
}

impl Store {
    /// Opens the index of `home`'s files in `dir`, making it, or making it
    /// again when it was made by another version.
    ///
    /// # Errors
    ///
    /// When `dir` cannot be made or written, or tantivy cannot open what is
    /// there.
    pub fn open(dir: &Path, home: &Path) -> Result<Self, Error> {
        Self::open_with(dir, home, &[])
    }

    /// [`Store::open`], indexing `folders` as well as home. A folder that
    /// is home, or named twice, is indexed once.
    ///
    /// # Errors
    ///
    /// As [`Store::open`].
    pub fn open_with(dir: &Path, home: &Path, folders: &[PathBuf]) -> Result<Self, Error> {
        let (schema, fields) = schema();
        let stamp = dir.join("VERSION");
        if fs::read_to_string(&stamp).ok().as_deref() != Some(VERSION) {
            fs::create_dir_all(dir)?;
            clear(dir)?;
            Index::create_in_dir(dir, schema)?;
            fs::write(&stamp, VERSION)?;
        }
        let index = Index::open_in_dir(dir)?;
        index.tokenizers().register(WORDS, words());
        // Reloaded by hand after each commit, so a search never waits on a
        // file watcher to see what was just written.
        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::Manual)
            .try_into()?;
        let mut roots = vec![home.to_owned()];
        for folder in folders {
            if !roots.contains(folder) {
                roots.push(folder.clone());
            }
        }
        Ok(Self {
            index,
            reader,
            fields,
            dir: dir.to_owned(),
            roots,
        })
    }

    /// The home folder indexed.
    #[must_use]
    pub fn home(&self) -> &Path {
        &self.roots[0]
    }

    /// Every folder indexed: home, then the others.
    #[must_use]
    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }

    /// The folders the last whole walk started from that are not indexed
    /// now, and not under one that is, so what is indexed under them is
    /// for nobody. None before the first walk has finished.
    pub fn dropped(&self) -> Vec<PathBuf> {
        let Ok(text) = fs::read_to_string(self.dir.join(ROOTS)) else {
            return Vec::new();
        };
        text.lines()
            .map(PathBuf::from)
            .filter(|old| !self.roots.iter().any(|root| old.starts_with(root)))
            .collect()
    }

    /// Notes the folders indexed now, for [`Store::dropped`] at the next
    /// start.
    ///
    /// # Errors
    ///
    /// When the index's directory cannot be written.
    pub fn walked(&self) -> Result<(), Error> {
        let mut text = String::new();
        for root in &self.roots {
            // A folder whose path is not UTF-8 was never indexed: `put`
            // leaves such paths out.
            if let Some(root) = root.to_str() {
                text.push_str(root);
                text.push('\n');
            }
        }
        Ok(fs::write(self.dir.join(ROOTS), text)?)
    }

    /// The writer, for the one thread that writes. Its memory is kept to
    /// the least tantivy takes for a thread, since the index grows in
    /// small batches after the first walk.
    ///
    /// # Errors
    ///
    /// When another process holds the index's lock.
    pub fn writer(&self) -> Result<IndexWriter, Error> {
        Ok(self.index.writer_with_num_threads(1, 32 << 20)?)
    }

    /// Makes what the writer committed searchable.
    ///
    /// # Errors
    ///
    /// When the new segments cannot be opened.
    pub fn reload(&self) -> Result<(), Error> {
        Ok(self.reader.reload()?)
    }
}
