//! Folders: listing and removing them.

use std::{
    ffi::OsString,
    io,
    path::{Path, PathBuf},
};

use crate::demo::{normalize, with};

use super::{DirBuilder, FileType, Metadata, children, metadata, not_found, subtree};

/// One entry of [`read_dir`].
#[derive(Debug)]
pub struct DirEntry {
    path: PathBuf,
}

impl DirEntry {
    /// The entry's full path.
    #[must_use]
    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }

    /// The entry's name.
    #[must_use]
    pub fn file_name(&self) -> OsString {
        self.path.file_name().unwrap_or_default().to_owned()
    }

    /// What the entry is.
    ///
    /// # Errors
    /// When it has gone since it was listed.
    pub fn metadata(&self) -> io::Result<Metadata> {
        metadata(&self.path)
    }

    /// What kind of entry it is.
    ///
    /// # Errors
    /// When it has gone since it was listed.
    pub fn file_type(&self) -> io::Result<FileType> {
        self.metadata().map(|m| m.file_type())
    }
}

/// The entries of a folder as it was when [`read_dir`] was called.
#[derive(Debug)]
pub struct ReadDir(std::vec::IntoIter<PathBuf>);

impl Iterator for ReadDir {
    type Item = io::Result<DirEntry>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|path| Ok(DirEntry { path }))
    }
}

/// Lists a folder.
///
/// # Errors
/// When nothing is there, or it is not a folder.
pub fn read_dir(path: impl AsRef<Path>) -> io::Result<ReadDir> {
    let path = normalize(path.as_ref());
    with(|tree| match tree.get(&path) {
        Some(node) if node.is_dir() => Ok(ReadDir(children(tree, &path).into_iter())),
        Some(_) => Err(io::ErrorKind::NotADirectory.into()),
        None => Err(not_found()),
    })
}

/// Makes one folder.
///
/// # Errors
/// When something is there already, or the folder above is missing.
pub fn create_dir(path: impl AsRef<Path>) -> io::Result<()> {
    DirBuilder::new().create(path)
}

/// Makes a folder and any missing above it.
///
/// # Errors
/// When a file is in the way.
pub fn create_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
    DirBuilder::new().recursive(true).create(path)
}

/// Removes an empty folder.
///
/// # Errors
/// When nothing is there, or it is not an empty folder.
pub fn remove_dir(path: impl AsRef<Path>) -> io::Result<()> {
    let path = normalize(path.as_ref());
    with(|tree| match tree.get(&path) {
        Some(node) if !node.is_dir() => Err(io::ErrorKind::NotADirectory.into()),
        Some(_) if !children(tree, &path).is_empty() => {
            Err(io::ErrorKind::DirectoryNotEmpty.into())
        }
        Some(_) => {
            tree.remove(&path);
            Ok(())
        }
        None => Err(not_found()),
    })
}

/// Removes a folder and everything in it.
///
/// # Errors
/// When nothing is there, or it is not a folder.
pub fn remove_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
    let path = normalize(path.as_ref());
    with(|tree| match tree.get(&path) {
        Some(node) if !node.is_dir() => Err(io::ErrorKind::NotADirectory.into()),
        Some(_) => {
            for gone in subtree(tree, &path) {
                tree.remove(&gone);
            }
            Ok(())
        }
        None => Err(not_found()),
    })
}
