//! The new file that a save writes before it takes the document's place.

use derisk_words::t;
use std::{
    io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
};

use derisk_sys::{fs, unix::OpenOptionsExt};

/// Creates a new, empty file next to `path` for an atomic save, readable only
/// by its owner until the caller sets its mode.
///
/// The name is fresh each time and the file is created with `O_EXCL`, which
/// never follows a symlink and never opens a file that is already there. A
/// fixed name (`<file>.derisk-save`, as this used to be) could be planted in a
/// directory another user can write, as a symlink to one of this user's files
/// or as a file the other user owns, and the save would then write the
/// document through it.
pub(super) fn create_beside(path: &Path) -> io::Result<(PathBuf, fs::File)> {
    static SAVES: AtomicU32 = AtomicU32::new(0);
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, t!("not a file name")))?;
    let nanos = derisk_sys::time::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    for _ in 0..64 {
        let mut temporary = std::ffi::OsString::from(".");
        temporary.push(name);
        temporary.push(format!(
            ".derisk-save-{}-{}-{nanos:x}",
            derisk_sys::process::id(),
            SAVES.fetch_add(1, Ordering::Relaxed)
        ));
        let temporary = path.with_file_name(temporary);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temporary)
        {
            Ok(file) => return Ok((temporary, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        t!("no free name to save through"),
    ))
}

/// The process umask, read from /proc so it is not changed to find out.
pub(super) fn umask() -> u32 {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("Umask:"))
                .and_then(|v| u32::from_str_radix(v.trim(), 8).ok())
        })
        .unwrap_or(0o022)
}
