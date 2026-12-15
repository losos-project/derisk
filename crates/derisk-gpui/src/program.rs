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
    /// The Machines app.
    Machines,
    /// The Android app.
    Android,
}

impl Program {
    /// Every program, in the order they are listed.
    #[must_use]
    pub const fn all() -> [Self; 6] {
        [
            Self::Calculator,
            Self::Editor,
            Self::Monitor,
            Self::Files,
            Self::Machines,
            Self::Android,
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
            Self::Machines => "org.derisk.machines",
            Self::Android => "org.derisk.android",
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
            Self::Machines => "Machines",
            Self::Android => "Android",
        }
    }

    /// The window's size when it opens, in pixels.
    #[must_use]
    pub const fn size(self) -> (f32, f32) {
        match self {
            Self::Calculator => (640.0, 480.0),
            Self::Editor => (900.0, 640.0),
            Self::Monitor | Self::Files | Self::Machines | Self::Android => (960.0, 640.0),
        }
    }

    /// Whether the program takes a file or folder on its command line.
    #[must_use]
    pub const fn opens_files(self) -> bool {
        matches!(self, Self::Editor | Self::Files)
    }

    /// The program's desktop action that is another page of it rather than
    /// another window (`--action apps`), if `action` is one.
    #[must_use]
    pub fn has_action(self, action: &str) -> bool {
        matches!((self, action), (Self::Android, "apps"))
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
        assert!(Program::Android.has_action("apps") && !Program::Machines.has_action("apps"));
    }
}
