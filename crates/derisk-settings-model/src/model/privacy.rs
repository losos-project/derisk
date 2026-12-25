//! Device access, history, file search and the privacy display.

use std::path::PathBuf;

/// Privacy preferences.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Privacy {
    /// What apps may ask for.
    pub devices: DeviceAccess,
    /// Keep a list of recently used files and palette picks.
    pub remember_recent: bool,
    /// Days after which trashed files are deleted for good; 0 keeps them.
    pub empty_trash_days: u16,
    /// Let the OS count this user as active, once a day. derisk only keeps
    /// the switch; the OS's ping reads `privacy.usage_ping` from this file
    /// (see [`crate::choice`]).
    pub usage_ping: bool,
    /// Black out passwords, keys, card numbers, email addresses and other
    /// secrets in every screenshot: the person's own, an app's through the
    /// portal and an agent's (derisk-redact).
    pub redact_screenshots: bool,
}

/// What apps may ask for. Off denies it to every Flatpak app.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeviceAccess {
    /// The location.
    pub location: bool,
    /// The camera.
    pub camera: bool,
    /// The microphone.
    pub microphone: bool,
}

/// File search: what derisk-index indexes for the palette. The index
/// service reads these two keys from this file itself, and Settings
/// restarts it when they change.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileSearch {
    /// Whether files are indexed at all. Off, the index is deleted and the
    /// palette finds apps, settings and commands but no files.
    pub index: bool,
    /// Folders indexed as well as home, such as a second disk's.
    pub folders: Vec<PathBuf>,
}

impl Default for FileSearch {
    fn default() -> Self {
        Self {
            index: true,
            folders: Vec::new(),
        }
    }
}

/// The privacy display: Samsung's of the same name, in software. While one
/// of its conditions holds, the camera looks for a second face, and when it
/// finds one the protected part of the screen is covered (and, at maximum
/// protection, the backlight turned down). Off unless the user turns it on.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrivacyDisplay {
    /// Whether it is on at all.
    pub enabled: bool,
    /// What is on screen while the camera looks.
    pub when: CoverWhen,
    /// While one of these apps (by app ID) has the focus.
    pub apps: Vec<String>,
    /// Also turn the backlight down while covered.
    pub maximum: bool,
}

/// What has to be on screen for the camera to look for a second face.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CoverWhen {
    /// While a password is asked for: the lock screen, a polkit dialog.
    pub passwords: bool,
    /// Over notification pop-ups alone, while one is on screen.
    pub notifications: bool,
}

impl Default for PrivacyDisplay {
    fn default() -> Self {
        Self {
            enabled: false,
            when: CoverWhen {
                passwords: true,
                notifications: true,
            },
            apps: Vec::new(),
            maximum: false,
        }
    }
}

/// Whether `id` can be an app ID in the comma-separated list: a desktop file
/// ID or Wayland app ID, never empty, with no separator in it.
pub(super) fn app_id(id: &str) -> bool {
    !id.is_empty() && !id.contains([',', '\n', '/']) && id.trim() == id
}
