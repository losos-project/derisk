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

#![forbid(unsafe_code)]
#![deny(missing_docs)]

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
/// App ID of Android.
pub const ANDROID: &str = derisk_android::APP_ID;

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
    pub fn desktop_id(&self) -> String {
        format!("{}.desktop", self.id)
    }

    /// Whether the app matches a case-insensitive search.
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

/// Every core app, in launcher order.
pub const APPS: [AppInfo; 8] = [
    AppInfo {
        id: FILES,
        name: "Files",
        summary: "Browse, copy, rename, and trash files",
        icon: "🗀",
        keywords: &["file manager", "folders", "browse", "trash"],
        desktop_file: include_str!("../data/org.derisk.files.desktop"),
    },
    AppInfo {
        id: SETTINGS,
        name: "Settings",
        summary: "Appearance, wallpaper, top bar, shortcuts, input, and power",
        icon: "⚙",
        keywords: &[
            "preferences",
            "theme",
            "accent",
            "keyboard",
            "power",
            "wallpaper",
            "background",
            "shortcuts",
            "privacy",
            "flatpak",
            "permissions",
            "backup",
            "users",
            "accounts",
            "administrator",
            "network",
            "bluetooth",
            "update",
            "release",
            "channel",
        ],
        desktop_file: include_str!("../data/org.derisk.settings.desktop"),
    },
    AppInfo {
        id: EDITOR,
        name: "Text Editor",
        summary: "Edit plain-text files",
        icon: "📝",
        keywords: &["notepad", "text", "code", "write"],
        desktop_file: include_str!("../data/org.derisk.editor.desktop"),
    },
    AppInfo {
        id: MONITOR,
        name: "System Monitor",
        summary: "CPU, memory, and running processes",
        icon: "📈",
        keywords: &["task manager", "processes", "cpu", "memory", "kill"],
        desktop_file: include_str!("../data/org.derisk.monitor.desktop"),
    },
    AppInfo {
        id: CALCULATOR,
        name: "Calculator",
        summary: "Arithmetic and scientific functions",
        icon: "🖩",
        keywords: &["math", "calc", "numbers"],
        desktop_file: include_str!("../data/org.derisk.calculator.desktop"),
    },
    AppInfo {
        id: MACHINES,
        name: "Machines",
        summary: "Make, start and stop the machines apps run in",
        icon: "💻",
        keywords: &[
            "virtual machine",
            "vm",
            "libvirt",
            "qube",
            "sandbox",
            "hypervisor",
        ],
        desktop_file: include_str!("../data/org.derisk.machines.desktop"),
    },
    AppInfo {
        id: STORE,
        name: "Store",
        summary: "Find, install and update apps from Flathub",
        icon: "📦",
        keywords: &[
            "app store",
            "software",
            "flathub",
            "flatpak",
            "install",
            "updates",
            "bazaar",
        ],
        desktop_file: include_str!("../data/org.derisk.store.desktop"),
    },
    AppInfo {
        id: ANDROID,
        name: "Android",
        summary: "Your own Pixel, and its apps in windows of their own",
        icon: "📱",
        keywords: &[
            "android",
            "apps",
            "pixel",
            "phone",
            "google play",
            "apk",
            "emulator",
        ],
        desktop_file: include_str!("../data/org.derisk.android.desktop"),
    },
];

/// Looks up a core app by ID (`org.derisk.files`) or desktop file ID
/// (`org.derisk.files.desktop`).
pub fn find(id: &str) -> Option<&'static AppInfo> {
    let id = id.strip_suffix(".desktop").unwrap_or(id);
    APPS.iter().find(|app| app.id == id)
}

/// Looks up a core app by any name `derisk launch` takes: what [`find`]
/// takes, the ID's last segment (`files`) or the display name (`text editor`).
pub fn named(name: &str) -> Option<&'static AppInfo> {
    let name = name.trim().to_lowercase();
    let name = name.strip_suffix(".desktop").unwrap_or(&name);
    APPS.iter().find(|app| app.is_called(name))
}
