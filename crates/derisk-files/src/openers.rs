//! The apps that open a file, in whichever system they are, and opening it
//! with one of them.

use derisk_words::t;
use std::{
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
};

use crate::{
    FilesApp,
    fs_ops::{Kind, Root},
    tool::Tool,
};

/// An app that opens a file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpeningApp {
    id: String,
    name: String,
    /// The system it is in, unless it runs on this one.
    system: Option<String>,
}

impl OpeningApp {
    /// Its name, and the system it is in: two systems may have the same app.
    #[must_use]
    pub fn label(&self) -> String {
        match &self.system {
            Some(system) if *system != self.name => format!("{} ({system})", self.name),
            _ => self.name.clone(),
        }
    }
}

/// A file, and the apps that open it, best first.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpenWith {
    /// The file.
    pub file: PathBuf,
    /// The apps.
    pub apps: Vec<OpeningApp>,
    /// Whether the app that is chosen opens such files from now on.
    pub always: bool,
}

impl OpenWith {
    /// Asks which apps open `file`. It runs a program, so call it off the UI
    /// thread.
    ///
    /// # Errors
    /// When it cannot be told, with why.
    pub fn of(file: &Path) -> Result<Self, String> {
        let listing = Tool(OsStr::new("losos-router")).run(&[OsStr::new("apps"), file.as_ref()])?;
        Ok(Self::listed(file, &listing))
    }

    /// The apps in what `losos-router apps` prints: the file's type on the
    /// first line, then an app a line with its id, its name, its icon and its
    /// system, separated by tabs.
    #[must_use]
    pub fn listed(file: &Path, listing: &str) -> Self {
        let apps = listing.lines().skip(1).filter_map(|line| {
            let mut fields = line.split('\t');
            Some(OpeningApp {
                id: fields.next()?.to_owned(),
                name: fields.next().filter(|name| !name.is_empty())?.to_owned(),
                system: fields
                    .nth(1)
                    .filter(|name| !name.is_empty())
                    .map(str::to_owned),
            })
        });
        Self {
            file: file.to_owned(),
            apps: apps.collect(),
            always: false,
        }
    }

    /// What opens the file with `app`.
    #[must_use]
    pub fn argv(&self, app: &OpeningApp) -> Vec<OsString> {
        let mut words: Vec<OsString> = ["open", "--with", &app.id].map(OsString::from).into();
        if self.always {
            words.push("--always".into());
        }
        words.extend(["--".into(), self.file.clone().into()]);
        words
    }

    /// Opens the file with `app`. It waits until the app has started, so call
    /// it off the UI thread.
    ///
    /// # Errors
    /// When it was not opened, with why.
    pub fn open(&self, app: &OpeningApp) -> Result<(), String> {
        Tool(OsStr::new("losos-router"))
            .run(&self.argv(app))
            .map(drop)
    }
}

impl FilesApp {
    /// The one file that is selected, which an app can be chosen for.
    #[must_use]
    pub fn chosen_file(&self) -> Option<PathBuf> {
        let browser = self.browser.as_ref()?;
        let mut selection = browser.selection().iter();
        let (Some(path), None) = (selection.next(), selection.next()) else {
            return None;
        };
        let mut entries = browser.visible();
        let entry = entries.find(|entry| entry.path == *path)?;
        (entry.kind == Kind::File).then(|| Root::real(path))
    }

    /// Lets the person choose among the apps in `found`, or says why not.
    pub fn choose_app(&mut self, file: &Path, found: Result<OpenWith, String>) {
        match found {
            Ok(open_with) if open_with.apps.is_empty() => {
                self.status =
                    Some(t!("No app here opens this file. The Store may have one.").into());
            }
            Ok(open_with) => {
                self.status = None;
                self.open_with = Some(open_with);
            }
            Err(why) => self.not_opened(&file.display().to_string(), why),
        }
    }
}
