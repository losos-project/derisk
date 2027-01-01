//! Copying and moving whole trees, safe in a folder that others can write.

use derisk_words::t;
use std::{io, path::Path};

use derisk_sys::{fs, unix::PermissionsExt};

/// Copies a file, symbolic link, or directory tree to `to`, which must not
/// exist. Symbolic links are copied as links, not followed.
///
/// # Errors
/// When `to` exists or is inside `from`, or a file cannot be copied.
pub fn copy_recursive(from: &Path, to: &Path) -> io::Result<()> {
    if to.starts_with(from) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            t!("cannot copy a folder into itself"),
        ));
    }
    copy_into(from, to)
}

// Nothing is written by path below `to` once `to` is made. A directory is
// created owner-only, opened without following links, and filled through
// `/proc/self/fd/<fd>/<name>`, which names the directory that was opened
// rather than whatever `to` names by then; files are created with `O_EXCL`.
// In a folder another user can write, they could otherwise swap a freshly
// made directory for a symlink to, say, `~/.config/autostart` between its
// creation and the files going in, and the copy would put their files there.
// Each directory gets its source's mode only once it is full.
#[cfg(unix)]
fn copy_into(from: &Path, to: &Path) -> io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
    let meta = fs::symlink_metadata(from)?;
    let mode = meta.permissions().mode() & 0o7777;
    if meta.file_type().is_symlink() {
        std::os::unix::fs::symlink(fs::read_link(from)?, to)
    } else if meta.is_dir() {
        fs::DirBuilder::new().mode(0o700).create(to)?;
        let dir = fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
            .open(to)?;
        let held =
            Path::new("/proc/self/fd").join(std::os::fd::AsRawFd::as_raw_fd(&dir).to_string());
        // The source is held the same way, so a swap of `from` for a link
        // after the check above cannot redirect the walk.
        let source = fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
            .open(from)?;
        let source_held =
            Path::new("/proc/self/fd").join(std::os::fd::AsRawFd::as_raw_fd(&source).to_string());
        for item in fs::read_dir(&source_held)? {
            let name = item?.file_name();
            copy_into(&source_held.join(&name), &held.join(&name))?;
        }
        dir.set_permissions(fs::Permissions::from_mode(mode))
    } else {
        let mut source = fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW)
            .open(from)?;
        let mut target = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(to)?;
        io::copy(&mut source, &mut target)?;
        target.set_permissions(fs::Permissions::from_mode(mode))
    }
}

/// The demo system a browser build runs on has one user and no links, so
/// there is no swap to guard against: the copy is a plain walk.
#[cfg(not(unix))]
fn copy_into(from: &Path, to: &Path) -> io::Result<()> {
    let mode = fs::symlink_metadata(from)?.permissions().mode() & 0o7777;
    if fs::is_dir(from) {
        fs::create_dir(to)?;
        for item in fs::read_dir(from)? {
            let name = item?.file_name();
            copy_into(&from.join(&name), &to.join(&name))?;
        }
    } else {
        fs::copy(from, to)?;
    }
    fs::set_permissions(to, fs::Permissions::from_mode(mode))
}

/// Moves `from` to `to`, copying and removing when they are on different
/// filesystems. `to` must not exist.
///
/// # Errors
/// When `to` exists or is inside `from`, or a file cannot be moved.
pub fn move_path(from: &Path, to: &Path) -> io::Result<()> {
    if fs::symlink_metadata(to).is_ok() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    if to.starts_with(from) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            t!("cannot move a folder into itself"),
        ));
    }
    match fs::rename(from, to) {
        Err(error) if error.kind() == io::ErrorKind::CrossesDevices => {
            copy_recursive(from, to)?;
            remove(from)
        }
        result => result,
    }
}

fn remove(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}
