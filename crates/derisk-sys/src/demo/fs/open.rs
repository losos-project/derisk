//! How a file is opened.

use std::{io, path::Path};

use crate::demo::{Body, Node, normalize, now, with};

use super::{File, check_parent, not_found};

/// How to open a file, as `std::fs::OpenOptions` says it.
#[derive(Clone, Debug, Default)]
pub struct OpenOptions {
    access: Access,
    on_open: OnOpen,
    mode: Option<u32>,
}

/// What may be done with an open file.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Access {
    pub(super) read: bool,
    write: bool,
    pub(super) append: bool,
}

impl Access {
    pub(super) fn writes(self) -> bool {
        self.write || self.append
    }
}

/// What opening does to the path.
#[derive(Clone, Copy, Debug, Default)]
struct OnOpen {
    truncate: bool,
    create: bool,
    create_new: bool,
}

impl OpenOptions {
    /// Nothing allowed yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Allows reading.
    pub fn read(&mut self, read: bool) -> &mut Self {
        self.access.read = read;
        self
    }

    /// Allows writing.
    pub fn write(&mut self, write: bool) -> &mut Self {
        self.access.write = write;
        self
    }

    /// Writes go to the end.
    pub fn append(&mut self, append: bool) -> &mut Self {
        self.access.append = append;
        self
    }

    /// Empties the file on opening.
    pub fn truncate(&mut self, truncate: bool) -> &mut Self {
        self.on_open.truncate = truncate;
        self
    }

    /// Makes the file if it is missing.
    pub fn create(&mut self, create: bool) -> &mut Self {
        self.on_open.create = create;
        self
    }

    /// Makes the file, failing if something is there.
    pub fn create_new(&mut self, create_new: bool) -> &mut Self {
        self.on_open.create_new = create_new;
        self
    }

    /// Opens `path`.
    ///
    /// # Errors
    /// When it asks for neither reading nor writing, or the path is not as asked.
    pub fn open(&self, path: impl AsRef<Path>) -> io::Result<File> {
        let path = normalize(path.as_ref());
        let writes = self.access.writes();
        if !self.access.read && !writes {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        with(|tree| {
            match tree.get_mut(&path) {
                Some(_) if self.on_open.create_new => {
                    return Err(io::ErrorKind::AlreadyExists.into());
                }
                Some(node) if node.is_dir() && writes => {
                    return Err(io::ErrorKind::IsADirectory.into());
                }
                Some(node) => {
                    if self.on_open.truncate && writes {
                        node.body = Body::File(Vec::new());
                        node.modified = now();
                    }
                }
                None if self.on_open.create || self.on_open.create_new => {
                    check_parent(tree, &path)?;
                    // umask 022, as a plain create would get.
                    let mode = self.mode.unwrap_or(0o666) & !0o022;
                    tree.insert(path.clone(), Node::file(Vec::new(), mode));
                }
                None => return Err(not_found()),
            }
            Ok(())
        })?;
        Ok(File {
            path,
            position: 0,
            access: self.access,
        })
    }
}

/// `std::os::unix::fs::OpenOptionsExt` for the demo system.
pub trait OpenOptionsExt {
    /// The mode a new file gets.
    fn mode(&mut self, mode: u32) -> &mut Self;
    /// Ignored: no `O_*` flag changes anything here.
    fn custom_flags(&mut self, flags: i32) -> &mut Self;
}

impl OpenOptionsExt for OpenOptions {
    fn mode(&mut self, mode: u32) -> &mut Self {
        self.mode = Some(mode);
        self
    }

    fn custom_flags(&mut self, _: i32) -> &mut Self {
        self
    }
}
