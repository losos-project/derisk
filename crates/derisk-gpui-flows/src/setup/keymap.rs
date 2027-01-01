//! Telling the compositor which keyboard layout to type in.

use std::{io::Write, os::unix::net::UnixStream, path::Path};

use tracing::warn;

/// The line to the compositor under the setup, when it listens for one.
#[derive(Debug, Default)]
pub struct Keymap(Option<UnixStream>);

impl Keymap {
    /// Connects to the socket at `path`, if there is one to connect to.
    #[must_use]
    pub fn connect(path: Option<&Path>) -> Self {
        let Some(path) = path else {
            return Self(None);
        };
        match UnixStream::connect(path) {
            Ok(stream) => Self(Some(stream)),
            Err(error) => {
                warn!(%error, "cannot reach the compositor to change the keyboard layout");
                Self(None)
            }
        }
    }

    /// Switches the seat to the XKB layout `code`: its name, and after a
    /// space its variant, if it is one.
    pub fn set(&mut self, code: &str) {
        let Some(stream) = &mut self.0 else {
            return;
        };
        if let Err(error) = writeln!(stream, "{code}") {
            warn!(%error, "cannot change the keyboard layout");
            self.0 = None;
        }
    }
}
