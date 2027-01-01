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
    /// The group it is listed under.
    pub group: &'static str,
}

impl Permission {
    /// The just-in-time compiler, which only LosOS's Flatpak knows
    /// ([`App::may_compile`](super::App::may_compile)).
    #[must_use]
    pub const fn jit() -> Self {
        p(
            Key::Features,
            "jit",
            mark!("Just-in-time compiler (JIT)"),
            mark!("Advanced"),
        )
    }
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
    p(
        Key::Shared,
        "network",
        mark!("Network"),
        mark!("Connections"),
    ),
    p(
        Key::Features,
        "bluetooth",
        mark!("Bluetooth"),
        mark!("Connections"),
    ),
    p(
        Key::Sockets,
        "cups",
        mark!("Printing"),
        mark!("Connections"),
    ),
    p(
        Key::Sockets,
        "ssh-auth",
        mark!("SSH agent"),
        mark!("Connections"),
    ),
    p(
        Key::Sockets,
        "pcsc",
        mark!("Smart cards"),
        mark!("Connections"),
    ),
    p(
        Key::Sockets,
        "wayland",
        mark!("Wayland display"),
        mark!("Display & sound"),
    ),
    p(
        Key::Sockets,
        "x11",
        mark!("X11 display"),
        mark!("Display & sound"),
    ),
    p(
        Key::Sockets,
        "fallback-x11",
        mark!("X11 when Wayland is missing"),
        mark!("Display & sound"),
    ),
    p(
        Key::Shared,
        "ipc",
        mark!("Shared memory with X11"),
        mark!("Display & sound"),
    ),
    p(
        Key::Sockets,
        "pulseaudio",
        mark!("Sound and microphone (PulseAudio)"),
        mark!("Display & sound"),
    ),
    p(
        Key::Devices,
        "dri",
        mark!("GPU acceleration"),
        mark!("Devices"),
    ),
    p(
        Key::Devices,
        "all",
        mark!("All devices (cameras, controllers, USB)"),
        mark!("Devices"),
    ),
    p(
        Key::Filesystems,
        "host",
        mark!("All files on the computer"),
        mark!("Files"),
    ),
    p(
        Key::Filesystems,
        "home",
        mark!("Home folder"),
        mark!("Files"),
    ),
    p(
        Key::Filesystems,
        "xdg-download",
        mark!("Downloads"),
        mark!("Files"),
    ),
    p(
        Key::Filesystems,
        "xdg-documents",
        mark!("Documents"),
        mark!("Files"),
    ),
    p(
        Key::Filesystems,
        "xdg-pictures",
        mark!("Pictures"),
        mark!("Files"),
    ),
    p(
        Key::Filesystems,
        "xdg-videos",
        mark!("Videos"),
        mark!("Files"),
    ),
    p(
        Key::Filesystems,
        "xdg-music",
        mark!("Music"),
        mark!("Files"),
    ),
    p(
        Key::Sockets,
        "session-bus",
        mark!("Full session bus (escapes portals)"),
        mark!("Advanced"),
    ),
];
