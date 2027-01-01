//! What the dialog of Files asks for: a name or a password.

use derisk_words::t;
use std::{fmt, path::PathBuf};

use crate::ClosedDrive;

/// What a prompt asks for.
#[derive(Debug)]
pub enum PromptKind {
    /// The name of a new folder.
    NewFolder,
    /// The name of a new file.
    NewFile,
    /// The new name of this entry.
    Rename(PathBuf),
    /// The password of this encrypted drive.
    Unlock(ClosedDrive),
}

impl PromptKind {
    /// What the field is called.
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::NewFolder => t!("Folder name").to_owned(),
            Self::NewFile => t!("File name").to_owned(),
            Self::Rename(_) => t!("New name").to_owned(),
            Self::Unlock(drive) => t!("Password of %{name}", name = drive.name()),
        }
    }

    /// Whether what is typed must not be seen.
    #[must_use]
    pub const fn is_secret(&self) -> bool {
        matches!(self, Self::Unlock(_))
    }
}

/// A name or a password being asked for.
pub struct Prompt {
    /// What it is for.
    pub kind: PromptKind,
    /// What the field holds.
    pub text: String,
}

/// Leaves out the text, which can be a password.
impl fmt::Debug for Prompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Prompt")
            .field("kind", &self.kind)
            .finish_non_exhaustive()
    }
}
