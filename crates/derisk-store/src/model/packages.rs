//! A package file that the store was opened on.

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
}

impl StoreModel {
    /// Shows the package at `path`, which goes nowhere until the person
    /// says so.
    pub fn open_package(&mut self, path: &Path) {
        let path = path.to_owned();
        let asked = self.worker.ask(Question::Package(path.clone()));
        let unasked = || Err("The store's threads are not answering".to_owned());
        self.package = Some(Opened {
            path: path.clone(),
            about: (!asked).then(unasked),
        });
        self.go(Page::Package(path));
    }

    /// What the package at `path` is, once it is known.
    #[must_use]
    pub fn file_at(&self, path: &Path) -> Option<&Result<Package, String>> {
        let opened = self.package.as_ref();
        opened.filter(|opened| opened.path == path)?.about.as_ref()
    }

    /// Hands the package at `path` to the system it is for.
    pub fn take_package(&mut self, path: &Path) {
        if let Some(Ok(package)) = self.file_at(path) {
            let package = package.clone();
            self.order(Order::Package(path.to_owned(), package));
        }
    }

    /// Takes in what the package at `path` is.
    pub(super) fn looked_into(&mut self, path: &Path, about: Result<Package, String>) {
        let opened = self.package.as_mut();
        if let Some(opened) = opened.filter(|opened| opened.path == path) {
            opened.about = Some(about);
        }
    }

    /// Whether a package is still being looked into.
    pub(super) fn looking(&self) -> bool {
        let opened = self.package.as_ref();
        opened.is_some_and(|opened| opened.about.is_none())
    }
}
