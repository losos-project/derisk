//! Handing over what was picked.

use std::{
    io,
    path::{Path, PathBuf},
};

use derisk_file_choice::{Answer, What};
use derisk_sys::fs;
use derisk_words::t;
use mcsapi_ui::Error;

use super::Picking;
use crate::{
    Browser, FilesApp, Kind, doc,
    fs_ops::{Percent, validate_name},
};

impl FilesApp {
    /// Whether there is anything that [`FilesApp::accept`] would do.
    #[must_use]
    pub fn can_accept(&self) -> bool {
        let (Some(picking), Some(browser)) = (&self.picking, &self.browser) else {
            return false;
        };
        match picking.what() {
            What::File | What::Files => !browser.selection().is_empty(),
            What::Folder | What::Folders => true,
            What::Save => !picking.name.is_empty(),
        }
    }

    /// Picks what is selected or named. Without an answer the person has
    /// more to do: a folder was opened, the name is none, or a file that is
    /// there already is [to be replaced](Picking::replacing).
    pub fn accept(&mut self) -> Option<Answer> {
        if !self.can_accept() {
            return None;
        }
        self.error = None;
        let what = self.picking.as_ref()?.what();
        match what {
            What::File | What::Files => self.accept_files(),
            What::Folder | What::Folders => {
                let browser = self.browser.as_ref()?;
                let chosen = browser.selection().iter().cloned();
                let chosen: Vec<_> = chosen.collect();
                if chosen.is_empty() {
                    let open = browser.cwd().to_owned();
                    return self.answer(&[open]);
                }
                self.answer(&chosen)
            }
            What::Save => self.accept_name(),
        }
    }

    /// Picks the file that is there already, to be replaced.
    pub fn replace(&mut self) -> Option<Answer> {
        let file = self.picking.as_mut()?.replacing.take()?;
        self.answer(&[file])
    }

    fn accept_files(&mut self) -> Option<Answer> {
        let browser = self.browser.as_ref()?;
        let chosen = browser
            .visible()
            .filter(|entry| browser.is_selected(&entry.path));
        let (folders, files): (Vec<_>, Vec<_>) = chosen.partition(|e| e.kind == Kind::Directory);
        if files.is_empty() {
            let folder = folders.first()?.path.clone();
            self.go(|browser| browser.navigate(folder));
            return None;
        }
        let files: Vec<_> = files.into_iter().map(|file| file.path.clone()).collect();
        self.answer(&files)
    }

    fn accept_name(&mut self) -> Option<Answer> {
        let name = self.picking.as_ref()?.name.clone();
        let file = match Self::path_of(&name) {
            Some(path) => path,
            None => match validate_name(&name) {
                Ok(name) => self.browser.as_ref()?.cwd().join(name),
                Err(why) => {
                    self.refuse(&name, why);
                    return None;
                }
            },
        };
        if fs::is_dir(&file) {
            self.go(|browser| browser.navigate(file));
            return None;
        }
        if !file.parent().is_some_and(fs::is_dir) {
            self.refuse(&name, t!("There is no such folder"));
            return None;
        }
        if fs::symlink_metadata(&file).is_ok() {
            self.picking.as_mut()?.replacing = Some(file);
            return None;
        }
        self.answer(&[file])
    }

    fn refuse(&mut self, name: &str, why: &'static str) {
        let error = Error::plain(io::Error::new(io::ErrorKind::InvalidInput, why));
        let error = error.context(t!("Could not save as “%{name}”", name));
        self.fail(error.with_doc(doc()));
    }

    /// Hands over `paths`, and remembers the folder for the next pick.
    fn answer(&mut self, paths: &[PathBuf]) -> Option<Answer> {
        let picking = self.picking.as_ref()?;
        if let Some(folder) = self.browser.as_ref().map(Browser::cwd) {
            // Only where the next pick starts depends on it.
            let _ = picking.last.write(folder);
        }
        Some(picking.answer(paths))
    }
}

impl Picking {
    fn answer(&self, paths: &[PathBuf]) -> Answer {
        let uri = |path: &PathBuf| format!("file://{}", Percent::encode(Path::new(path)));
        let choices = self.request.choices.iter();
        Answer {
            uris: paths.iter().map(uri).collect(),
            choices: choices
                .map(|choice| (choice.id.clone(), choice.chosen.clone()))
                .collect(),
            filter: self.request.filter,
            writable: !self.read_only,
        }
    }
}
