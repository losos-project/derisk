//! The name prompt over the listing.

use std::path::PathBuf;

/// What a prompt asks for.
#[derive(Debug)]
pub enum PromptKind {
    /// The name of a new folder.
    NewFolder,
    /// The name of a new file.
    NewFile,
    /// The new name of this entry.
    Rename(PathBuf),
}

/// A name being asked for, over the listing.
#[derive(Debug)]
pub struct Prompt {
    /// What the name is for.
    pub kind: PromptKind,
    /// What the name field holds.
    pub text: String,
}
