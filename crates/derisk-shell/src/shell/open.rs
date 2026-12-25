//! What the shell may hand to `xdg-open`, and the link that opens the Agent.

use std::{fmt::Write, path::Path};

/// File types whose default handler runs the file as a program rather than
/// showing it: desktop launchers, Java archives, Windows programs (through
/// Wine), Flatpak references, AppImages and Android packages (through the
/// Android Translation Layer). Compared without case, as shared-mime-info
/// matches globs.
const LAUNCHER_EXTENSIONS: &[&str] = &[
    "desktop",
    "jar",
    "exe",
    "msi",
    "bat",
    "cmd",
    "com",
    "lnk",
    "flatpakref",
    "flatpakrepo",
    "appimage",
    "apk",
];

/// The link that opens the Agent (`derisk-agent`) on a new chat with `text`
/// typed in for the person to send.
#[must_use]
pub fn agent_url(text: &str) -> String {
    let mut url = String::from("derisk-agent:ask?prompt=");
    for byte in text.trim().bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                url.push(byte as char);
            }
            b' ' => url.push('+'),
            _ => {
                // Writing to a string cannot fail.
                let _ = write!(url, "%{byte:02X}");
            }
        }
    }
    url
}

/// Whether `url` is a web address `xdg-open` hands to a browser: `https://`
/// or `http://`, with a host, and nothing in it a shell or an argument
/// parser could read another way.
pub(super) fn is_web_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"));
    rest.is_some_and(|rest| !rest.is_empty() && !rest.starts_with('/'))
        && url.len() <= 8192
        && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Whether `path` is safe to hand to `xdg-open`: absolute, existing, and
/// neither executable nor a launcher, so opening it cannot run a program.
pub(super) fn openable(path: &Path) -> bool {
    use std::{io::Read, os::unix::fs::PermissionsExt};

    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !path.is_absolute() {
        return false;
    }
    if meta.is_dir() {
        return true;
    }
    if !meta.is_file() || meta.permissions().mode() & 0o111 != 0 {
        return false;
    }
    // A launcher is recognised by its extension in any case, and by content
    // too, because shared-mime-info sniffs a file whose name matches no glob:
    // `[Desktop Entry]` anywhere in the first 4 KiB, an ELF (AppImages are
    // ELF) or Windows `MZ` executable whatever its name, and a zip (a jar or
    // apk) only without an extension, since documents like .docx are zips too
    // and their glob decides their type first.
    let launcher = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        LAUNCHER_EXTENSIONS
            .iter()
            .any(|l| e.eq_ignore_ascii_case(l))
    });
    if launcher {
        return false;
    }
    let mut head = Vec::with_capacity(4096);
    let read = std::fs::File::open(path).and_then(|f| f.take(4096).read_to_end(&mut head));
    let program = head.starts_with(b"\x7fELF")
        || head.starts_with(b"MZ")
        || (path.extension().is_none() && head.starts_with(b"PK\x03\x04"));
    read.is_ok() && !program && !head.windows(15).any(|w| w == b"[Desktop Entry]")
}
