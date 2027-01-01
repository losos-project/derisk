//! The core apps this crate draws, as an enum instead of ID strings.

mod window;

use derisk_words::t;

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
    /// Compatibility, the apps of other systems.
    Compatibility,
    /// The Store.
    Store,
    /// The Image Viewer.
    Viewer,
}

impl Program {
    /// Every program, in the order they are listed.
    #[must_use]
    pub const fn all() -> [Self; 9] {
        [
            Self::Calculator,
            Self::Editor,
            Self::Monitor,
            Self::Files,
            Self::Settings,
            Self::Machines,
            Self::Compatibility,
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
            Self::Compatibility => derisk_guests::APP_ID,
            Self::Store => "org.derisk.store",
            Self::Viewer => derisk_viewer::APP_ID,
        }
    }

    /// The window's title.
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Self::Calculator => t!("Calculator"),
            Self::Editor => t!("Text Editor"),
            Self::Monitor => t!("System Monitor"),
            Self::Files => t!("Files"),
            Self::Settings => t!("Settings"),
            Self::Machines => t!("Machines"),
            Self::Compatibility => t!("Compatibility"),
            Self::Store => t!("Store"),
            Self::Viewer => t!("Image Viewer"),
        }
    }

    /// Whether the browser demo shows this program: the Store installs
    /// Flatpaks, and Machines and Compatibility drive the machine's own
    /// tools, which a page has none of, and its home holds no
    /// pictures to view.
    #[must_use]
    pub const fn in_browser(self) -> bool {
        !matches!(
            self,
            Self::Store | Self::Machines | Self::Compatibility | Self::Viewer
        )
    }

    /// Whether the program takes a file or folder on its command line;
    /// Settings takes calendars, and links to them too.
    #[must_use]
    pub const fn opens_files(self) -> bool {
        matches!(
            self,
            Self::Editor | Self::Files | Self::Settings | Self::Store | Self::Viewer
        )
    }

    /// Every ID, comma separated, for messages.
    #[must_use]
    pub fn list() -> String {
        Self::all().map(Self::id).join(", ")
    }
}

#[cfg(test)]
mod tests;
