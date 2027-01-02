//! What a system's page says and shows of it.

use crate::Guest;
use derisk_words::t;

impl Guest {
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

    /// What the choice between an entry's systems calls it.
    #[must_use]
    pub fn edition(self) -> &'static str {
        match self {
            Self::MacOs => t!("15 for Intel"),
            Self::MacOsArm64 => t!("27 for Apple silicon"),
            _ => self.system(),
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

    /// The icon theme's name for its picture.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Android => "distributor-logo-android",
            Self::Windows => "distributor-logo-windows",
            Self::MacOs | Self::PureDarwin => "distributor-logo-mac",
            Self::Ios => "phone",
            Self::IpadOs => "tablet",
            Self::MacOsArm64 => "computer-laptop",
            Self::WatchOs => "preferences-system-time",
            Self::TvOs => "video-television",
            Self::HomeView => "user-home",
            Self::Ubuntu => "distributor-logo-ubuntu",
            Self::Fedora => "distributor-logo-fedora",
        }
    }

    /// [`Guest::icon`], or what stands for it among icons in one colour.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::MacOsArm64 => "laptop",
            Self::TvOs => "tv",
            _ => self.icon(),
        }
    }

    /// The button that shows the machine's own screen.
    #[must_use]
    pub fn screen_label(self) -> &'static str {
        match self {
            Self::Android => t!("Show phone"),
            Self::Ubuntu | Self::Fedora => t!("Open terminal"),
            _ => t!("Show screen"),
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
