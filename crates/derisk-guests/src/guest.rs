//! The systems, and what each is called.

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

    /// The app's ID.
    #[must_use]
    pub const fn app_id(self) -> &'static str {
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

    /// Its name, which is also its app's.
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

    /// The system whose app `program` opens.
    #[must_use]
    pub fn opened_by(program: &str) -> Option<Self> {
        let name = program.rsplit('/').next();
        let guests = [
            Self::Android,
            Self::Windows,
            Self::MacOs,
            Self::Ubuntu,
            Self::Fedora,
        ];
        guests
            .into_iter()
            .find(|guest| name == Some(guest.command()))
    }

    /// What the page's header calls it.
    #[must_use]
    pub const fn device(self) -> &'static str {
        match self {
            Self::Android => "Pixel 10 Pro",
            Self::Windows => "Windows 11",
            Self::MacOs => "macOS 15",
            Self::PureDarwin => "PureDarwin",
            Self::Ios => "iPhone 14",
            Self::IpadOs => "iPad mini (6th generation)",
            Self::WatchOs => "Apple Watch Series 9",
            Self::TvOs => "Apple TV 4K (3rd generation)",
            Self::HomeView => "Apple HomeView",
            Self::MacOsArm64 => "MacBook Air (M1)",
            Self::Ubuntu => "Ubuntu",
            Self::Fedora => "Fedora",
        }
    }

    /// The system in full.
    #[must_use]
    pub const fn system(self) -> &'static str {
        match self {
            Self::Android => "Android 17 with Google Play",
            Self::Windows => "Windows 11 Pro, not activated",
            Self::MacOs => "macOS 15 Sequoia",
            Self::PureDarwin => "PureDarwin, built from Apple's open-source Darwin",
            Self::Ios => "iOS 27.2.1",
            Self::IpadOs => "iPadOS 27.2.1",
            Self::WatchOs => "watchOS 27.2",
            Self::TvOs => "tvOS 27.3",
            Self::HomeView => "HomeView Software 27.3",
            Self::MacOsArm64 => "macOS 27.2.1",
            Self::Ubuntu => "Ubuntu 26.04 LTS",
            Self::Fedora => "Fedora Linux",
        }
    }

    /// The machine in a sentence: "The Pixel is running".
    #[must_use]
    pub const fn machine(self) -> &'static str {
        match self {
            Self::Android => "The Pixel",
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

    /// The button that shows the machine's own screen.
    #[must_use]
    pub const fn screen_label(self) -> &'static str {
        match self {
            Self::Android => "Show phone",
            Self::Ubuntu | Self::Fedora => "Open terminal",
            _ => "Show screen",
        }
    }

    /// Whether its own installer shows on its screen, and its screen before
    /// it has started.
    #[must_use]
    pub const fn shows_while_starting(self) -> bool {
        matches!(self, Self::Windows | Self::MacOs | Self::PureDarwin)
    }

    /// Whether each of its apps opens in a window of its own.
    #[must_use]
    pub const fn has_windows(self) -> bool {
        !matches!(
            self,
            Self::Ios
                | Self::IpadOs
                | Self::WatchOs
                | Self::TvOs
                | Self::HomeView
                | Self::MacOsArm64
        )
    }
}
