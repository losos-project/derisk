//! Filesystem operations with no UI state: listing, naming, copying, and the
//! freedesktop.org trash.

mod copy;
mod format;
mod links;
mod trash;
mod uri;

pub use copy::{copy_recursive, move_path};
use derisk_words::t;
pub use format::{human_size, timestamp};
pub use links::Root;
pub use trash::Trash;
pub use uri::Percent;

use std::{
    ffi::OsStr,
    io,
    path::{Path, PathBuf},
    time::SystemTime,
};

use derisk_sys::fs;

/// What a directory entry is.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Kind {
    /// A directory, or a symbolic link to one.
    Directory,
    /// A regular file, or a symbolic link to one.
    File,
    /// A broken link or a special file such as a socket.
    Other,
}

/// One entry of a directory listing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    /// File name.
    pub name: String,
    /// Full path.
    pub path: PathBuf,
    /// What the entry is, following symbolic links.
    pub kind: Kind,
    /// Whether the entry itself is a symbolic link.
    pub symlink: bool,
    /// Size in bytes; zero for directories.
    pub size: u64,
    /// Last modification time, when known.
    pub modified: Option<SystemTime>,
}

impl Entry {
    /// Whether the name starts with a dot.
    #[must_use]
    pub fn is_hidden(&self) -> bool {
        self.name.starts_with('.')
    }

    fn read(path: PathBuf) -> io::Result<Self> {
        let link = fs::symlink_metadata(&path)?;
        let symlink = link.file_type().is_symlink();
        let target = if symlink {
            fs::metadata(Root::real(&path)).ok()
        } else {
            Some(link)
        };
        let kind = match &target {
            Some(m) if m.is_dir() => Kind::Directory,
            Some(m) if m.is_file() => Kind::File,
            _ => Kind::Other,
        };
        Ok(Self {
            name: path.file_name().map_or_else(
                || path.display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            ),
            size: match (&target, kind) {
                (Some(m), Kind::File) => m.len(),
                _ => 0,
            },
            modified: target.and_then(|m| m.modified().ok()),
            path,
            kind,
            symlink,
        })
    }
}

/// Lists a directory. Entries that vanish while listing are skipped.
///
/// # Errors
/// When `dir` or an entry of it cannot be read.
pub fn list(dir: &Path) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for item in fs::read_dir(dir)? {
        match Entry::read(item?.path()) {
            Ok(entry) => entries.push(entry),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(entries)
}

/// Checks a single file name typed by the user.
///
/// # Errors
/// When it cannot be a file name, with why.
pub fn validate_name(name: &str) -> Result<&str, &'static str> {
    if name.is_empty() {
        Err(t!("The name is empty"))
    } else if name == "." || name == ".." {
        Err(t!("`.` and `..` are reserved"))
    } else if name.contains('/') || name.contains('\0') {
        Err(t!("Names cannot contain `/`"))
    } else if name.len() > 255 {
        Err(t!("The name is too long"))
    } else {
        Ok(name)
    }
}

/// Returns `dir/name`, or `dir/name (copy)`, `dir/name (copy 2)`, ... with
/// the suffix before the extension, whichever does not exist yet.
#[must_use]
pub fn unused_path(dir: &Path, name: &OsStr) -> PathBuf {
    let candidate = dir.join(name);
    if fs::symlink_metadata(&candidate).is_err() {
        return candidate;
    }
    let path = Path::new(name);
    let (stem, extension) = match (path.file_stem(), path.extension()) {
        // `.bashrc` has no extension; keep dotfiles whole.
        (Some(stem), Some(ext)) if !stem.is_empty() => (stem, Some(ext)),
        _ => (name, None),
    };
    let mut copy = 1_u64;
    loop {
        let mut file = stem.to_owned();
        file.push(if copy == 1 {
            " (copy)".into()
        } else {
            format!(" (copy {copy})")
        });
        if let Some(ext) = extension {
            file.push(".");
            file.push(ext);
        }
        let path = dir.join(file);
        if fs::symlink_metadata(&path).is_err() {
            return path;
        }
        copy += 1;
    }
}
