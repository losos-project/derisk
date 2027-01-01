//! The file model: a text file's contents, and what was last saved of them.

use derisk_words::t;
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
};

use derisk_sys::{fs, unix::PermissionsExt};

use crate::save::{create_beside, umask};

/// Files larger than this are refused rather than loaded into the editor.
pub const MAX_FILE_SIZE: u64 = 8 * 1024 * 1024;

/// A text file being edited.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Document {
    path: Option<PathBuf>,
    /// Whether the file is only made by the next save.
    is_new: bool,
    saved: String,
    /// The current contents.
    pub text: String,
}

impl Document {
    /// Reads a UTF-8 file of at most [`MAX_FILE_SIZE`] bytes.
    ///
    /// # Errors
    /// When the file cannot be read, is too large, or is not UTF-8.
    pub fn open(path: &Path) -> io::Result<Self> {
        let size = fs::metadata(path)?.len();
        if size > MAX_FILE_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::FileTooLarge,
                t!(
                    "file is larger than %{size} MiB",
                    size = MAX_FILE_SIZE / 1024 / 1024
                ),
            ));
        }
        let text = String::from_utf8(fs::read(path)?)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, t!("not a UTF-8 text file")))?;
        Ok(Self {
            path: Some(path.to_owned()),
            is_new: false,
            saved: text.clone(),
            text,
        })
    }

    /// An empty document for a file at `path`, which the first save makes.
    #[must_use]
    pub fn new_at(path: &Path) -> Self {
        Self {
            path: Some(path.to_owned()),
            is_new: true,
            ..Self::default()
        }
    }

    /// Whether the file is not there yet, and a save makes it.
    #[must_use]
    pub const fn is_new(&self) -> bool {
        self.is_new
    }

    /// The file this document is saved to, if any.
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// The file name, or "Untitled".
    pub fn name(&self) -> String {
        self.path.as_deref().and_then(Path::file_name).map_or_else(
            || t!("Untitled").into(),
            |n| n.to_string_lossy().into_owned(),
        )
    }

    /// Whether the text differs from what was last opened or saved.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.text != self.saved
    }

    /// Saves to the document's file.
    ///
    /// # Errors
    /// When the document has no file yet, or it cannot be written.
    pub fn save(&mut self) -> io::Result<()> {
        let path = self
            .path
            .clone()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "choose where to save"))?;
        self.save_as(&path)
    }

    /// Saves to `path` atomically and makes it the document's file.
    ///
    /// # Errors
    /// When the file cannot be written or put in its place.
    pub fn save_as(&mut self, path: &Path) -> io::Result<()> {
        // Keep the original file's permissions, such as an executable bit,
        // and give a new file what a plain create would under the umask.
        let mode = fs::metadata(path).map_or(0o666 & !umask(), |m| m.permissions().mode() & 0o7777);
        let (temporary, mut file) = create_beside(path)?;
        let written = file
            .set_permissions(fs::Permissions::from_mode(mode))
            .and_then(|()| file.write_all(self.text.as_bytes()))
            .and_then(|()| file.sync_all());
        drop(file);
        written
            .and_then(|()| fs::rename(&temporary, path))
            .inspect_err(|_| {
                let _ = fs::remove_file(&temporary);
            })?;
        self.path = Some(path.to_owned());
        self.is_new = false;
        self.saved.clone_from(&self.text);
        Ok(())
    }

    /// Byte offsets of every case-insensitive match of `needle` (exact-case
    /// when the text has characters whose lowercase form changes length).
    #[must_use]
    pub fn find(&self, needle: &str) -> Vec<usize> {
        if needle.is_empty() {
            return Vec::new();
        }
        let haystack = self.text.to_lowercase();
        // Lowercasing can change byte lengths, which would make the offsets
        // wrong; fall back to an exact-case search then.
        if haystack.len() != self.text.len() {
            return self.text.match_indices(needle).map(|(i, _)| i).collect();
        }
        haystack
            .match_indices(&needle.to_lowercase())
            .map(|(i, _)| i)
            .collect()
    }

    /// Replaces every case-sensitive occurrence of `from`. Returns the count.
    pub fn replace_all(&mut self, from: &str, to: &str) -> usize {
        if from.is_empty() {
            return 0;
        }
        let count = self.text.matches(from).count();
        if count > 0 {
            self.text = self.text.replace(from, to);
        }
        count
    }

    /// Puts back the text as it was last opened or saved.
    pub fn revert(&mut self) {
        self.text.clone_from(&self.saved);
    }

    /// 1-based line and column of a character index into the text.
    #[must_use]
    pub fn line_column(&self, char_index: usize) -> (usize, usize) {
        let before: String = self.text.chars().take(char_index).collect();
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
        (line, column)
    }
}
