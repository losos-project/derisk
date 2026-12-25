//! Local paths as `file://` URIs, and back.

use std::{
    fmt::Write,
    os::unix::ffi::OsStringExt,
    path::{Path, PathBuf},
};

/// The local path a `file://` URI names. Other schemes are refused: the
/// portal frontend only ever passes files, and fetching anything else for an
/// app is not this backend's job.
#[must_use]
pub fn path_from_uri(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    // `file://host/path` names another machine; only an empty or
    // `localhost` authority is this one.
    let path = rest.strip_prefix("localhost").unwrap_or(rest);
    if !path.starts_with('/') {
        return None;
    }
    let bytes = path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            decoded.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            decoded.push(bytes[i]);
            i += 1;
        }
    }
    let path = PathBuf::from(std::ffi::OsString::from_vec(decoded));
    // A NUL cannot be in a path, and `..` has no business in a URI the
    // frontend built from a real file.
    (!path.as_os_str().as_encoded_bytes().contains(&0)
        && !path
            .components()
            .any(|c| c == std::path::Component::ParentDir))
    .then_some(path)
}

/// A `file://` URI for `path`, escaping everything outside RFC 3986's
/// unreserved set and `/`.
#[must_use]
pub fn uri_from_path(path: &Path) -> String {
    let mut uri = String::from("file://");
    for &byte in path.as_os_str().as_encoded_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            uri.push(byte as char);
        } else {
            // Writing to a String cannot fail.
            let _ = write!(uri, "%{byte:02X}");
        }
    }
    uri
}
