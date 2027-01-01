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

#![deny(missing_docs)]

mod document;
mod location;
mod pending;
mod save;

use derisk_words::t;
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
    /// The box over the text: the document's path, one to open, or what
    /// is looked for.
    pub location: String,
    /// What is looked for in the text.
    pub find: String,
    /// What Replace all puts in its place.
    pub replace: String,
    /// Where Save as writes to.
    pub target: String,
    /// The dialog that is open.
    pub asking: Option<Asking>,
    /// The cursor's character index into the text.
    pub cursor: usize,
    /// The latest status message.
    pub status: Option<String>,
    /// The error being shown, which has its own dialog.
    pub error: Option<Error>,
    /// What waits on the answer to "Discard changes?".
    pub confirm_discard: Option<Pending>,
}

pub use pending::{Asking, Pending};

impl EditorApp {
    /// Opens `path`, or starts a document for it when it does not exist yet.
    pub fn open(path: impl Into<PathBuf>) -> Self {
        let mut app = Self::default();
        app.load(&path.into());
        app
    }

    fn load(&mut self, path: &Path) {
        self.status = None;
        match Document::open(path) {
            Ok(document) => self.document = document,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                self.document = Document::new_at(path);
                self.status = Some(t!("New file, made when you save").into());
            }
            Err(error) => {
                let error = Error::plain(error)
                    .context(t!("Could not open %{path}", path = path.display()))
                    .with_doc(doc());
                self.fail(error);
            }
        }
        self.stop_finding();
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

    /// Saves to the document's file, or asks where when it has none.
    pub fn save(&mut self) {
        if let Some(path) = self.document.path().map(Path::to_owned) {
            self.save_to(&path);
        } else {
            self.ask(Asking::Target);
        }
    }

    /// Saves where the dialog says, and closes it once that worked.
    pub fn save_as(&mut self) {
        let Some(path) = Self::path_of(self.target.trim()) else {
            let error = io::Error::new(io::ErrorKind::InvalidInput, t!("type the whole path"));
            self.fail(
                Error::plain(error)
                    .context(t!("Could not save"))
                    .with_doc(doc()),
            );
            return;
        };
        self.save_to(&path);
        if self.error.is_none() {
            self.asking = None;
            self.stop_finding();
        }
    }

    fn save_to(&mut self, path: &Path) {
        self.error = None;
        let saved = self.document.save_as(path);
        match saved.context(t!("Could not save")).doc(doc()) {
            Ok(()) => self.status = Some(t!("Saved %{name}", name = self.document.name())),
            Err(error) => self.fail(error),
        }
    }

    /// Opens the dialog `asking`.
    pub fn ask(&mut self, asking: Asking) {
        if asking == Asking::Target {
            self.target = self.shown_path();
        }
        self.error = None;
        self.asking = Some(asking);
    }

    /// Puts [`EditorApp::replace`] for everything that is found.
    pub fn replace_all(&mut self) {
        let replaced = self.document.replace_all(&self.find, &self.replace);
        self.status = Some(match replaced {
            1 => t!("Replaced in 1 place").to_owned(),
            count => t!("Replaced in %{count} places", count),
        });
        self.asking = None;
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
                self.status = None;
                self.stop_finding();
            }
            Pending::Open(path) => self.load(&path),
        }
    }

    /// Whether Save has something to do: changes, or a file to make.
    #[must_use]
    pub fn can_save(&self) -> bool {
        self.document.is_dirty() || self.document.is_new()
    }
}
