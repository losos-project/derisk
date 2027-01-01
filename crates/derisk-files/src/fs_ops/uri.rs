//! Paths as they are written in the trash's records and in bookmarks.

use std::{
    fmt::Write as _,
    path::{Path, PathBuf},
};

/// A path with `%` and two digits for each byte that is no plain character.
#[derive(Clone, Copy, Debug)]
pub struct Percent;

impl Percent {
    /// Writes `path` so.
    #[must_use]
    pub fn encode(path: &Path) -> String {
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

    /// The path that `text` is of, if it is one.
    #[must_use]
    pub fn decode(text: &str) -> Option<PathBuf> {
        let mut bytes = Vec::with_capacity(text.len());
        let mut rest = text.as_bytes();
        while let Some((&byte, after)) = rest.split_first() {
            if byte == b'%' {
                let digits = str::from_utf8(after.get(..2)?).ok()?;
                bytes.push(u8::from_str_radix(digits, 16).ok()?);
                rest = &after[2..];
            } else {
                bytes.push(byte);
                rest = after;
            }
        }
        // A path need not be text on Unix.
        #[cfg(unix)]
        let path = <std::ffi::OsString as std::os::unix::ffi::OsStringExt>::from_vec(bytes);
        #[cfg(not(unix))]
        let path = String::from_utf8(bytes).ok()?;
        Some(path.into())
    }
}
