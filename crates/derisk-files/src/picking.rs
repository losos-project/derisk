//! Files as the file picker of every app: it lists what the app can use, and
//! hands over what the person picks.

mod accept;
mod kinds;
mod last;

use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

use derisk_file_choice::{Choice, Filter, Request, What};
use derisk_icons::FileTypes;
use derisk_sys::env;
use derisk_words::t;

pub use kinds::Kinds;
pub use last::LastFolder;

use crate::{Browser, Entry, FilesApp, Kind, fs_ops::Percent, xdg_open};

/// What an app asked to have picked, and what the person has said so far.
#[derive(Debug)]
pub struct Picking {
    request: Request,
    types: Rc<FileTypes>,
    last: LastFolder,
    /// The name a file is saved under.
    pub name: String,
    /// Whether the app may only read what it gets.
    pub read_only: bool,
    /// The file that saving would replace, which the person is asked about.
    pub replacing: Option<PathBuf>,
}

impl Picking {
    /// What `request` asks, starting where the last pick was made, by what
    /// `types` says of files.
    #[must_use]
    pub fn new(request: Request, types: FileTypes, last: LastFolder) -> Self {
        Self {
            name: request.name.clone(),
            request,
            types: Rc::new(types),
            last,
            read_only: false,
            replacing: None,
        }
    }

    /// The window's title.
    #[must_use]
    pub fn title(&self) -> &str {
        match (self.request.title.as_str(), self.request.what) {
            ("", What::File) => t!("Open a file"),
            ("", What::Files) => t!("Open files"),
            ("", What::Folder) => t!("Choose a folder"),
            ("", What::Folders) => t!("Choose folders"),
            ("", What::Save) => t!("Save a file"),
            (title, _) => title,
        }
    }

    /// The word on the button that picks.
    #[must_use]
    pub fn verb(&self) -> &str {
        match (self.request.accept.as_str(), self.request.what) {
            ("", What::File | What::Files) => t!("Open"),
            ("", What::Folder | What::Folders) => t!("Choose"),
            ("", What::Save) => t!("Save"),
            (verb, _) => verb,
        }
    }

    /// What is to be picked.
    #[must_use]
    pub const fn what(&self) -> What {
        self.request.what
    }

    /// The kinds of files to choose between, and the place of the one that
    /// is listed.
    #[must_use]
    pub fn filters(&self) -> (&[Filter], usize) {
        (&self.request.filters, self.request.filter)
    }

    /// What else the app asks.
    #[must_use]
    pub fn choices(&self) -> &[Choice] {
        &self.request.choices
    }

    /// Chooses the option `chosen` for the choice at `index`.
    pub fn choose(&mut self, index: usize, chosen: &str) {
        if let Some(choice) = self.request.choices.get_mut(index) {
            chosen.clone_into(&mut choice.chosen);
        }
    }

    /// Whether the person can pick `entry`.
    #[must_use]
    pub fn takes(&self, entry: &Entry) -> bool {
        entry.kind == Kind::Directory || (!self.what().is_folder() && entry.kind == Kind::File)
    }

    fn kinds(&self) -> Option<Kinds> {
        let filter = self.request.filters.get(self.request.filter)?;
        Some(Kinds::of(filter, Rc::clone(&self.types)))
    }

    /// Where to start: the folder the app names, the one of the last pick,
    /// the home folder, or else the computer.
    fn start(&self) -> impl Iterator<Item = PathBuf> + use<> {
        let named = self.request.folder.as_deref();
        let named = named.and_then(|uri| Percent::decode(uri.strip_prefix("file://")?));
        let home = env::var_os("HOME").map(PathBuf::from);
        let folders = [named, self.last.read(), home, Some(PathBuf::from("/"))];
        folders.into_iter().flatten()
    }
}

impl FilesApp {
    /// Files as the picker that `picking` asks for.
    #[must_use]
    pub fn picker(picking: Picking) -> Self {
        let mut folders = picking.start();
        let browser = folders.find_map(|folder| Browser::new(folder).ok());
        let browser = browser.ok_or_else(|| std::io::ErrorKind::NotFound.into());
        let mut app = Self::new(browser, Box::new(xdg_open));
        app.picking = Some(picking);
        app.list_kinds();
        app
    }

    /// Lists the files of the kind at `index` from now on.
    pub fn choose_filter(&mut self, index: usize) {
        if let Some(picking) = &mut self.picking {
            picking.request.filter = index;
            self.list_kinds();
        }
    }

    fn list_kinds(&mut self) {
        let kinds = self.picking.as_ref().and_then(Picking::kinds);
        self.go(|browser| browser.list_only(kinds));
    }

    /// Selects the entry at `path`, beside what is selected already if
    /// `extend` is set and several can be picked. A file that is clicked to
    /// save over gives its name.
    pub fn press(&mut self, path: &Path, extend: bool) {
        let Some(browser) = &mut self.browser else {
            return;
        };
        let Some(picking) = &mut self.picking else {
            browser.select(path, extend);
            return;
        };
        let Some(entry) = browser.visible().find(|entry| entry.path == path) else {
            return;
        };
        if !picking.takes(entry) {
            return;
        }
        if picking.what() == What::Save && entry.kind == Kind::File {
            picking.name.clone_from(&entry.name);
        }
        browser.select(path, extend && picking.what().is_several());
    }
}
