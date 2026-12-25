//! The answers about the app's package: its names, its version, and what its
//! Flatpak and its web app need.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum FlatpakRuntime {
    #[default]
    Freedesktop,
    Gnome,
    Kde,
}

impl FlatpakRuntime {
    pub const ALL: [Self; 3] = [Self::Freedesktop, Self::Gnome, Self::Kde];

    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Freedesktop => "org.freedesktop.Platform",
            Self::Gnome => "org.gnome.Platform",
            Self::Kde => "org.kde.Platform",
        }
    }

    #[must_use]
    pub fn sdk(self) -> &'static str {
        match self {
            Self::Freedesktop => "org.freedesktop.Sdk",
            Self::Gnome => "org.gnome.Sdk",
            Self::Kde => "org.kde.Sdk",
        }
    }

    /// A version that exists; the user can type a newer one.
    #[must_use]
    pub fn default_version(self) -> &'static str {
        match self {
            Self::Freedesktop => "25.08",
            Self::Gnome => "49",
            Self::Kde => "6.9",
        }
    }
}

/// A web app manifest's `display`.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum PwaDisplay {
    #[default]
    Standalone,
    Fullscreen,
    MinimalUi,
    Browser,
}

impl PwaDisplay {
    pub const ALL: [Self; 4] = [
        Self::Standalone,
        Self::Fullscreen,
        Self::MinimalUi,
        Self::Browser,
    ];

    #[must_use]
    pub fn value(self) -> &'static str {
        match self {
            Self::Standalone => "standalone",
            Self::Fullscreen => "fullscreen",
            Self::MinimalUi => "minimal-ui",
            Self::Browser => "browser",
        }
    }
}

/// What the Flatpak may reach outside its sandbox.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct FlatpakReach {
    #[serde(rename = "flatpak_network")]
    pub network: bool,
    /// The person's home folder.
    #[serde(rename = "flatpak_home")]
    pub home: bool,
}

/// The devices the Flatpak may use.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct FlatpakDevices {
    #[serde(rename = "flatpak_gpu")]
    pub gpu: bool,
    #[serde(rename = "flatpak_audio")]
    pub audio: bool,
}

impl Default for FlatpakDevices {
    fn default() -> Self {
        Self {
            gpu: true,
            audio: false,
        }
    }
}

/// The manifest file a PWA build ships, beside its `index.html`.
pub const PWA_MANIFEST: &str = "manifest.webmanifest";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Metadata {
    /// The package name every format shares: cargo and the WASM component.
    pub name: String,
    pub display_name: String,
    pub summary: String,
    pub version: String,
    pub license: String,
    pub homepage: String,
    /// Where the app's source goes; empty means `~/src/<name>`.
    pub folder: String,
    pub flatpak_id: String,
    pub flatpak_runtime: FlatpakRuntime,
    pub flatpak_runtime_version: String,
    #[serde(flatten)]
    pub flatpak_reach: FlatpakReach,
    #[serde(flatten)]
    pub flatpak_devices: FlatpakDevices,
    /// The WASM app also runs in a browser as an installable web app.
    pub pwa: bool,
    /// Empty means the display name.
    pub pwa_short_name: String,
    pub pwa_start_url: String,
    pub pwa_display: PwaDisplay,
    pub pwa_theme_color: String,
    pub pwa_background_color: String,
}

impl Default for Metadata {
    fn default() -> Self {
        Self {
            name: String::new(),
            display_name: String::new(),
            summary: String::new(),
            version: "0.1.0".into(),
            license: "AGPL-3.0-or-later".into(),
            homepage: String::new(),
            folder: String::new(),
            flatpak_id: String::new(),
            flatpak_runtime: FlatpakRuntime::Freedesktop,
            flatpak_runtime_version: FlatpakRuntime::Freedesktop.default_version().into(),
            flatpak_reach: FlatpakReach::default(),
            flatpak_devices: FlatpakDevices::default(),
            pwa: true,
            pwa_short_name: String::new(),
            pwa_start_url: "/".into(),
            pwa_display: PwaDisplay::Standalone,
            pwa_theme_color: "#111827".into(),
            pwa_background_color: "#111827".into(),
        }
    }
}
