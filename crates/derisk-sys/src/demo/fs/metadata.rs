//! What a path is: its type, size, mode and when it changed.

use std::{io, path::Path, time::SystemTime};

use crate::demo::{Body, Node, normalize, with};

use super::not_found;

/// What a path is. There are no links, so `is_symlink` is always false.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FileType {
    dir: bool,
}

impl FileType {
    /// A folder.
    #[must_use]
    pub fn is_dir(&self) -> bool {
        self.dir
    }

    /// A regular file.
    #[must_use]
    pub fn is_file(&self) -> bool {
        !self.dir
    }

    /// Never: the demo system has no links.
    #[must_use]
    pub fn is_symlink(&self) -> bool {
        false
    }
}

/// A file's mode bits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Permissions {
    pub(super) mode: u32,
}

impl Permissions {
    /// Whether nobody may write it.
    #[must_use]
    pub fn readonly(&self) -> bool {
        self.mode & 0o222 == 0
    }

    /// Takes write permission away from everyone, or gives the owner it.
    pub fn set_readonly(&mut self, readonly: bool) {
        if readonly {
            self.mode &= !0o222;
        } else {
            self.mode |= 0o200;
        }
    }
}

/// `std::os::unix::fs::PermissionsExt` for the demo system.
pub trait PermissionsExt {
    /// The mode bits.
    fn mode(&self) -> u32;
    /// Replaces the mode bits.
    fn set_mode(&mut self, mode: u32);
    /// Permissions with `mode`.
    fn from_mode(mode: u32) -> Self;
}

impl PermissionsExt for Permissions {
    fn mode(&self) -> u32 {
        self.mode
    }

    fn set_mode(&mut self, mode: u32) {
        self.mode = mode;
    }

    fn from_mode(mode: u32) -> Self {
        Self { mode }
    }
}

/// What [`metadata`] reports.
#[derive(Clone, Debug)]
pub struct Metadata {
    file_type: FileType,
    len: u64,
    mode: u32,
    modified: SystemTime,
}

impl Metadata {
    fn of(node: &Node) -> Self {
        let len = match &node.body {
            Body::File(data) => data.len() as u64,
            // As on Linux, where /proc files report no size.
            Body::Dir | Body::Proc(_) => 0,
        };
        Self {
            file_type: FileType { dir: node.is_dir() },
            len,
            mode: node.mode,
            modified: node.modified,
        }
    }

    /// What the path is.
    #[must_use]
    pub fn file_type(&self) -> FileType {
        self.file_type
    }

    /// A folder.
    #[must_use]
    pub fn is_dir(&self) -> bool {
        self.file_type.is_dir()
    }

    /// A regular file.
    #[must_use]
    pub fn is_file(&self) -> bool {
        self.file_type.is_file()
    }

    /// Never: the demo system has no links.
    #[must_use]
    pub fn is_symlink(&self) -> bool {
        false
    }

    /// Size in bytes.
    #[must_use]
    pub fn len(&self) -> u64 {
        self.len
    }

    /// Whether the size is zero.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The mode bits.
    #[must_use]
    pub fn permissions(&self) -> Permissions {
        Permissions { mode: self.mode }
    }

    /// When it last changed.
    ///
    /// # Errors
    /// Never: the demo system keeps the time of every change.
    pub fn modified(&self) -> io::Result<SystemTime> {
        Ok(self.modified)
    }
}

/// What is at `path`.
///
/// # Errors
/// When nothing is there.
pub fn metadata(path: impl AsRef<Path>) -> io::Result<Metadata> {
    let path = normalize(path.as_ref());
    with(|tree| tree.get(&path).map(Metadata::of).ok_or_else(not_found))
}

/// [`metadata`]: there are no links not to follow.
///
/// # Errors
/// When nothing is there.
pub fn symlink_metadata(path: impl AsRef<Path>) -> io::Result<Metadata> {
    metadata(path)
}
