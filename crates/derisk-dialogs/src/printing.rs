//! What is asked before something is printed.

use alloc::string::String;

use serde::{Deserialize, Serialize};

/// A document, and what its app can do about how it is printed.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Printing {
    title: String,
    window: String,
    queue: String,
    copies: u32,
    parts: Parts,
    sideways: Option<bool>,
}

/// The parts of a document that its app knows, beside the pages' numbers.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
struct Parts {
    current: bool,
    selected: bool,
}

impl Printing {
    /// The document `title` of the window that portals name `window`.
    pub fn new(title: impl Into<String>, window: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            window: window.into(),
            copies: 1,
            ..Self::default()
        }
    }

    /// What it was printed with the last time: the printer's queue and how
    /// many copies.
    #[must_use]
    pub fn as_before(mut self, queue: impl Into<String>, copies: u32) -> Self {
        self.queue = queue.into();
        self.copies = copies.max(1);
        self
    }

    /// Whether the app can print the page that is shown, and what is selected.
    #[must_use]
    pub const fn parts(mut self, current: bool, selected: bool) -> Self {
        self.parts = Parts { current, selected };
        self
    }

    /// The pages are not laid out yet, and would be `sideways` by themselves.
    #[must_use]
    pub const fn turned(mut self, sideways: bool) -> Self {
        self.sideways = Some(sideways);
        self
    }

    /// What it is called, or nothing when the app did not say.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The window of the app that prints, as portals name one.
    #[must_use]
    pub fn window(&self) -> &str {
        &self.window
    }

    /// The queue it was printed to the last time, or nothing.
    #[must_use]
    pub fn queue(&self) -> &str {
        &self.queue
    }

    /// How many copies were made the last time.
    #[must_use]
    pub const fn copies(&self) -> u32 {
        self.copies
    }

    /// Whether the app can print the page that is shown.
    #[must_use]
    pub const fn has_current(&self) -> bool {
        self.parts.current
    }

    /// Whether the app can print what is selected.
    #[must_use]
    pub const fn has_selected(&self) -> bool {
        self.parts.selected
    }

    /// Whether the pages are wider than they are high, if that can still be
    /// chosen.
    #[must_use]
    pub const fn sideways(&self) -> Option<bool> {
        self.sideways
    }
}
