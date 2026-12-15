//! What a preview runs.

use std::{path::PathBuf, process::Command};

/// What to run as a preview.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PreviewSource {
    /// A native program that opens its own window.
    Native {
        /// The program.
        program: PathBuf,
        /// Its arguments.
        #[serde(default)]
        args: Vec<String>,
        /// The folder to start it in.
        #[serde(default)]
        cwd: Option<PathBuf>,
    },
    /// What a saved artifact held before previews were native programs only
    /// (a WebAssembly component); it can be listed but not run.
    #[serde(other)]
    Unsupported,
}

impl PreviewSource {
    /// A short name for the app, for lists and messages.
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::Native { program, .. } => program.display().to_string(),
            Self::Unsupported => "an app from an older Agent".to_owned(),
        }
    }

    /// The command that starts the app.
    ///
    /// # Errors
    ///
    /// Returns an error for a source that can no longer be run.
    pub fn command(&self) -> std::io::Result<Command> {
        match self {
            Self::Native { program, args, cwd } => {
                let mut command = Command::new(program);
                command.args(args);
                if let Some(cwd) = cwd {
                    command.current_dir(cwd);
                }
                Ok(command)
            }
            Self::Unsupported => Err(std::io::Error::other(
                "this app was saved by an older Agent that previewed WebAssembly; build it again",
            )),
        }
    }
}
