//! Making folders.

use std::{
    io,
    path::{Path, PathBuf},
};

use crate::demo::{Node, normalize, with};

use super::check_parent;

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
    #[must_use]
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
    ///
    /// # Errors
    /// When something is in the way, or the folder above is missing.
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
