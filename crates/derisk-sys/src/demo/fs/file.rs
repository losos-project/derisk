//! An open file, read and written at its position.

use std::{
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

use crate::demo::{Body, now, with};

use super::{
    Access, Metadata, OpenOptions, Permissions, metadata, not_found, read, set_permissions,
};

/// An open file. It names its path rather than holding the contents, so
/// what it reads and writes is always the tree's, and a file renamed or
/// removed while open stops working.
#[derive(Debug)]
pub struct File {
    pub(super) path: PathBuf,
    pub(super) position: u64,
    pub(super) access: Access,
}

impl File {
    /// Opens `path` for reading.
    ///
    /// # Errors
    /// When nothing is there.
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        OpenOptions::new().read(true).open(path)
    }

    /// Opens `path` for writing, emptying or making it.
    ///
    /// # Errors
    /// When it is a folder, or the folder it would be in is missing.
    pub fn create(path: impl AsRef<Path>) -> io::Result<Self> {
        OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)
    }

    /// What the file is.
    ///
    /// # Errors
    /// When the file has been removed or renamed.
    pub fn metadata(&self) -> io::Result<Metadata> {
        metadata(&self.path)
    }

    /// Changes the file's mode bits.
    ///
    /// # Errors
    /// When the file has been removed or renamed.
    pub fn set_permissions(&self, permissions: Permissions) -> io::Result<()> {
        set_permissions(&self.path, permissions)
    }

    /// Nothing to flush: writes land in the tree as they are made.
    ///
    /// # Errors
    /// When the file has been removed or renamed.
    pub fn sync_all(&self) -> io::Result<()> {
        self.metadata().map(drop)
    }

    /// [`File::sync_all`].
    ///
    /// # Errors
    /// When the file has been removed or renamed.
    pub fn sync_data(&self) -> io::Result<()> {
        self.sync_all()
    }

    /// Cuts or zero-extends the file to `size` bytes.
    ///
    /// # Errors
    /// When it is not open for writing, or has been removed or renamed.
    pub fn set_len(&self, size: u64) -> io::Result<()> {
        self.with_data(|data| {
            data.resize(Self::offset(size)?, 0);
            Ok(())
        })
    }

    /// A position in a file as an index into its bytes.
    fn offset(position: u64) -> io::Result<usize> {
        usize::try_from(position).map_err(|_| io::ErrorKind::FileTooLarge.into())
    }

    fn with_data<R>(&self, f: impl FnOnce(&mut Vec<u8>) -> io::Result<R>) -> io::Result<R> {
        if !self.access.writes() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "not opened for writing",
            ));
        }
        with(|tree| {
            let node = tree.get_mut(&self.path).ok_or_else(not_found)?;
            let Body::File(data) = &mut node.body else {
                return Err(io::ErrorKind::PermissionDenied.into());
            };
            node.modified = now();
            f(data)
        })
    }
}

impl Read for File {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if !self.access.read {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "not opened for reading",
            ));
        }
        let data = read(&self.path)?;
        let start = Self::offset(self.position)?.min(data.len());
        let n = (&data[start..]).read(buf)?;
        self.position += n as u64;
        Ok(n)
    }
}

impl Write for File {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let (append, position) = (self.access.append, Self::offset(self.position)?);
        let end = self.with_data(|data| {
            let start = if append { data.len() } else { position };
            if data.len() < start {
                data.resize(start, 0);
            }
            let overlap = (data.len() - start).min(buf.len());
            data[start..start + overlap].copy_from_slice(&buf[..overlap]);
            data.extend_from_slice(&buf[overlap..]);
            Ok(start + buf.len())
        })?;
        self.position = end as u64;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Seek for File {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let len = self.metadata()?.len();
        let position = match to {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::End(n) => len.checked_add_signed(n),
            SeekFrom::Current(n) => self.position.checked_add_signed(n),
        };
        self.position = position.ok_or(io::ErrorKind::InvalidInput)?;
        Ok(self.position)
    }
}
