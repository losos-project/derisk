//! A socket that this user alone may connect to.

use std::{
    os::unix::{
        fs::{DirBuilderExt, FileTypeExt, PermissionsExt},
        net::{UnixListener, UnixStream},
    },
    path::Path,
};

use derisk_ipc::ipc;

use crate::Result;

pub(crate) struct PrivateSocket;

impl PrivateSocket {
    /// Binds `path`, unless another session has it.
    pub(crate) fn bind(path: &Path) -> Result<UnixListener> {
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(dir)?;
            ipc::check_socket_dir(dir)?;
        }
        if let Ok(meta) = std::fs::symlink_metadata(path) {
            if !meta.file_type().is_socket() {
                return Err(format!("{} exists and is not a socket", path.display()).into());
            }
            // Refuse to take over a live session's socket; remove a stale one.
            match UnixStream::connect(path) {
                Ok(_) => return Err(format!("{} is already in use", path.display()).into()),
                Err(e) if e.kind() == std::io::ErrorKind::ConnectionRefused => {
                    std::fs::remove_file(path)?;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        let listener = UnixListener::bind(path)?;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
        Ok(listener)
    }
}
