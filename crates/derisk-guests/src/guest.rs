//! The systems, and what each is called.

use derisk_desktop::host::Host;

use crate::{Runs, Status};

/// A system whose apps open here as windows of their own.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Guest {
    /// Android, on a virtual Pixel.
    Android,
    /// Windows, in a virtual PC.
    Windows,
    /// macOS, in a virtual Mac.
    MacOs,
    /// PureDarwin, which macOS's app runs instead on a PC that is not a Mac
    /// when the person chose so.
    PureDarwin,
    /// iOS, without a virtual machine.
    Ios,
    /// iPadOS, as iOS.
    IpadOs,
    /// watchOS, as iOS.
    WatchOs,
    /// tvOS, as iOS.
    TvOs,
    /// `HomeView`'s system, as iOS.
    HomeView,
    /// macOS for Apple silicon, as iOS.
    MacOsArm64,
    /// Ubuntu, in a virtual PC.
    Ubuntu,
    /// Fedora, as Ubuntu.
    Fedora,
}

impl Guest {
    /// The system `status` is about: macOS's program runs one of two.
    #[must_use]
    pub const fn that_runs(self, status: &Status) -> Self {
        match (self, status.system) {
            (Self::MacOs, Some(Runs::PureDarwin)) => Self::PureDarwin,
            (Self::PureDarwin, None) => Self::MacOs,
            _ => self,
        }
    }

    /// Every system with a page of its own, in the order they are listed.
    /// `PureDarwin` is on macOS's.
    pub const ALL: [Self; 11] = [
        Self::Android,
        Self::Windows,
        Self::MacOs,
        Self::MacOsArm64,
        Self::Ios,
        Self::IpadOs,
        Self::WatchOs,
        Self::TvOs,
        Self::HomeView,
        Self::Ubuntu,
        Self::Fedora,
    ];

    /// The system under whose name it is listed: macOS has one entry, where
    /// the person picks which of the two runs.
    #[must_use]
    pub const fn entry(self) -> Self {
        match self {
            Self::PureDarwin | Self::MacOsArm64 => Self::MacOs,
            guest => guest,
        }
    }

    /// The systems with a page of their own under its name.
    pub fn versions(self) -> impl Iterator<Item = Self> {
        let entry = self.entry();
        Self::ALL
            .into_iter()
            .filter(move |guest| guest.entry() == entry)
    }

    /// Its ID, which its desktop entry is named by.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Android => "org.derisk.android",
            Self::Windows => "org.derisk.windows",
            Self::MacOs | Self::PureDarwin => "org.derisk.macos",
            Self::Ios => "org.derisk.ios",
            Self::IpadOs => "org.derisk.ipados",
            Self::WatchOs => "org.derisk.watchos",
            Self::TvOs => "org.derisk.tvos",
            Self::HomeView => "org.derisk.homeview",
            Self::MacOsArm64 => "org.derisk.macos-arm64",
            Self::Ubuntu => "org.derisk.ubuntu",
            Self::Fedora => "org.derisk.fedora",
        }
    }

    /// Its name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Android => "Android",
            Self::Windows => "Windows",
            Self::MacOs => "macOS",
            Self::PureDarwin => "PureDarwin",
            Self::Ios => "iOS",
            Self::IpadOs => "iPadOS",
            Self::WatchOs => "watchOS",
            Self::TvOs => "tvOS",
            Self::HomeView => "HomeView",
            Self::MacOsArm64 => "macOS 27",
            Self::Ubuntu => "Ubuntu",
            Self::Fedora => "Fedora",
        }
    }

    /// The program the OS ships that does everything the app asks for.
    #[must_use]
    pub const fn command(self) -> &'static str {
        match self {
            Self::Android => "android-app-support",
            Self::Windows => "windows-app-support",
            Self::MacOs | Self::PureDarwin => "macos-app-support",
            Self::Ios => "ios-app-support",
            Self::IpadOs => "ipados-app-support",
            Self::WatchOs => "watchos-app-support",
            Self::TvOs => "tvos-app-support",
            Self::HomeView => "homeview-app-support",
            Self::MacOsArm64 => "macos-arm64-app-support",
            Self::Ubuntu => "ubuntu-app-support",
            Self::Fedora => "fedora-app-support",
        }
    }

    /// Whether this computer has the program that runs it.
    #[must_use]
    pub fn is_here(self) -> bool {
        Host::current().has(self.command())
    }

    /// The end of its ID, which names its page (`windows`).
    #[must_use]
    pub fn key(self) -> &'static str {
        let id = self.id();
        id.rsplit_once('.').map_or(id, |(_, key)| key)
    }

    /// The system a person or a script calls `name`: its ID, also as a
    /// desktop file's, the ID's end or its name.
    #[must_use]
    pub fn called(name: &str) -> Option<Self> {
        let name = name.trim().to_lowercase();
        let name = name.strip_suffix(".desktop").unwrap_or(&name);
        Self::ALL.into_iter().find(|guest| {
            name == guest.id() || name == guest.key() || name == guest.name().to_lowercase()
        })
    }

    /// The system whose app `program` opens.
    #[must_use]
    pub fn opened_by(program: &str) -> Option<Self> {
        let name = program.rsplit('/').next();
        Self::ALL
            .into_iter()
            .filter(|guest| guest.has_windows())
            .find(|guest| name == Some(guest.command()))
    }
}

#[cfg(test)]
mod tests {
    use super::Guest;

    #[test]
    fn a_system_answers_to_its_names_and_its_program() {
        for guest in Guest::ALL {
            let file = format!("{}.desktop", guest.id());
            for name in [guest.id(), guest.key(), guest.name(), &file] {
                assert_eq!(Guest::called(name), Some(guest), "{name}");
            }
        }
        assert_eq!(Guest::called("org.derisk.files"), None);
        let program = |path| Guest::opened_by(path);
        assert_eq!(program("/bin/ubuntu-app-support"), Some(Guest::Ubuntu));
        // Its apps have no windows, so nothing opens one.
        assert_eq!(program("ios-app-support"), None);
    }
}
