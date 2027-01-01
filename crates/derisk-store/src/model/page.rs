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
    /// Opens `page`, with Back to return to the one left.
    pub fn go(&mut self, page: Page) {
        if self.page != page {
            let previous = std::mem::replace(&mut self.page, page);
            self.history.push(previous);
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

    /// Switches among a category's sections, which replace each other
    /// rather than stacking up Back.
    pub fn section(&mut self, category: Category, section: Option<String>) {
        self.page = Page::Category(category, section);
    }

    /// Whether the search field holds something, which then replaces the
    /// page.
    #[must_use]
    pub fn searching(&self) -> bool {
        !self.query.trim().is_empty()
    }
}
