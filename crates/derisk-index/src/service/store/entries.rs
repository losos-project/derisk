//! The entries of the index: what is indexed in a folder, and putting in and
//! taking out one file or folder.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use tantivy::{
    IndexWriter, TantivyDocument, Term,
    collector::DocSetCollector,
    query::TermQuery,
    schema::{IndexRecordOption, Value},
};

use super::{Error, Store};

/// What a file looked like when it was indexed. A walk that finds the same
/// leaves it alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    /// Modification time, in nanoseconds since the epoch.
    pub modified: u64,
    /// Size in bytes; 0 for a folder.
    pub size: u64,
    /// Whether it is a folder.
    pub folder: bool,
}

impl Stamp {
    /// `metadata`'s stamp.
    #[must_use]
    pub fn of(metadata: &fs::Metadata) -> Self {
        let modified = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX));
        let folder = metadata.is_dir();
        Self {
            modified,
            size: if folder { 0 } else { metadata.len() },
            folder,
        }
    }
}

impl Store {
    /// What is indexed in `dir`: its direct entries, or with `tree`
    /// everything under it, each with the stamp it was indexed with.
    ///
    /// # Errors
    ///
    /// When the index cannot be read.
    pub fn indexed(&self, dir: &Path, tree: bool) -> Result<HashMap<PathBuf, Stamp>, Error> {
        let Some(dir) = dir.to_str() else {
            return Ok(HashMap::new());
        };
        let field = if tree {
            self.fields.ancestors
        } else {
            self.fields.dir
        };
        let searcher = self.reader.searcher();
        let query = TermQuery::new(Term::from_field_text(field, dir), IndexRecordOption::Basic);
        let mut out = HashMap::new();
        for address in searcher.search(&query, &DocSetCollector)? {
            let doc: TantivyDocument = searcher.doc(address)?;
            let Some(path) = doc.get_first(self.fields.path).and_then(|v| v.as_str()) else {
                continue;
            };
            let number = |field| doc.get_first(field).and_then(|v| v.as_u64()).unwrap_or(0);
            let stamp = Stamp {
                modified: number(self.fields.modified),
                size: number(self.fields.size),
                folder: doc
                    .get_first(self.fields.folder)
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
            };
            out.insert(PathBuf::from(path), stamp);
        }
        Ok(out)
    }

    /// Indexes `path` as `stamp` says it is, with `text` for a text file,
    /// replacing what was indexed for it. A path that is not UTF-8 cannot
    /// be told to the session and is left out.
    ///
    /// # Errors
    ///
    /// When the writer has failed.
    pub fn put(
        &self,
        writer: &IndexWriter,
        path: &Path,
        stamp: Stamp,
        text: Option<&str>,
    ) -> Result<(), Error> {
        let Some(whole) = path.to_str() else {
            return Ok(());
        };
        let f = self.fields;
        writer.delete_term(Term::from_field_text(f.path, whole));
        let mut doc = TantivyDocument::default();
        doc.add_text(f.path, whole);
        let parent = path.parent().unwrap_or(Path::new("/"));
        doc.add_text(f.dir, parent.to_string_lossy());
        let (root, named_from) = self.root_of(path);
        for ancestor in parent.ancestors() {
            doc.add_text(f.ancestors, ancestor.to_string_lossy());
            if ancestor == root {
                break;
            }
        }
        if let Some(name) = path.file_name() {
            doc.add_text(f.name, name.to_string_lossy());
        }
        if let Ok(under) = parent.strip_prefix(named_from) {
            doc.add_text(f.folders, under.to_string_lossy());
        }
        if let Some(text) = text {
            doc.add_text(f.content, text);
        }
        doc.add_u64(f.modified, stamp.modified);
        doc.add_u64(f.size, stamp.size);
        doc.add_bool(f.folder, stamp.folder);
        writer.add_document(doc)?;
        Ok(())
    }

    /// The outermost folder indexed that `path` is under, and the folder
    /// its folders are named from: home itself, since every file is in
    /// it, or another folder's parent, so `/mnt/data/a.pdf` is found by
    /// `data`. A path under none is its own root.
    pub(super) fn root_of<'p>(&'p self, path: &'p Path) -> (&'p Path, &'p Path) {
        let root = self
            .roots
            .iter()
            .filter(|root| path.starts_with(root))
            .min_by_key(|root| root.components().count());
        match root {
            Some(home) if *home == self.roots[0] => (home, home),
            Some(root) => (root, root.parent().unwrap_or(root)),
            None => (path, path),
        }
    }

    /// Forgets `path`, and with `folder` everything under it.
    pub fn remove(&self, writer: &IndexWriter, path: &Path, folder: bool) {
        let whole = path.to_string_lossy();
        writer.delete_term(Term::from_field_text(self.fields.path, &whole));
        if folder {
            writer.delete_term(Term::from_field_text(self.fields.ancestors, &whole));
        }
    }
}
