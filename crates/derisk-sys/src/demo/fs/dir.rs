//! Folders: listing, making and removing them.

use std::{
    ffi::OsString,
    io,
    path::{Path, PathBuf},
};

use crate::demo::{Node, normalize, with};

use super::{FileType, Metadata, check_parent, children, metadata, not_found, subtree};

/// One entry of [`read_dir`].
#[derive(Debug)]
pub struct DirEntry {
    path: PathBuf,
}

impl DirEntry {
    /// The entry's full path.
    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }

    /// The entry's name.
    pub fn file_name(&self) -> OsString {
        self.path.file_name().unwrap_or_default().to_owned()
    }

    /// What the entry is.
    pub fn metadata(&self) -> io::Result<Metadata> {
        metadata(&self.path)
    }

    /// What kind of entry it is.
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
pub fn read_dir(path: impl AsRef<Path>) -> io::Result<ReadDir> {
    let path = normalize(path.as_ref());
    with(|tree| match tree.get(&path) {
        Some(node) if node.is_dir() => Ok(ReadDir(children(tree, &path).into_iter())),
        Some(_) => Err(io::ErrorKind::NotADirectory.into()),
        None => Err(not_found()),
    })
}

/// Makes one folder.
pub fn create_dir(path: impl AsRef<Path>) -> io::Result<()> {
    DirBuilder::new().create(path)
}

/// Makes a folder and any missing above it.
pub fn create_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
    DirBuilder::new().recursive(true).create(path)
}

/// Removes an empty folder.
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

/// Makes folders, as `std::fs::DirBuilder` does.
#[derive(Clone, Debug)]
pub struct DirBuilder {
    recursive: bool,
    mode: u32,
}

impl Default for DirBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl DirBuilder {
    /// Makes one folder, mode `0o755`.
    pub fn new() -> Self {
        Self {
            recursive: false,
            mode: 0o755,
        }
    }

    /// Also makes missing folders above, and accepts one already there.
    pub fn recursive(&mut self, recursive: bool) -> &mut Self {
        self.recursive = recursive;
        self
    }

    /// Makes the folder.
    pub fn create(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = normalize(path.as_ref());
        with(|tree| {
            if self.recursive {
                let missing: Vec<PathBuf> = path
                    .ancestors()
                    .take_while(|p| !tree.contains_key(*p))
                    .map(Path::to_owned)
                    .collect();
                if let Some(top) = missing.last() {
                    check_parent(tree, top)?;
                }
                if tree.get(&path).is_some_and(|node| !node.is_dir()) {
                    return Err(io::ErrorKind::AlreadyExists.into());
                }
                for dir in missing.into_iter().rev() {
                    tree.insert(dir, Node::dir(self.mode));
                }
                Ok(())
            } else if tree.contains_key(&path) {
                Err(io::ErrorKind::AlreadyExists.into())
            } else {
                check_parent(tree, &path)?;
                tree.insert(path, Node::dir(self.mode));
                Ok(())
            }
        })
    }
}

/// `std::os::unix::fs::DirBuilderExt` for the demo system.
pub trait DirBuilderExt {
    /// The mode new folders get.
    fn mode(&mut self, mode: u32) -> &mut Self;
}

impl DirBuilderExt for DirBuilder {
    fn mode(&mut self, mode: u32) -> &mut Self {
        self.mode = mode;
        self
    }
}
