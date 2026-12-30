//! The derisk core apps in one catalog.
//!
//! Each app is drawn by `derisk-gpui` in a window of its own. This crate
//! lists them ([`APPS`]) with what a launcher shows and their `.desktop`
//! files, so the shell can find one by ID or by name ([`find`], [`named`]).
//!
//! ```
//! let editor = derisk_apps::named("text editor").unwrap();
//! assert_eq!(editor.id, derisk_apps::EDITOR);
//! ```

#![deny(missing_docs)]

mod catalog;

pub use catalog::APPS;
use derisk_guests::Guest;

/// App ID of Settings.
pub const SETTINGS: &str = "org.derisk.settings";
/// App ID of Files.
pub const FILES: &str = "org.derisk.files";
/// App ID of the Text Editor.
pub const EDITOR: &str = "org.derisk.editor";
/// App ID of the System Monitor.
pub const MONITOR: &str = "org.derisk.monitor";
/// App ID of the Calculator.
pub const CALCULATOR: &str = "org.derisk.calculator";
/// App ID of Machines.
pub const MACHINES: &str = derisk_machines::APP_ID;
/// App ID of the Store.
pub const STORE: &str = derisk_store::APP_ID;
/// App ID of the Image Viewer.
pub const VIEWER: &str = derisk_viewer::APP_ID;
/// App ID of Android.
pub const ANDROID: &str = Guest::Android.app_id();
/// App ID of Windows.
pub const WINDOWS: &str = Guest::Windows.app_id();
/// App ID of macOS.
pub const MACOS: &str = Guest::MacOs.app_id();
/// App ID of iOS.
pub const IOS: &str = Guest::Ios.app_id();
/// App ID of iPadOS.
pub const IPADOS: &str = Guest::IpadOs.app_id();
/// App ID of watchOS.
pub const WATCHOS: &str = Guest::WatchOs.app_id();
/// App ID of tvOS.
pub const TVOS: &str = Guest::TvOs.app_id();
/// App ID of `HomeView`.
pub const HOMEVIEW: &str = Guest::HomeView.app_id();
/// App ID of macOS for Apple silicon.
pub const MACOS_ARM64: &str = Guest::MacOsArm64.app_id();
/// App ID of Ubuntu.
pub const UBUNTU: &str = Guest::Ubuntu.app_id();
/// App ID of Fedora.
pub const FEDORA: &str = Guest::Fedora.app_id();

/// A catalog entry for one core app.
#[derive(Clone, Copy, Debug)]
pub struct AppInfo {
    /// Reverse-DNS app ID.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// One-line description for launchers and search.
    pub summary: &'static str,
    /// An emoji shown where the icon theme has no icon for the app.
    pub icon: &'static str,
    /// Search keywords.
    pub keywords: &'static [&'static str],
    /// The app's `.desktop` file.
    pub desktop_file: &'static str,
}

impl AppInfo {
    /// The desktop file ID (`org.derisk.files.desktop`).
    #[must_use]
    pub fn desktop_id(&self) -> String {
        format!("{}.desktop", self.id)
    }

    /// Whether the app matches a case-insensitive search.
    #[must_use]
    pub fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        query.is_empty()
            || self.name.to_lowercase().contains(&query)
            || self.summary.to_lowercase().contains(&query)
            || self.keywords.iter().any(|k| k.contains(&query))
    }

    /// Whether `name`, in lower case, is how a person or a script calls the
    /// app: its ID, the ID's last segment (`files`), or its display name with
    /// or without spaces.
    fn is_called(&self, name: &str) -> bool {
        let display = self.name.to_lowercase();
        self.id == name
            || self.id.rsplit('.').next() == Some(name)
            || display == name
            || display.replace(' ', "") == name
    }
}

/// Looks up a core app by ID (`org.derisk.files`) or desktop file ID
/// (`org.derisk.files.desktop`).
#[must_use]
pub fn find(id: &str) -> Option<&'static AppInfo> {
    let id = id.strip_suffix(".desktop").unwrap_or(id);
    APPS.iter().find(|app| app.id == id)
}

/// Looks up a core app by any name `derisk launch` takes: what [`find`]
/// takes, the ID's last segment (`files`) or the display name (`text editor`).
#[must_use]
pub fn named(name: &str) -> Option<&'static AppInfo> {
    let name = name.trim().to_lowercase();
    let name = name.strip_suffix(".desktop").unwrap_or(&name);
    APPS.iter().find(|app| app.is_called(name))
}
