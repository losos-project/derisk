//! Where the store is, and what it knows about the pages it opened.

use crate::{category::Category, reviews::Reviews};

/// Where the store is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Page {
    /// The front page.
    Explore,
    /// A category, or one of its sections.
    Category(Category, Option<String>),
    /// An app, by its ID.
    App(String),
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
