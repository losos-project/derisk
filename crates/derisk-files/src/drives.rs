//! The drives, memory cards and network shares mounted for the person, and
//! ejecting them.
//!
//! On LosOS each is mounted in a machine of its own and shows up under
//! `/run/media/<user>` (its docs/files-machine.md), where udisks puts them
//! on other systems.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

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
        let mut drives: Vec<Self> = mounts
            .split(|byte| *byte == b'\n')
            .filter_map(|line| {
                let mut fields = line.split(|byte| *byte == b' ');
                let source = fields.next()?;
                let path = Self::path(fields.next()?);
                let keeper = match (source, fields.next()?) {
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
                })
            })
            .collect();
        drives.sort_by(|a, b| a.path.cmp(&b.path));
        drives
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
        let [tool, args @ ..] = self.eject_argv().ok_or("this computer cannot eject it")?;
        let done = std::process::Command::new(&tool)
            .args(args)
            .stdin(std::process::Stdio::null())
            .output()
            .map_err(|e| format!("cannot run {}: {e}", tool.display()))?;
        if done.status.success() {
            return Ok(());
        }
        Err(Self::reason(&String::from_utf8_lossy(&done.stderr))
            .map_or_else(|| format!("{} failed", tool.display()), str::to_owned))
    }

    /// The first line of `stderr` that says something, such as "STICK is in
    /// use", without the marks of an error report ("Error:   × ...").
    fn reason(stderr: &str) -> Option<&str> {
        stderr
            .lines()
            .map(|line| line.trim_start_matches("Error:").trim_start())
            .map(|line| line.strip_prefix("× ").unwrap_or(line).trim())
            .find(|line| !line.is_empty())
    }

    /// What to tell the person once it is ejected.
    pub(crate) fn farewell(&self) -> String {
        if self.keeper == Keeper::Shares {
            format!("Disconnected {}", self.name)
        } else {
            format!("You can unplug {} now", self.name)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reason_is_read_from_an_error_report() {
        assert_eq!(
            Drive::reason("Error:   × STICK is in use\n"),
            Some("STICK is in use")
        );
        assert_eq!(
            Drive::reason("\nNot allowed\nhelp: ask\n"),
            Some("Not allowed")
        );
        assert_eq!(Drive::reason("\n"), None);
    }
}
