//! The core apps this crate draws, as an enum instead of ID strings.

/// A derisk core app drawn by `derisk-gpui`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Program {
    /// The Calculator.
    Calculator,
    /// The Text Editor.
    Editor,
    /// The System Monitor.
    Monitor,
    /// Files.
    Files,
    /// Settings.
    Settings,
    /// The Machines app.
    Machines,
    /// The Android app.
    Android,
    /// The Windows app.
    Windows,
    /// The macOS app.
    MacOs,
    /// The iOS app.
    Ios,
    /// The iPadOS app.
    IpadOs,
    /// The watchOS app.
    WatchOs,
    /// The tvOS app.
    TvOs,
    /// The `HomeView` app.
    HomeView,
    /// The app of macOS for Apple silicon.
    MacOsArm64,
    /// The Ubuntu app.
    Ubuntu,
    /// The Fedora app.
    Fedora,
    /// The Store.
    Store,
    /// The Image Viewer.
    Viewer,
}

impl Program {
    /// Every program, in the order they are listed.
    #[must_use]
    pub const fn all() -> [Self; 19] {
        [
            Self::Calculator,
            Self::Editor,
            Self::Monitor,
            Self::Files,
            Self::Settings,
            Self::Machines,
            Self::Android,
            Self::Windows,
            Self::MacOs,
            Self::Ios,
            Self::IpadOs,
            Self::WatchOs,
            Self::TvOs,
            Self::HomeView,
            Self::MacOsArm64,
            Self::Ubuntu,
            Self::Fedora,
            Self::Store,
            Self::Viewer,
        ]
    }

    /// The program with this app ID, if this crate draws it.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::all().into_iter().find(|program| program.id() == id)
    }

    /// The reverse-DNS app ID the compositor matches windows by.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Calculator => "org.derisk.calculator",
            Self::Editor => "org.derisk.editor",
            Self::Monitor => "org.derisk.monitor",
            Self::Files => "org.derisk.files",
            Self::Settings => "org.derisk.settings",
            Self::Machines => "org.derisk.machines",
            Self::Android => "org.derisk.android",
            Self::Windows => "org.derisk.windows",
            Self::MacOs => "org.derisk.macos",
            Self::Ios => "org.derisk.ios",
            Self::IpadOs => "org.derisk.ipados",
            Self::WatchOs => "org.derisk.watchos",
            Self::TvOs => "org.derisk.tvos",
            Self::HomeView => "org.derisk.homeview",
            Self::MacOsArm64 => "org.derisk.macos-arm64",
            Self::Ubuntu => "org.derisk.ubuntu",
            Self::Fedora => "org.derisk.fedora",
            Self::Store => "org.derisk.store",
            Self::Viewer => derisk_viewer::APP_ID,
        }
    }

    /// The window's title.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Calculator => "Calculator",
            Self::Editor => "Text Editor",
            Self::Monitor => "System Monitor",
            Self::Files => "Files",
            Self::Settings => "Settings",
            Self::Machines => "Machines",
            Self::Android => "Android",
            Self::Windows => "Windows",
            Self::MacOs => "macOS",
            Self::Ios => "iOS",
            Self::IpadOs => "iPadOS",
            Self::WatchOs => "watchOS",
            Self::TvOs => "tvOS",
            Self::HomeView => "HomeView",
            Self::MacOsArm64 => "macOS 27",
            Self::Ubuntu => "Ubuntu",
            Self::Fedora => "Fedora",
            Self::Store => "Store",
            Self::Viewer => "Image Viewer",
        }
    }

    /// The window's size when it opens, in pixels.
    #[must_use]
    pub const fn size(self) -> (f32, f32) {
        match self {
            Self::Calculator => (640.0, 480.0),
            Self::Editor => (900.0, 640.0),
            Self::Monitor
            | Self::Files
            | Self::Settings
            | Self::Machines
            | Self::Android
            | Self::Windows
            | Self::MacOs
            | Self::Ios
            | Self::IpadOs
            | Self::WatchOs
            | Self::TvOs
            | Self::HomeView
            | Self::MacOsArm64
            | Self::Ubuntu
            | Self::Fedora => (960.0, 640.0),
            Self::Store | Self::Viewer => (1000.0, 680.0),
        }
    }

    /// Whether the browser demo shows this program: the Store installs
    /// Flatpaks, and Machines and the other systems' apps drive the
    /// machine's own tools, which a page has none of, and its home holds no
    /// pictures to view.
    #[must_use]
    pub const fn in_browser(self) -> bool {
        !matches!(
            self,
            Self::Store
                | Self::Machines
                | Self::Android
                | Self::Windows
                | Self::MacOs
                | Self::Ios
                | Self::IpadOs
                | Self::WatchOs
                | Self::TvOs
                | Self::HomeView
                | Self::MacOsArm64
                | Self::Ubuntu
                | Self::Fedora
                | Self::Viewer
        )
    }

    /// Whether the program takes a file or folder on its command line.
    #[must_use]
    pub const fn opens_files(self) -> bool {
        matches!(
            self,
            Self::Editor | Self::Files | Self::Store | Self::Viewer
        )
    }

    /// Every ID, comma separated, for messages.
    #[must_use]
    pub fn list() -> String {
        Self::all().map(Self::id).join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::Program;

    #[test]
    fn ids_round_trip() {
        for program in Program::all() {
            assert_eq!(Program::from_id(program.id()), Some(program));
        }
        assert_eq!(Program::from_id("org.derisk.nothing"), None);
        assert!(Program::Editor.opens_files() && !Program::Monitor.opens_files());
        assert!(Program::Store.opens_files() && Program::Viewer.opens_files());
    }
}
