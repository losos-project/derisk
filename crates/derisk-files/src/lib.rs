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

#![deny(missing_docs)]

mod actions;
mod browser;
mod closed;
mod drives;
pub mod fs_ops;
mod location;
mod openers;
pub mod picking;
mod pins;
mod places;
mod prompt;
mod report;
mod systems;
mod tool;

use derisk_words::t;
use std::{
    io,
    path::{Path, PathBuf},
};

pub use browser::{Browser, ClipboardOp, SortKey};
pub use closed::{ClosedDrive, Devices};
pub use drives::Drive;
pub use fs_ops::{Entry, Kind, Trash};
use mcsapi_ui::{Context as _, Error};
pub use openers::{OpenWith, OpeningApp};
pub use picking::Picking;
pub use pins::Pins;
use report::doc;
pub use systems::SystemFiles;

/// Opens a file with the user's default application.
pub type Opener = Box<dyn FnMut(&Path) -> io::Result<()>>;

/// Opens files with `xdg-open`, without waiting for it.
///
/// # Errors
/// When `xdg-open` cannot be run.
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
    /// The drives and network shares plugged in or connected now.
    pub drives: Vec<Drive>,
    /// The computer's own drives that can be opened.
    pub closed: Vec<ClosedDrive>,
    /// The other systems whose files can be opened.
    pub systems: Vec<SystemFiles>,
    /// The folders the person pinned.
    pub pins: Pins,
    /// The file whose app is being chosen, if any.
    pub open_with: Option<OpenWith>,
    opener: Opener,
    /// What the box over the listing holds: the open folder, a path being
    /// typed, or what names are filtered by.
    pub location: String,
    /// The name being asked for, if any.
    pub prompt: Option<Prompt>,
    /// The latest status or error message.
    pub status: Option<String>,
    /// The error being shown, which has its own dialog.
    pub error: Option<Error>,
    /// What another app asked to have picked, if that is why it is open.
    pub picking: Option<Picking>,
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
                        .context(t!("Could not open folder"))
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
            drives: Drive::mounted(),
            closed: Vec::new(),
            systems: Vec::new(),
            pins: Pins::load(),
            open_with: None,
            opener,
            location,
            prompt: None,
            status: error.as_ref().map(ToString::to_string),
            error,
            picking: None,
        }
    }

    /// Opens a folder, or a file with the default application.
    pub fn activate(&mut self, path: &Path) {
        let real = fs_ops::Root::real(path);
        if derisk_sys::fs::is_dir(&real) {
            self.go(|b| b.navigate(real));
        } else if let Err(error) = (self.opener)(&real)
            .context(t!("Could not open %{path}", path = path.display()))
            .doc(doc())
        {
            self.fail(error);
        }
    }

    /// Opens a folder, creating the browser if it failed to start.
    pub fn go(&mut self, step: impl FnOnce(&mut Browser) -> io::Result<()>) {
        let result = match &mut self.browser {
            Some(browser) => step(browser),
            None => Err(io::Error::new(
                io::ErrorKind::NotFound,
                t!("no folder open"),
            )),
        };
        self.report(result.map(|()| None));
        self.sync_location();
    }
}
