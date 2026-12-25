//! The static permissions the Privacy page has a switch for.

use super::Key;

/// A switchable static permission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Permission {
    /// Which `[Context]` key.
    pub key: Key,
    /// The value under it.
    pub value: &'static str,
    /// What it means, for the Settings app.
    pub label: &'static str,
    /// The group it is listed under.
    pub group: &'static str,
}

const fn p(key: Key, value: &'static str, label: &'static str, group: &'static str) -> Permission {
    Permission {
        key,
        value,
        label,
        group,
    }
}

/// The static permissions the Privacy page lists for every app.
pub const PERMISSIONS: [Permission; 20] = [
    p(Key::Shared, "network", "Network", "Connections"),
    p(Key::Features, "bluetooth", "Bluetooth", "Connections"),
    p(Key::Sockets, "cups", "Printing", "Connections"),
    p(Key::Sockets, "ssh-auth", "SSH agent", "Connections"),
    p(Key::Sockets, "pcsc", "Smart cards", "Connections"),
    p(
        Key::Sockets,
        "wayland",
        "Wayland display",
        "Display & sound",
    ),
    p(Key::Sockets, "x11", "X11 display", "Display & sound"),
    p(
        Key::Sockets,
        "fallback-x11",
        "X11 when Wayland is missing",
        "Display & sound",
    ),
    p(
        Key::Shared,
        "ipc",
        "Shared memory with X11",
        "Display & sound",
    ),
    p(
        Key::Sockets,
        "pulseaudio",
        "Sound and microphone (PulseAudio)",
        "Display & sound",
    ),
    p(Key::Devices, "dri", "GPU acceleration", "Devices"),
    p(
        Key::Devices,
        "all",
        "All devices (cameras, controllers, USB)",
        "Devices",
    ),
    p(
        Key::Filesystems,
        "host",
        "All files on the computer",
        "Files",
    ),
    p(Key::Filesystems, "home", "Home folder", "Files"),
    p(Key::Filesystems, "xdg-download", "Downloads", "Files"),
    p(Key::Filesystems, "xdg-documents", "Documents", "Files"),
    p(Key::Filesystems, "xdg-pictures", "Pictures", "Files"),
    p(Key::Filesystems, "xdg-videos", "Videos", "Files"),
    p(Key::Filesystems, "xdg-music", "Music", "Files"),
    p(
        Key::Sockets,
        "session-bus",
        "Full session bus (escapes portals)",
        "Advanced",
    ),
];
