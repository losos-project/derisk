//! The sidebar's places: home and its folders, the trash, the computer and
//! the drives, and opening and letting go of a drive.

use derisk_words::t;
use std::{
    io,
    path::{Path, PathBuf},
};

use mcsapi_ui::Error;

use crate::{Browser, ClosedDrive, Drive, FilesApp, SystemFiles, doc, xdg_open};

impl FilesApp {
    /// The places above the drives: symbolic icon, label and folder.
    pub fn places(&self) -> impl Iterator<Item = (&'static str, &'static str, PathBuf)> + use<> {
        let home = derisk_sys::env::var_os("HOME").map(PathBuf::from);
        let folders = home.clone().into_iter().flat_map(|home| {
            [
                ("user-desktop", t!("Desktop")),
                ("folder-documents", t!("Documents")),
                ("folder-download", t!("Downloads")),
                ("folder-music", t!("Music")),
                ("folder-pictures", t!("Pictures")),
                ("folder-videos", t!("Videos")),
            ]
            .into_iter()
            .map(move |(icon, dir)| (icon, dir, home.join(dir)))
            .filter(|(_, _, path)| derisk_sys::fs::is_dir(path))
        });
        let trash = self.browser.as_ref().and_then(Browser::trash);
        home.map(|home| ("user-home", t!("Home"), home))
            .into_iter()
            .chain(folders)
            .chain(trash.map(|trash| ("user-trash", t!("Trash"), trash.files_dir())))
            .chain([("computer", t!("Computer"), PathBuf::from("/"))])
    }

    /// The open folder's name as the page's title: the place's name for a
    /// place, so home reads "Home" and `/` "Computer".
    pub fn title_of_cwd(&self) -> String {
        let Some(cwd) = self.browser.as_ref().map(Browser::cwd) else {
            return t!("Files").to_owned();
        };
        self.places()
            .find(|(_, _, path)| path == cwd)
            .map(|(_, label, _)| label.to_owned())
            .or_else(|| cwd.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| cwd.display().to_string())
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

    /// Looks for drives again. Whether any came or went.
    pub fn look_for_drives(&mut self) -> bool {
        let now = Drive::mounted();
        let changed = now != self.drives;
        self.drives = now;
        changed
    }

    /// Goes to `drive`, which was opened at the folder in `result`, or says
    /// why it was not.
    pub fn opened(&mut self, drive: &ClosedDrive, result: Result<PathBuf, String>) {
        match result {
            Ok(folder) => {
                self.closed.retain(|other| other != drive);
                self.look_for_drives();
                self.open_place(&folder);
            }
            Err(why) => {
                self.not_opened(drive.name(), why);
                if drive.is_encrypted() {
                    self.ask_password(drive);
                }
            }
        }
    }

    /// Goes to the files of `system`, which are at the folder in `result`, or
    /// says why they did not open.
    pub fn system_opened(&mut self, system: &SystemFiles, result: Result<PathBuf, String>) {
        match result {
            Ok(folder) => {
                for one in &mut self.systems {
                    if one == system {
                        *one = system.at(&folder);
                    }
                }
                self.open_place(&folder);
            }
            Err(why) => self.not_opened(system.name(), why),
        }
    }

    /// Says that `name` did not open.
    pub fn not_opened(&mut self, name: &str, why: String) {
        let error = Error::plain(io::Error::other(why)).context(t!("Could not open %{name}", name));
        self.fail(error.with_doc(doc()));
    }

    /// Says how ejecting `drive` went, and leaves it for home if it was
    /// open.
    pub fn ejected(&mut self, drive: &Drive, result: Result<(), String>) {
        if let Err(why) = result {
            let error = Error::plain(io::Error::other(why))
                .context(t!("Could not eject %{name}", name = drive.name));
            self.fail(error.with_doc(doc()));
            return;
        }
        self.drives.retain(|other| other != drive);
        let home = derisk_sys::env::var_os("HOME").map(PathBuf::from);
        for place in home.into_iter().chain([PathBuf::from("/")]) {
            let open = self.browser.as_ref().map(Browser::cwd);
            if open.is_some_and(|cwd| cwd.starts_with(&drive.path)) {
                self.open_place(&place);
            }
        }
        self.status = Some(drive.farewell());
    }
}
