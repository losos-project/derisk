//! The drives, memory cards and network shares mounted for the person, and
//! ejecting them.
//!
//! On LosOS each is mounted in a machine of its own and shows up under
//! `/run/media/<user>` (its docs/files-machine.md), where udisks puts them
//! on other systems.

use derisk_words::t;
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

use crate::tool::Tool;

/// Who mounted a drive, and so who lets go of it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Keeper {
    /// LosOS's files machine.
    Files,
    /// LosOS's network shares machine.
    Shares,
    /// Something else, which Files does not ask.
    Other,
}

/// A drive, memory card or network share.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Drive {
    /// Its label.
    pub name: String,
    /// The folder it is mounted at.
    pub path: PathBuf,
    keeper: Keeper,
    share: bool,
}

impl Drive {
    /// What is mounted for the person now, by name.
    #[must_use]
    pub fn mounted() -> Vec<Self> {
        let Some(user) = derisk_sys::env::var_os("USER").filter(|user| !user.is_empty()) else {
            return Vec::new();
        };
        let mounts = derisk_sys::fs::read("/proc/self/mounts").unwrap_or_default();
        Self::listed(&mounts, &Path::new("/run/media").join(user))
    }

    /// The mounts right under `media` in `mounts`, which is laid out like
    /// `/proc/self/mounts`. The drives themselves are not touched, so one
    /// that does not answer holds nothing up.
    #[must_use]
    pub fn listed(mounts: &[u8], media: &Path) -> Vec<Self> {
        let mut lines = mounts.split(|byte| *byte == b'\n');
        let is_shared = lines.any(|line| {
            let mut fields = line.split(|byte| *byte == b' ');
            fields.nth(1).is_some_and(|path| Self::path(path) == media)
        });
        let mut drives: Vec<Self> = mounts
            .split(|byte| *byte == b'\n')
            .filter_map(|line| {
                let mut fields = line.split(|byte| *byte == b' ');
                let source = fields.next()?;
                let path = Self::path(fields.next()?);
                let filesystem = fields.next()?;
                let keeper = match (source, filesystem) {
                    (b"sys-files", b"fuse.losos-files") => Keeper::Files,
                    (b"sys-shares", b"fuse.losos-files") => Keeper::Shares,
                    _ => Keeper::Other,
                };
                (path.parent() == Some(media)).then(|| Self {
                    name: path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                    path,
                    keeper,
                    share: keeper == Keeper::Shares || Self::is_remote(filesystem),
                })
            })
            .collect();
        if is_shared {
            drives.extend(Self::shared(media));
        }
        drives.sort_by(|a, b| a.path.cmp(&b.path));
        drives.dedup_by(|a, b| a.path == b.path);
        drives
    }

    /// The folders in `media` where all of it is another system's, as it is
    /// in LosOS's portal machine: only there are they mounts.
    fn shared(media: &Path) -> impl Iterator<Item = Self> + use<> {
        let entries = derisk_sys::fs::read_dir(media).into_iter().flatten();
        entries.flatten().map(|entry| Self {
            name: entry.file_name().to_string_lossy().into_owned(),
            path: entry.path(),
            keeper: Keeper::Other,
            share: false,
        })
    }

    /// Whether what is mounted as `filesystem` is on another computer.
    fn is_remote(filesystem: &[u8]) -> bool {
        matches!(
            filesystem,
            b"cifs" | b"smb3" | b"nfs" | b"nfs4" | b"davfs" | b"fuse.sshfs"
        )
    }

    /// Whether it is another computer's folder, and no drive of this one.
    #[must_use]
    pub const fn is_share(&self) -> bool {
        self.share
    }

    /// The symbolic icon for it.
    #[must_use]
    pub const fn icon(&self) -> &'static str {
        if self.share {
            "folder-remote"
        } else {
            "drive-removable-media"
        }
    }

    /// A path from the mount table, where a space, a tab, a newline, a
    /// backslash and `#` are written as `\\` and three octal digits.
    fn path(field: &[u8]) -> PathBuf {
        let mut bytes = Vec::with_capacity(field.len());
        let mut rest = field;
        while let Some((&byte, after)) = rest.split_first() {
            let escaped = after
                .get(..3)
                .filter(|_| byte == b'\\')
                .and_then(|digits| u8::from_str_radix(str::from_utf8(digits).ok()?, 8).ok());
            bytes.push(escaped.unwrap_or(byte));
            rest = if escaped.is_some() {
                &after[3..]
            } else {
                after
            };
        }
        PathBuf::from(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// The command that ejects it, if there is one.
    #[must_use]
    pub fn eject_argv(&self) -> Option<[OsString; 3]> {
        let tool = match self.keeper {
            Keeper::Files => "losos-files",
            Keeper::Shares => "losos-shares",
            Keeper::Other => return None,
        };
        Some([tool.into(), "eject".into(), self.path.file_name()?.into()])
    }

    /// Ejects it, or says why it could not. It waits for what is left to
    /// be written, so call it off the UI thread.
    ///
    /// # Errors
    /// When it cannot be ejected, with why.
    pub fn eject(&self) -> Result<(), String> {
        let [tool, args @ ..] = self
            .eject_argv()
            .ok_or(t!("this computer cannot eject it"))?;
        Tool(&tool).run(&args).map(drop)
    }

    /// What to tell the person once it is ejected.
    pub(crate) fn farewell(&self) -> String {
        if self.share {
            t!("Disconnected %{name}", name = self.name)
        } else {
            t!("You can unplug %{name} now", name = self.name)
        }
    }
}
