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
    /// The Store.
    Store,
}

impl Program {
    /// Every program, in the order they are listed.
    #[must_use]
    pub const fn all() -> [Self; 8] {
        [
            Self::Calculator,
            Self::Editor,
            Self::Monitor,
            Self::Files,
            Self::Settings,
            Self::Machines,
            Self::Android,
            Self::Store,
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
            Self::Store => "org.derisk.store",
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
            Self::Store => "Store",
        }
    }

    /// The window's size when it opens, in pixels.
    #[must_use]
    pub const fn size(self) -> (f32, f32) {
        match self {
            Self::Calculator => (640.0, 480.0),
            Self::Editor => (900.0, 640.0),
            Self::Monitor | Self::Files | Self::Settings | Self::Machines | Self::Android => {
                (960.0, 640.0)
            }
            Self::Store => (1000.0, 680.0),
        }
    }

    /// Whether the browser demo shows this program: the Store installs
    /// Flatpaks, and Machines and Android drive the machine's own tools,
    /// which a page has none of.
    #[must_use]
    pub const fn in_browser(self) -> bool {
        !matches!(self, Self::Store | Self::Machines | Self::Android)
    }

    /// Whether the program takes a file or folder on its command line.
    #[must_use]
    pub const fn opens_files(self) -> bool {
        matches!(self, Self::Editor | Self::Files | Self::Store)
    }

    /// Whether the program takes the name of one of its desktop actions on
    /// its command line, to open on the page it names.
    #[must_use]
    pub const fn takes_action(self) -> bool {
        matches!(self, Self::Settings | Self::Android | Self::Store)
    }

    /// Whether the shell opens the program as a `derisk-gpui` window. Not
    /// while a port is unfinished: the in-process app is still the whole
    /// program until then.
    #[must_use]
    pub const fn shipped(self) -> bool {
        !matches!(self, Self::Settings)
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
        assert!(Program::Settings.takes_action() && !Program::Files.takes_action());
        assert!(Program::Android.takes_action() && !Program::Machines.takes_action());
        assert!(Program::Store.opens_files() && Program::Store.takes_action());
    }
}
