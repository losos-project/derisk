//! Copying, cutting and pasting entries.

use derisk_words::t;
use std::{ffi::OsString, io, path::PathBuf};

use super::{Browser, ClipboardOp, invalid};
use crate::fs_ops;

impl Browser {
    /// Puts the selection on the clipboard.
    pub fn set_clipboard(&mut self, op: ClipboardOp) {
        if !self.selection.is_empty() {
            self.clipboard = Some((op, self.selection.iter().cloned().collect()));
        }
    }

    /// The clipboard's operation and paths.
    #[must_use]
    pub fn clipboard(&self) -> Option<(ClipboardOp, &[PathBuf])> {
        self.clipboard
            .as_ref()
            .map(|(op, paths)| (*op, paths.as_slice()))
    }

    /// Pastes the clipboard into the current directory, renaming on name
    /// clashes, and returns the paths. What was cut here stays put.
    ///
    /// # Errors
    /// When an entry cannot be copied or moved; those after it are left.
    pub fn paste(&mut self) -> io::Result<Vec<PathBuf>> {
        let Some((op, paths)) = self.clipboard.clone() else {
            return Ok(Vec::new());
        };
        let mut pasted = Vec::new();
        let mut moved = false;
        let result = paths.iter().try_for_each(|from| {
            let name: OsString = from
                .file_name()
                .ok_or_else(|| invalid(t!("no file name")))?
                .into();
            if op == ClipboardOp::Cut && from.parent() == Some(self.cwd.as_path()) {
                pasted.push(from.clone());
                return Ok(());
            }
            let to = fs_ops::unused_path(&self.cwd, &name);
            match op {
                ClipboardOp::Copy => fs_ops::copy_recursive(from, &to)?,
                ClipboardOp::Cut => {
                    fs_ops::move_path(from, &to)?;
                    moved = true;
                }
            }
            pasted.push(to);
            Ok(())
        });
        // A cut is used up once it moves something; pasting it back into its
        // own folder keeps it for pasting elsewhere.
        if moved && result.is_ok() {
            self.clipboard = None;
        }
        self.refresh()?;
        self.selection = pasted.iter().cloned().collect();
        result.map(|()| pasted)
    }
}
