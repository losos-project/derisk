//! What the editor asks, and what waits on the answer.

use std::path::PathBuf;

/// What the editor does once unsaved changes are given up.
#[derive(Clone, Debug)]
pub enum Pending {
    /// Start an untitled document.
    New,
    /// Open this file.
    Open(PathBuf),
}

/// What an open dialog asks for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Asking {
    /// Where to save the document.
    Target,
    /// What to put in place of what.
    Replacement,
}
