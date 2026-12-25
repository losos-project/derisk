//! derisk Text Editor: open, edit, find, and save UTF-8 text files.
//!
//! [`Document`] is the file model; [`EditorApp`] is the app's state, which
//! `derisk-gpui` draws.
//!
//! ```
//! use derisk_editor::Document;
//!
//! let path = std::env::temp_dir().join(format!("derisk-editor-doc-{}.txt", std::process::id()));
//! let mut doc = Document::default();
//! doc.text.push_str("hello");
//! assert!(doc.is_dirty());
//! doc.save_as(&path)?;
//! assert!(!doc.is_dirty());
//! assert_eq!(Document::open(&path)?.text, "hello");
//! # std::fs::remove_file(&path)?;
//! # Ok::<(), std::io::Error>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod document;
mod pending;
mod save;

use std::{
    io,
    path::{Path, PathBuf},
};

pub use document::{Document, MAX_FILE_SIZE};
use mcsapi_ui::{Context as _, DocLink, Error};

/// The documentation section on files the editor could not open or save.
fn doc() -> DocLink {
    DocLink::new("troubleshooting").section("the-editor-could-not-open-or-save-a-file")
}

/// The Text Editor's state.
#[derive(Debug, Default)]
pub struct EditorApp {
    /// The open document.
    pub document: Document,
    /// The location field: where Save writes and Open reads.
    pub location: String,
    /// The text Find looks for.
    pub find: String,
    /// What Replace all puts in its place.
    pub replace: String,
    /// Whether the find bar is open.
    pub show_find: bool,
    /// The cursor's character index into the text.
    pub cursor: usize,
    /// The latest status message.
    pub status: Option<String>,
    /// The error being shown, which has its own dialog.
    pub error: Option<Error>,
    /// What waits on the answer to "Discard changes?".
    pub confirm_discard: Option<Pending>,
}

pub use pending::Pending;

impl EditorApp {
    /// Opens `path`, or starts an untitled document when it does not exist yet.
    pub fn open(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let mut app = Self {
            location: path.display().to_string(),
            ..Self::default()
        };
        match Document::open(&path) {
            Ok(document) => app.document = document,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                app.status = Some("New file; it is created when you save".into());
            }
            Err(error) => app.fail_open(error, &path),
        }
        app
    }

    /// An untitled document.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The latest status or error message.
    #[must_use]
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// The error the app is showing, with its causes and documentation.
    #[must_use]
    pub fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    /// Shows `error` in a dialog until the next action or until "OK"; the
    /// status line carries its message too.
    fn fail(&mut self, error: Error) {
        self.status = Some(error.to_string());
        self.error = Some(error);
    }

    fn fail_open(&mut self, error: io::Error, path: &std::path::Path) {
        self.fail(
            Error::plain(error)
                .context(format!("Could not open {}", path.display()))
                .with_doc(doc()),
        );
    }

    /// Saves to the location field, which may differ from the open file.
    pub fn save(&mut self) {
        let target = PathBuf::from(self.location.trim());
        let result = if self.location.trim().is_empty() {
            Err(io::Error::new(
                io::ErrorKind::NotFound,
                "type a file path to save to",
            ))
        } else if self.document.path() == Some(target.as_path()) {
            self.document.save()
        } else {
            self.document.save_as(&target)
        };
        self.error = None;
        match result.context("Could not save").doc(doc()) {
            Ok(()) => self.status = Some(format!("Saved {}", self.document.name())),
            Err(error) => self.fail(error),
        }
    }

    /// Does `pending`, or asks first when the document has unsaved changes.
    pub fn request(&mut self, pending: Pending) {
        if self.document.is_dirty() && self.confirm_discard.is_none() {
            self.confirm_discard = Some(pending);
            return;
        }
        self.confirm_discard = None;
        self.error = None;
        match pending {
            Pending::New => {
                self.document = Document::default();
                self.location.clear();
                self.status = None;
            }
            Pending::Open(path) => match Document::open(&path) {
                Ok(document) => {
                    self.document = document;
                    self.status = None;
                }
                Err(error) => self.fail_open(error, &path),
            },
        }
    }

    /// Whether Save has something to do: changes, or a location other
    /// than the open file's.
    #[must_use]
    pub fn can_save(&self) -> bool {
        let location = self.location.trim();
        self.document.is_dirty()
            || (!location.is_empty() && self.document.path() != Some(Path::new(location)))
    }
}
