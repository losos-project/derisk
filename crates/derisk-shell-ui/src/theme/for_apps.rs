//! What an app in a sandbox may have of the session.

use std::{io, path::PathBuf};

use mcsapi_theme::{Theme, export};

use super::{replace, runtime_dir};

/// `$XDG_RUNTIME_DIR/derisk-apps`: the theme, and a socket that answers an app
/// about itself. The session's own folder has the agent socket, which reads
/// the screen and types.
pub struct ForApps;

impl ForApps {
    /// The folder. `None` when `XDG_RUNTIME_DIR` is unset or relative.
    #[must_use]
    pub fn dir() -> Option<PathBuf> {
        runtime_dir().map(|dir| dir.with_file_name("derisk-apps"))
    }

    /// Writes its `theme.json`, which has all that an app draws with.
    ///
    /// # Errors
    /// It, or the folder, cannot be written.
    pub fn publish(id: &str, theme: &Theme) -> io::Result<()> {
        Self::dir().map_or(Ok(()), |dir| {
            replace(&dir.join("theme.json"), &export::json(id, theme))
        })
    }
}
