//! Moving between folders, and back and forward through where it has been.

use std::{
    io,
    path::{Path, PathBuf},
};

use super::Browser;
use crate::fs_ops;

impl Browser {
    /// Opens a directory, recording history. On error nothing changes.
    ///
    /// # Errors
    /// When `dir` cannot be listed.
    pub fn navigate(&mut self, dir: impl AsRef<Path>) -> io::Result<()> {
        let dir = derisk_sys::path::absolute(dir.as_ref())?;
        self.enter(dir)?;
        self.forward.clear();
        Ok(())
    }

    fn enter(&mut self, dir: PathBuf) -> io::Result<()> {
        let mut entries = fs_ops::list(&dir)?;
        std::mem::swap(&mut self.entries, &mut entries);
        let previous = std::mem::replace(&mut self.cwd, dir);
        self.back.push(previous);
        self.selection.clear();
        self.filter.clear();
        self.sort_entries();
        Ok(())
    }

    /// Whether [`Browser::go_back`] would do anything.
    #[must_use]
    pub fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }

    /// Whether [`Browser::go_forward`] would do anything.
    #[must_use]
    pub fn can_go_forward(&self) -> bool {
        !self.forward.is_empty()
    }

    /// Returns to the previous directory.
    ///
    /// # Errors
    /// When that directory cannot be listed any more.
    pub fn go_back(&mut self) -> io::Result<()> {
        let Some(dir) = self.back.pop() else {
            return Ok(());
        };
        let here = self.cwd.clone();
        match self.enter(dir.clone()) {
            Ok(()) => {
                // `enter` recorded `here` as back history; it belongs ahead.
                self.back.pop();
                self.forward.push(here);
                Ok(())
            }
            Err(error) => {
                self.back.push(dir);
                Err(error)
            }
        }
    }

    /// Undoes [`Browser::go_back`].
    ///
    /// # Errors
    /// When that directory cannot be listed any more.
    pub fn go_forward(&mut self) -> io::Result<()> {
        let Some(dir) = self.forward.pop() else {
            return Ok(());
        };
        self.enter(dir.clone())
            .inspect_err(|_| self.forward.push(dir))
    }

    /// Opens the parent directory.
    ///
    /// # Errors
    /// When the parent cannot be listed.
    pub fn go_up(&mut self) -> io::Result<()> {
        match self.cwd.parent().map(Path::to_path_buf) {
            Some(parent) => self.navigate(parent),
            None => Ok(()),
        }
    }
}
