//! Where the store is, and what it knows about the pages it opened.

use std::path::PathBuf;

use super::StoreModel;
use crate::{Platform, category::Category, reviews::Reviews};

/// Where the store is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Page {
    /// The front page.
    Explore,
    /// A category, or one of its sections.
    Category(Category, Option<String>),
    /// An app, by its ID.
    App(String),
    /// Who makes an app, by the app's ID.
    Developer(String),
    /// A package file, by its path.
    Package(PathBuf),
    /// Another system's apps, or those of one category.
    Platform(Platform, Option<Category>),
    /// The installed apps and their updates.
    Installed,
}

impl Page {
    /// Whether it and `other` are parts of one category or of one system, or
    /// the whole of it.
    #[must_use]
    pub fn is_beside(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Category(one, _), Self::Category(other, _)) => one == other,
            (Self::Platform(one, _), Self::Platform(other, _)) => one == other,
            _ => false,
        }
    }
}

/// An app's ratings and reviews, once asked for.
#[derive(Debug)]
pub enum Said {
    /// Asked for, not here yet.
    Asked,
    /// Here.
    Ready(Reviews),
    /// Could not be had, and why.
    Failed(String),
}

impl StoreModel {
    /// Opens `page`, with Back to return to the one left, unless they are
    /// parts of the same category.
    pub fn go(&mut self, page: Page) {
        if self.page != page {
            let previous = std::mem::replace(&mut self.page, page);
            // The sections of a category replace each other.
            if !previous.is_beside(&self.page) {
                self.history.push(previous);
            }
        }
        self.left();
    }

    /// Goes back to the page before, if there is one.
    pub fn back(&mut self) {
        if let Some(page) = self.history.pop() {
            self.page = page;
            self.left();
        }
    }

    /// What goes with the page that was left.
    fn left(&mut self) {
        self.forget_failed();
        self.query.clear();
        self.results = None;
        self.confirm = None;
    }

    /// Whether the search field holds something, which then replaces the
    /// page.
    #[must_use]
    pub fn searching(&self) -> bool {
        !self.query.trim().is_empty()
    }
}
