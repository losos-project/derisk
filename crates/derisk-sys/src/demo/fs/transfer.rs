//! Moving and copying what is there already.

use std::{io, path::Path};

use super::{
    Permissions, check_parent, children, contents, normalize, not_found, set_permissions, subtree,
    with, write,
};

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
