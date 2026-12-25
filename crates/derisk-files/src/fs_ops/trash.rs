//! The freedesktop.org trash.

use std::{
    fmt::Write as _,
    io,
    path::{Path, PathBuf},
};

use derisk_sys::{fs, unix::PermissionsExt};

use super::{move_path, timestamp};

/// The user's trash, following the freedesktop.org Trash specification
/// (home trash only).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Trash {
    root: PathBuf,
}

impl Trash {
    /// `$XDG_DATA_HOME/Trash`, falling back to `~/.local/share/Trash`.
    pub fn home() -> Option<Self> {
        let data = derisk_sys::env::var_os("XDG_DATA_HOME")
            .filter(|dir| Path::new(dir).is_absolute())
            .map(PathBuf::from)
            .or_else(|| {
                derisk_sys::env::var_os("HOME").map(|home| Path::new(&home).join(".local/share"))
            })?;
        Some(Self::at(data.join("Trash")))
    }

    /// A trash rooted at `root`, which holds `files` and `info`.
    #[must_use]
    pub fn at(root: PathBuf) -> Self {
        Self { root }
    }

    /// Where trashed files live; browse this to see the trash.
    #[must_use]
    pub fn files_dir(&self) -> PathBuf {
        self.root.join("files")
    }

    fn info_dir(&self) -> PathBuf {
        self.root.join("info")
    }

    /// Moves `path` to the trash and records where it came from. Returns its
    /// new location.
    ///
    /// # Errors
    /// When it is `/`, is in the trash already, or cannot be moved.
    pub fn put(&self, path: &Path) -> io::Result<PathBuf> {
        let original = derisk_sys::path::absolute(path)?;
        let name = original
            .file_name()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "cannot trash `/`"))?;
        if original.starts_with(&self.root) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "already in the trash",
            ));
        }
        let (files, info) = (self.files_dir(), self.info_dir());
        // Owner-only, as the Trash specification asks: a trashed file has left
        // whatever private folder kept it from other users, and its
        // .trashinfo says where it came from.
        for dir in [&self.root, &files, &info] {
            derisk_sys::unix::DirBuilderExt::mode(fs::DirBuilder::new().recursive(true), 0o700)
                .create(dir)?;
            // `mode` only applies to directories made just now; tighten
            // trash trees an earlier version created world-readable.
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
        }
        // Reserve the info file first with create_new, as the spec requires,
        // so two trashers cannot pick the same name.
        let mut n = 0u32;
        let (target, info_path) = loop {
            let mut candidate = name.to_owned();
            if n > 0 {
                candidate.push(format!(".{n}"));
            }
            let mut info_name = candidate.clone();
            info_name.push(".trashinfo");
            let info_path = info.join(info_name);
            let target = files.join(&candidate);
            if fs::symlink_metadata(&target).is_err() {
                match derisk_sys::unix::OpenOptionsExt::mode(
                    fs::OpenOptions::new().write(true).create_new(true),
                    0o600,
                )
                .open(&info_path)
                {
                    Ok(_) => break (target, info_path),
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(error),
                }
            }
            n = n
                .checked_add(1)
                .ok_or_else(|| io::Error::other("trash names exhausted"))?;
        };
        let record = format!(
            "[Trash Info]\nPath={}\nDeletionDate={}\n",
            percent_encode(&original),
            timestamp(derisk_sys::time::now()),
        );
        let result = fs::write(&info_path, record).and_then(|()| move_path(&original, &target));
        if result.is_err() {
            let _ = fs::remove_file(&info_path);
        }
        result.map(|()| target)
    }
}

fn percent_encode(path: &Path) -> String {
    let mut out = String::new();
    for &byte in path.as_os_str().as_encoded_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-_.~".contains(&byte) {
            out.push(byte as char);
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}
