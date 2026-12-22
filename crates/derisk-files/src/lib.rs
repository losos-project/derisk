//! derisk Files: a file manager with places, history, sorting, filtering,
//! copy/cut/paste, renaming, and the freedesktop.org trash.
//!
//! [`Browser`] holds the state and does the filesystem work without any UI,
//! and [`FilesApp`] is the app's state around it, which `derisk-gpui` draws.
//!
//! ```
//! use derisk_files::{Browser, ClipboardOp, Trash};
//!
//! let root = std::env::temp_dir().join(format!("derisk-files-doc-{}", std::process::id()));
//! std::fs::create_dir_all(root.join("a"))?;
//! let mut files = Browser::with_trash(&root, Some(Trash::at(root.join(".trash"))))?;
//! let notes = files.create_file("notes.txt")?;
//! files.set_clipboard(ClipboardOp::Copy);
//! files.navigate(root.join("a"))?;
//! assert_eq!(files.paste()?, [root.join("a/notes.txt")]);
//! files.go_back()?;
//! files.select(&notes, false);
//! assert_eq!(files.trash_selection()?, 1);
//! assert!(!notes.exists());
//! std::fs::remove_dir_all(&root)?;
//! # Ok::<(), std::io::Error>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod browser;
pub mod fs_ops;
mod prompt;

use std::{
    io,
    path::{Path, PathBuf},
};

pub use browser::{Browser, ClipboardOp, SortKey};
pub use fs_ops::{Entry, Kind, Trash};
use mcsapi_ui::{Context as _, DocLink, Error};

/// The documentation section that explains why Files could not open or
/// change something.
fn doc() -> DocLink {
    DocLink::new("troubleshooting").section("files-could-not-open-or-change-something")
}

/// Opens a file with the user's default application.
pub type Opener = Box<dyn FnMut(&Path) -> io::Result<()>>;

/// Opens files with `xdg-open`, without waiting for it.
pub fn xdg_open(path: &Path) -> io::Result<()> {
    std::process::Command::new("xdg-open")
        .arg(path)
        .stdin(std::process::Stdio::null())
        .spawn()
        .map(drop)
}

pub use prompt::{Prompt, PromptKind};

/// The Files app's state.
pub struct FilesApp {
    /// The browsing state.
    pub browser: Option<Browser>,
    opener: Opener,
    /// What the location field holds.
    pub location: String,
    /// The name being asked for, if any.
    pub prompt: Option<Prompt>,
    /// The latest status or error message.
    pub status: Option<String>,
    /// The error being shown, which has its own dialog.
    pub error: Option<Error>,
}

impl std::fmt::Debug for FilesApp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FilesApp")
            .field("browser", &self.browser)
            .field("status", &self.status)
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

impl Default for FilesApp {
    /// Opens the home directory, or `/` when `HOME` is unset.
    fn default() -> Self {
        let home =
            derisk_sys::env::var_os("HOME").map_or_else(|| PathBuf::from("/"), PathBuf::from);
        Self::new(Browser::new(home), Box::new(xdg_open))
    }
}

impl FilesApp {
    /// Shows `browser`, opening files with `opener`. An `Err` browser is
    /// reported and leaves the app empty until a place is chosen.
    pub fn new(browser: io::Result<Browser>, opener: Opener) -> Self {
        let (browser, error) = match browser {
            Ok(browser) => (Some(browser), None),
            Err(error) => (
                None,
                Some(
                    Error::plain(error)
                        .context("Could not open folder")
                        .with_doc(doc()),
                ),
            ),
        };
        let location = browser
            .as_ref()
            .map(|b| b.cwd().display().to_string())
            .unwrap_or_default();
        Self {
            browser,
            opener,
            location,
            prompt: None,
            status: error.as_ref().map(ToString::to_string),
            error,
        }
    }

    /// The latest status or error message.
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// The error the app is showing, with its causes and documentation.
    pub fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    /// Shows `error` in a dialog until the next action or until "OK"; the
    /// status line carries its message too.
    fn fail(&mut self, error: Error) {
        self.status = Some(error.to_string());
        self.error = Some(error);
    }

    /// Opens a folder, or a file with the default application.
    pub fn activate(&mut self, path: &Path) {
        if derisk_sys::fs::is_dir(path) {
            self.go(|b| b.navigate(path));
        } else if let Err(error) = (self.opener)(path)
            .context(format!("Could not open {}", path.display()))
            .doc(doc())
        {
            self.fail(error);
        }
    }

