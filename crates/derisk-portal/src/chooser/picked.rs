//! What was picked, as the app is told.

use std::{
    collections::HashSet,
    io,
    path::{Path, PathBuf},
};

use ashpd::{Uri, desktop::file_chooser::SelectedFiles};
use derisk_file_choice::Answer;

use super::Chooser;
use crate::files::{path_from_uri, uri_from_path};

impl Chooser {
    /// What the app is told when the picker says `answer`.
    ///
    /// # Errors
    /// When the picker names something that is no file.
    pub fn picked(&self, answer: &Answer) -> io::Result<SelectedFiles> {
        let paths = answer.uris.iter().map(|uri| path_from_uri(uri));
        let mut paths: Option<Vec<_>> = paths.collect();
        if !self.names.is_empty() {
            let folder = paths.and_then(|paths| paths.into_iter().next());
            paths = folder.map(|folder| self.files_in(&folder));
        }
        let paths = paths.ok_or(io::ErrorKind::InvalidData)?;
        let mut picked = SelectedFiles::default()
            .current_filter(self.filters.get(answer.filter).cloned())
            .writable(answer.writable);
        for path in paths {
            let uri = Uri::parse(&uri_from_path(&path)).map_err(io::Error::other)?;
            picked = picked.uri(uri);
        }
        for (id, chosen) in &answer.choices {
            picked = picked.choice(id, chosen);
        }
        Ok(picked)
    }

    /// Where the files to save go in `folder`, in the app's order: nothing
    /// that is there already is written over.
    fn files_in(&self, folder: &Path) -> Vec<PathBuf> {
        let mut taken = HashSet::new();
        let files = self.names.iter().map(|name| {
            let whole = Path::new(name);
            let stem = whole.file_stem().unwrap_or(name);
            let mut file = folder.join(name);
            let mut copy = 1;
            while file.symlink_metadata().is_ok() || !taken.insert(file.clone()) {
                let mut other = stem.to_owned();
                other.push(format!(" ({copy})"));
                if let Some(ending) = whole.extension() {
                    other.push(".");
                    other.push(ending);
                }
                file = folder.join(other);
                copy += 1;
            }
            file
        });
        files.collect()
    }
}
