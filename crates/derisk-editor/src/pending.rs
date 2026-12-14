//! What waits on the answer to "Discard changes?".

use std::path::PathBuf;

/// What the editor does once unsaved changes are given up.
#[derive(Clone, Debug)]
pub enum Pending {
    /// Start an untitled document.
    New,
    /// Open this file.
    Open(PathBuf),
}