    /// Opens a folder, creating the browser if it failed to start.
    pub fn go(&mut self, step: impl FnOnce(&mut Browser) -> io::Result<()>) {
        let result = match &mut self.browser {
            Some(browser) => step(browser),
            None => Err(io::Error::new(io::ErrorKind::NotFound, "no folder open")),
        };
        self.report(result.map(|()| None));
        self.sync_location();
    }

    /// Opens a place from the sidebar.
    pub fn open_place(&mut self, dir: &Path) {
        if self.browser.is_some() {
            self.go(|b| b.navigate(dir));
        } else {
            *self = Self::new(
                Browser::new(dir),
                std::mem::replace(&mut self.opener, Box::new(xdg_open)),
            );
        }
    }

    /// Puts the open folder in the location field.
    pub fn sync_location(&mut self) {
        if let Some(browser) = &self.browser {
            self.location = browser.cwd().display().to_string();
        }
    }

    fn report(&mut self, result: io::Result<Option<String>>) {
        self.error = None;
        match result.context("Could not change the files").doc(doc()) {
            Ok(Some(message)) => self.status = Some(message),
            Ok(None) => self.status = None,
            Err(error) => self.fail(error),
        }
    }

    /// The sidebar's places: symbolic icon, label and folder.
    pub fn places(&self) -> impl Iterator<Item = (&'static str, &'static str, PathBuf)> + use<> {
        let home = derisk_sys::env::var_os("HOME").map(PathBuf::from);
        let folders = home.clone().into_iter().flat_map(|home| {
            [
                ("user-desktop", "Desktop"),
                ("folder-documents", "Documents"),
                ("folder-download", "Downloads"),
                ("folder-music", "Music"),
                ("folder-pictures", "Pictures"),
                ("folder-videos", "Videos"),
            ]
            .into_iter()
            .map(move |(icon, dir)| (icon, dir, home.join(dir)))
            .filter(|(_, _, path)| derisk_sys::fs::is_dir(path))
        });
        let trash = self.browser.as_ref().and_then(Browser::trash);
        home.map(|home| ("user-home", "Home", home))
            .into_iter()
            .chain(folders)
            .chain(trash.map(|trash| ("user-trash", "Trash", trash.files_dir())))
            .chain([("computer", "Computer", PathBuf::from("/"))])
    }

    /// The open folder's name as the page's title: the place's name for a
    /// place, so home reads "Home" and `/` "Computer".
    pub fn title_of_cwd(&self) -> String {
        let Some(cwd) = self.browser.as_ref().map(Browser::cwd) else {
            return "Files".to_owned();
        };
        self.places()
            .find(|(_, _, path)| path == cwd)
            .map(|(_, label, _)| label.to_owned())
            .or_else(|| cwd.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| cwd.display().to_string())
    }

    /// Runs a named action (`folder`, `file`, `rename`, `paste`, `trash`).
    pub fn run_action(&mut self, action: Option<&str>) {
        let Some(browser) = &mut self.browser else {
            return;
        };
        match action {
            Some("folder") => {
                self.prompt = Some(Prompt {
                    kind: PromptKind::NewFolder,
                    text: "New folder".into(),
                });
            }
            Some("file") => {
                self.prompt = Some(Prompt {
                    kind: PromptKind::NewFile,
                    text: "New file.txt".into(),
                });
            }
            Some("rename") => {
                if let Some(path) = browser.selection().first().cloned() {
                    let text = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    self.prompt = Some(Prompt {
                        kind: PromptKind::Rename(path),
                        text,
                    });
                }
            }
            Some("paste") => {
                let result = browser
                    .paste()
                    .map(|p| Some(format!("Pasted {} item(s)", p.len())));
                self.report(result);
            }
            Some("trash") => {
                let result = browser
                    .trash_selection()
                    .map(|n| Some(format!("Moved {n} item(s) to the trash")));
                self.report(result);
            }
            _ => {}
        }
    }

    /// Does what the open prompt asks, keeping it open when that fails.
    pub fn submit_prompt(&mut self) {
        let (Some(prompt), Some(browser)) = (self.prompt.take(), &mut self.browser) else {
            return;
        };
        let result = match &prompt.kind {
            PromptKind::NewFolder => browser.create_folder(&prompt.text),
            PromptKind::NewFile => browser.create_file(&prompt.text),
            PromptKind::Rename(path) => browser.rename(path, &prompt.text),
        };
        if result.is_err() {
            self.prompt = Some(prompt);
        }
        self.report(result.map(|_| None));
    }
}
