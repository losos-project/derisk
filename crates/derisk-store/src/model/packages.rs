//! A package file that the store was opened on.

use derisk_words::t;
use std::path::{Path, PathBuf};

use super::{Page, StoreModel};
use crate::{
    Package,
    worker::{Order, Question},
};

/// The file, and what is known of it.
#[derive(Debug)]
pub struct Opened {
    pub(super) path: PathBuf,
    /// `None` until it is looked into; else what it is, or why nothing
    /// here opens it.
    pub(super) about: Option<Result<Package, String>>,
    /// How it is getting to its system.
    pub(super) handing: Handing,
}

/// How a package is getting to the system it is for.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Handing {
    /// The person has not said so.
    #[default]
    Not,
    /// It is on its way.
    Now,
    /// It is there, or will be once the system is set up; or why it is not.
    Done(Result<String, String>),
}

impl StoreModel {
    /// Shows the package at `path`, which goes nowhere until the person
    /// says so.
    pub fn open_package(&mut self, path: &Path) {
        let path = path.to_owned();
        let asked = self.worker.ask(Question::Package(path.clone()));
        let unasked = || Err(t!("The store's threads are not answering").to_owned());
        self.package = Some(Opened {
            path: path.clone(),
            about: (!asked).then(unasked),
            handing: Handing::Not,
        });
        self.go(Page::Package(path));
    }

    /// What the package at `path` is, once it is known.
    #[must_use]
    pub fn file_at(&self, path: &Path) -> Option<&Result<Package, String>> {
        let opened = self.package.as_ref();
        opened.filter(|opened| opened.path == path)?.about.as_ref()
    }

    /// How the package at `path` is getting to its system.
    #[must_use]
    pub fn handing(&self, path: &Path) -> Handing {
        let opened = self.package.as_ref();
        let opened = opened.filter(|opened| opened.path == path);
        opened.map_or(Handing::Not, |opened| opened.handing.clone())
    }

    /// Whether the package at `path` can be handed over now. Only a Flatpak
    /// waits for the thread that runs flatpak.
    #[must_use]
    pub fn takes_package(&self, path: &Path) -> bool {
        let Some(Ok(package)) = self.file_at(path) else {
            return false;
        };
        match self.handing(path) {
            _ if package.is_flatpak() => self.idle(),
            Handing::Now => false,
            Handing::Done(Ok(_)) => package.setup.is_none(),
            Handing::Not | Handing::Done(Err(_)) => true,
        }
    }

    /// Hands the package at `path` to the system it is for.
    pub fn take_package(&mut self, path: &Path) {
        if !self.takes_package(path) {
            return;
        }
        let Some(Ok(package)) = self.file_at(path).cloned() else {
            return;
        };
        let path = path.to_owned();
        if package.is_flatpak() {
            return self.order(Order::Package(path, package));
        }
        let asked = self.worker.ask(Question::HandOver(path.clone(), package));
        if asked {
            self.hand(&path, Handing::Now);
        } else {
            self.handed_over(
                &path,
                Err(t!("The store's threads are not answering").into()),
            );
        }
    }

    /// Takes in what came of handing the package at `path` over.
    pub(super) fn handed_over(&mut self, path: &Path, done: Result<String, String>) {
        self.hand(path, Handing::Done(done));
    }

    fn hand(&mut self, path: &Path, handing: Handing) {
        let opened = self.package.as_mut();
        if let Some(opened) = opened.filter(|opened| opened.path == path) {
            opened.handing = handing;
        }
    }

    /// Takes in what the package at `path` is.
    pub(super) fn looked_into(&mut self, path: &Path, about: Result<Package, String>) {
        let opened = self.package.as_mut();
        if let Some(opened) = opened.filter(|opened| opened.path == path) {
            opened.about = Some(about);
        }
    }

    /// Whether a package is still being looked into or handed over.
    pub(super) fn looking(&self) -> bool {
        let opened = self.package.as_ref();
        opened.is_some_and(|opened| opened.about.is_none() || opened.handing == Handing::Now)
    }
}
