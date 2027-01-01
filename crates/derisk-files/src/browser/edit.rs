//! Making, renaming and trashing entries of the open folder.

use derisk_words::t;
use std::{
    collections::BTreeSet,
    io,
    path::{Path, PathBuf},
};

use derisk_sys::fs;

use super::{Browser, invalid};
use crate::fs_ops;

impl Browser {
    /// Creates an empty folder in the current directory.
    ///
    /// # Errors
    /// When the name is not valid or is taken, or the folder cannot be made.
    pub fn create_folder(&mut self, name: &str) -> io::Result<PathBuf> {
        let path = self.cwd.join(fs_ops::validate_name(name).map_err(invalid)?);
        fs::create_dir(&path)?;
        self.refresh()?;
        self.selection = BTreeSet::from([path.clone()]);
        Ok(path)
    }

    /// Creates an empty file in the current directory.
    ///
    /// # Errors
    /// When the name is not valid or is taken, or the file cannot be made.
    pub fn create_file(&mut self, name: &str) -> io::Result<PathBuf> {
        let path = self.cwd.join(fs_ops::validate_name(name).map_err(invalid)?);
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        self.refresh()?;
        self.selection = BTreeSet::from([path.clone()]);
        Ok(path)
    }

    /// Renames an entry within its directory. Never overwrites.
    ///
    /// # Errors
    /// When the name is not valid or is taken, or the entry cannot be moved.
    pub fn rename(&mut self, path: &Path, new_name: &str) -> io::Result<PathBuf> {
        let dir = path.parent().unwrap_or(&self.cwd);
        let target = dir.join(fs_ops::validate_name(new_name).map_err(invalid)?);
        if target != path {
            fs_ops::move_path(path, &target)?;
        }
        self.refresh()?;
        self.selection = BTreeSet::from([target.clone()]);
        Ok(target)
    }

    /// Moves the selection to the trash. Returns how many entries moved;
    /// stops at the first failure.
    ///
    /// # Errors
    /// When there is no trash, or an entry cannot be moved there.
    pub fn trash_selection(&mut self) -> io::Result<usize> {
        let trash = self
            .trash
            .clone()
            .ok_or_else(|| io::Error::new(io::ErrorKind::Unsupported, t!("no trash available")))?;
        let mut moved = 0;
        let result = self.selection.iter().try_for_each(|path| {
            trash.put(path)?;
            moved += 1;
            Ok(())
        });
        self.refresh()?;
        result.map(|()| moved)
    }
}
