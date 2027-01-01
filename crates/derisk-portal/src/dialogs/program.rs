//! Finding `derisk-gpui`, which draws every window an app's request needs.

use std::{
    io,
    path::{Path, PathBuf},
};

/// Where it is.
#[derive(Clone, Debug)]
pub struct Program(PathBuf);

impl Program {
    /// `$DERISK_PORTAL_DIALOG`, else `derisk-gpui` beside this binary or on
    /// `PATH`.
    ///
    /// # Errors
    /// When it is in none of them.
    pub fn find() -> io::Result<Self> {
        if let Some(program) = std::env::var_os("DERISK_PORTAL_DIALOG") {
            return Ok(Self(program.into()));
        }
        let beside = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_owned));
        let path = std::env::var_os("PATH").unwrap_or_default();
        beside
            .into_iter()
            .chain(std::env::split_paths(&path))
            .map(|folder| folder.join("derisk-gpui"))
            .find(|program| Self::runs(program))
            .map(Self)
            .ok_or_else(|| {
                let why = "derisk-gpui, which asks the person, is not installed";
                io::Error::new(io::ErrorKind::NotFound, why)
            })
    }

    /// The program at `path`.
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    fn runs(path: &Path) -> bool {
        use std::os::unix::fs::PermissionsExt as _;
        path.metadata()
            .is_ok_and(|found| found.is_file() && found.permissions().mode() & 0o111 != 0)
    }

    /// Its path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }
}
