//! The demo system's `std::fs`: the same names and signatures, as far as
//! the apps use them, over the in-memory tree.
//!
//! There are no links, owners or devices: a rename never crosses
//! filesystems, and modes are kept but never checked.

mod dir;
mod dir_builder;
mod file;
mod metadata;
mod open;

use std::{
    io::{self, Write},
    path::{Path, PathBuf},
};

use super::{Body, Node, Tree, elapsed, normalize, with};

pub use dir::{
    DirEntry, ReadDir, create_dir, create_dir_all, read_dir, remove_dir, remove_dir_all,
};
pub use dir_builder::{DirBuilder, DirBuilderExt};
pub use file::File;
pub use metadata::{FileType, Metadata, Permissions, PermissionsExt, metadata, symlink_metadata};
pub use open::{OpenOptions, OpenOptionsExt};

use open::Access;

fn not_found() -> io::Error {
    io::ErrorKind::NotFound.into()
}

/// The parent of `path` must exist and be a folder for anything to be made
/// in it.
fn check_parent(tree: &Tree, path: &Path) -> io::Result<()> {
    match path.parent().map(|parent| tree.get(parent)) {
        // `/` itself.
        None => Ok(()),
        Some(Some(node)) if node.is_dir() => Ok(()),
        Some(Some(_)) => Err(io::ErrorKind::NotADirectory.into()),
        Some(None) => Err(not_found()),
    }
}

/// The paths directly inside `dir`.
fn children(tree: &Tree, dir: &Path) -> Vec<PathBuf> {
    tree.range(dir.to_owned()..)
        .skip(1)
        .take_while(|(path, _)| path.starts_with(dir))
        .filter(|(path, _)| path.parent() == Some(dir))
        .map(|(path, _)| path.clone())
        .collect()
}

/// `dir` and everything under it.
fn subtree(tree: &Tree, dir: &Path) -> Vec<PathBuf> {
    tree.range(dir.to_owned()..)
        .take_while(|(path, _)| path.starts_with(dir))
        .map(|(path, _)| path.clone())
        .collect()
}

fn contents(node: &Node) -> io::Result<Vec<u8>> {
    match &node.body {
        Body::Dir => Err(io::ErrorKind::IsADirectory.into()),
        Body::File(data) => Ok(data.clone()),
        Body::Proc(write) => Ok(write(elapsed())),
    }
}

/// Always an error: the demo system has no links.
///
/// # Errors
/// That it is not a link, or that nothing is there.
pub fn read_link(path: impl AsRef<Path>) -> io::Result<PathBuf> {
    metadata(path)?;
    Err(io::Error::new(io::ErrorKind::InvalidInput, "not a link"))
}

/// `path` made absolute, when something is there.
///
/// # Errors
/// When nothing is there.
pub fn canonicalize(path: impl AsRef<Path>) -> io::Result<PathBuf> {
    let path = normalize(path.as_ref());
    metadata(&path).map(|_| path)
}

/// A file's bytes.
///
/// # Errors
/// When nothing is there, or it is a folder.
pub fn read(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
    let path = normalize(path.as_ref());
    with(|tree| contents(tree.get(&path).ok_or_else(not_found)?))
}

/// A file's text.
///
/// # Errors
/// When it cannot be read, or is not UTF-8.
pub fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
    String::from_utf8(read(path)?).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Replaces a file's contents, making it if it is missing.
///
/// # Errors
/// When it is a folder, or the folder it would be in is missing.
pub fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<()> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?
        .write_all(contents.as_ref())
}

/// Removes a file.
///
/// # Errors
/// When nothing is there, or it is a folder.
pub fn remove_file(path: impl AsRef<Path>) -> io::Result<()> {
    let path = normalize(path.as_ref());
    with(|tree| match tree.get(&path) {
        Some(node) if node.is_dir() => Err(io::ErrorKind::IsADirectory.into()),
        Some(_) => {
            tree.remove(&path);
            Ok(())
        }
        None => Err(not_found()),
    })
}

/// Moves `from` to `to`, replacing a file or an empty folder there, as
/// `rename(2)` does.
///
/// # Errors
/// When `from` is missing, or `to` cannot be replaced or is inside `from`.
pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<()> {
    let (from, to) = (normalize(from.as_ref()), normalize(to.as_ref()));
    with(|tree| {
        let moving_dir = tree.get(&from).ok_or_else(not_found)?.is_dir();
        check_parent(tree, &to)?;
        if from == to {
            return Ok(());
        }
        if to.starts_with(&from) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        match tree.get(&to) {
            Some(there) if there.is_dir() && !moving_dir => {
                return Err(io::ErrorKind::IsADirectory.into());
            }
            Some(there) if !there.is_dir() && moving_dir => {
                return Err(io::ErrorKind::NotADirectory.into());
            }
            Some(_) if moving_dir && !children(tree, &to).is_empty() => {
                return Err(io::ErrorKind::DirectoryNotEmpty.into());
            }
            _ => {}
        }
        tree.remove(&to);
        for old in subtree(tree, &from) {
            if let Ok(rest) = old.strip_prefix(&from)
                && let Some(node) = tree.remove(&old)
            {
                tree.insert(to.join(rest), node);
            }
        }
        Ok(())
    })
}

/// Copies a file's contents and mode, returning how many bytes it copied.
///
/// # Errors
/// When `from` cannot be read or `to` cannot be written.
pub fn copy(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<u64> {
    let (data, mode) = {
        let from = normalize(from.as_ref());
        with(|tree| {
            let node = tree.get(&from).ok_or_else(not_found)?;
            contents(node).map(|data| (data, node.mode))
        })?
    };
    write(&to, &data)?;
    set_permissions(&to, Permissions { mode })?;
    Ok(data.len() as u64)
}

/// Changes a path's mode bits.
///
/// # Errors
/// When nothing is there.
pub fn set_permissions(path: impl AsRef<Path>, permissions: Permissions) -> io::Result<()> {
    let path = normalize(path.as_ref());
    with(|tree| {
        tree.get_mut(&path).ok_or_else(not_found)?.mode = permissions.mode;
        Ok(())
    })
}
