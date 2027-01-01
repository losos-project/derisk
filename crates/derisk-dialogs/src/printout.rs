//! How the person wants a document printed.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::Pages;

/// Where a document goes, and how.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Printout {
    queue: Option<String>,
    copies: u32,
    pages: Pages,
    sideways: bool,
    options: Vec<(String, String)>,
}

impl Printout {
    /// All of it, once, to the printer with this `queue`; to a PDF file when
    /// there is none.
    #[must_use]
    pub const fn to(queue: Option<String>) -> Self {
        Self {
            queue,
            copies: 1,
            pages: Pages::All,
            sideways: false,
            options: Vec::new(),
        }
    }

    /// So many copies of these pages.
    #[must_use]
    pub fn of(mut self, copies: u32, pages: Pages) -> Self {
        self.copies = copies;
        self.pages = pages;
        self
    }

    /// Whether the pages are wider than they are high, and the printer's own
    /// settings as CUPS names them, each with its value.
    #[must_use]
    pub fn with(mut self, sideways: bool, options: Vec<(String, String)>) -> Self {
        self.sideways = sideways;
        self.options = options;
        self
    }

    /// The printer's queue, or nothing for a PDF file.
    #[must_use]
    pub fn queue(&self) -> Option<&str> {
        self.queue.as_deref()
    }

    /// How many copies.
    #[must_use]
    pub const fn copies(&self) -> u32 {
        self.copies
    }

    /// Which pages.
    #[must_use]
    pub const fn pages(&self) -> &Pages {
        &self.pages
    }

    /// Whether the pages are wider than they are high.
    #[must_use]
    pub const fn is_sideways(&self) -> bool {
        self.sideways
    }

    /// The printer's settings as CUPS names them, each with its value.
    #[must_use]
    pub fn options(&self) -> &[(String, String)] {
        &self.options
    }

    /// The value of the printer's setting `name`.
    #[must_use]
    pub fn option(&self, name: &str) -> Option<&str> {
        let mut options = self.options.iter();
        let (_, value) = options.find(|(option, _)| option == name)?;
        Some(value)
    }
}
