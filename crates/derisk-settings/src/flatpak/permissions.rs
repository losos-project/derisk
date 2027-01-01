//! The static permissions the Privacy page has a switch for.

use super::Key;
use derisk_words::mark;

/// A switchable static permission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Permission {
    /// Which `[Context]` key.
    pub key: Key,
    /// The value under it.
    pub value: &'static str,
    /// What it means, for the Settings app.
    pub label: &'static str,
}

const fn p(key: Key, value: &'static str, label: &'static str) -> Permission {
    Permission { key, value, label }
}

/// The static permissions the Privacy page lists for every app. An app gets
/// every other one it asks for.
pub const PERMISSIONS: [Permission; 10] = [
    p(Key::Shared, "network", mark!("Network")),
    p(Key::Sockets, "pulseaudio", mark!("Sound and microphone")),
    p(
        Key::Devices,
        "all",
        mark!("All devices (cameras, controllers, USB)"),
    ),
    p(Key::Filesystems, "host", mark!("All files on the computer")),
    p(Key::Filesystems, "home", mark!("Home folder")),
    p(Key::Filesystems, "xdg-download", mark!("Downloads")),
    p(Key::Filesystems, "xdg-documents", mark!("Documents")),
    p(Key::Filesystems, "xdg-pictures", mark!("Pictures")),
    p(Key::Filesystems, "xdg-videos", mark!("Videos")),
    p(Key::Filesystems, "xdg-music", mark!("Music")),
];
