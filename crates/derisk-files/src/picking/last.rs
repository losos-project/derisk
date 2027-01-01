//! The folder that something was picked in last, where the next pick starts.

use std::{
    io,
    path::{Path, PathBuf},
};

use derisk_sys::{env, fs};

use crate::fs_ops::Percent;

/// The file that remembers it.
#[derive(Clone, Debug, Default)]
pub struct LastFolder(Option<PathBuf>);

impl LastFolder {
    /// The person's: `$XDG_STATE_HOME/derisk/picked-folder`.
    #[must_use]
    pub fn of_person() -> Self {
        let state = env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|state| state.is_absolute())
            .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".local/state")));
        Self(state.map(|state| state.join("derisk/picked-folder")))
    }

    /// The one in `file`, which need not be there yet.
    #[must_use]
    pub const fn at(file: PathBuf) -> Self {
        Self(Some(file))
    }

    /// The folder, if one was picked in and it is still there.
    #[must_use]
    pub fn read(&self) -> Option<PathBuf> {
        let text = fs::read_to_string(self.0.as_ref()?).ok()?;
        Percent::decode(text.trim_end()).filter(|folder| fs::is_dir(folder))
    }

    /// Remembers `folder`.
    ///
    /// # Errors
    /// When the file cannot be written.
    pub fn write(&self, folder: &Path) -> io::Result<()> {
        let Some(file) = &self.0 else {
            return Ok(());
        };
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(file, Percent::encode(folder))
    }
}
