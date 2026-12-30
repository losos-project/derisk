//! What an app says of its system.

use crate::Guest;

impl Guest {
    /// What the first setup does, under its progress.
    #[must_use]
    pub const fn setup_note(self) -> &'static str {
        match self {
            Self::Android => {
                "Android is downloaded from Google the first time, about 3 GB, and the Pixel \
                 then starts for the first time. It carries on while this window is closed, and \
                 a notification says when it is ready."
            }
            Self::Windows => {
                "Windows is downloaded from Microsoft the first time, about 8.5 GB, and then \
                 installs itself, which takes most of an hour. It carries on while this window \
                 is closed, and a notification says when it is ready."
            }
            Self::MacOs => {
                "macOS is downloaded from Apple the first time. Its own screen then asks you to \
                 install it and set it up. The download carries on while this window is closed."
            }
            Self::PureDarwin => {
                "PureDarwin is downloaded from its makers the first time, about 660 MB. It \
                 carries on while this window is closed, and its apps are in the app grid when \
                 it is ready."
            }
            Self::Ios => {
                "iOS is downloaded from Apple the first time, about 11 GB, and then unpacked. It \
                 carries on while this window is closed, and a notification says when it is \
                 ready."
            }
            Self::IpadOs => {
                "iPadOS is downloaded from Apple the first time, about 11 GB, and then unpacked. \
                 It carries on while this window is closed, and a notification says when it is \
                 ready."
            }
            Self::WatchOs => {
                "watchOS is downloaded from Apple the first time, about 5 GB, and then unpacked. \
                 It carries on while this window is closed, and a notification says when it is \
                 ready."
            }
            Self::TvOs => {
                "tvOS is downloaded from Apple the first time, about 5 GB, and then unpacked. It \
                 carries on while this window is closed, and a notification says when it is \
                 ready."
            }
            Self::HomeView => {
                "HomeView is downloaded from Apple the first time, about 7 GB, and then \
                 unpacked. It carries on while this window is closed, and a notification says \
                 when it is ready."
            }
            Self::MacOsArm64 => {
                "macOS 27 is downloaded from Apple the first time, about 14 GB, and then \
                 unpacked. It needs 65 GB of free space, carries on while this window is closed, \
                 and a notification says when it is ready."
            }
            Self::Ubuntu => {
                "Ubuntu is downloaded from its makers the first time, about 1 GB, and then \
                 installs what its apps need. It carries on while this window is closed, and a \
                 notification says when it is ready."
            }
            Self::Fedora => {
                "Fedora is downloaded from its makers the first time, about 1 GB, and then \
                 installs what its apps need. It carries on while this window is closed, and a \
                 notification says when it is ready."
            }
        }
    }

    /// Where its apps come from once it is set up, while it has none.
    #[must_use]
    pub const fn no_apps_note(self) -> &'static str {
        match self {
            Self::Android => {
                "Apps you install from Google Play, or by opening an APK in Files, show up here \
                 and in the app grid."
            }
            Self::Windows | Self::MacOs | Self::PureDarwin => {
                "Its apps show up here and in the app grid once it has started."
            }
            Self::Ios
            | Self::IpadOs
            | Self::WatchOs
            | Self::TvOs
            | Self::HomeView
            | Self::MacOsArm64 => "Its apps open on its own screen, not in windows of their own.",
            Self::Ubuntu => {
                "Apps you install with apt in its terminal, or by opening a .deb in Files, show \
                 up here and in the app grid."
            }
            Self::Fedora => {
                "Apps you install with dnf in its terminal, or by opening an .rpm in Files, show \
                 up here and in the app grid."
            }
        }
    }

    /// The last words on the page: what the machine is to this computer.
    #[must_use]
    pub const fn about(self) -> &'static str {
        match self {
            Self::Android => {
                "Each app opens in a window of its own. Android runs in a virtual Pixel of \
                 yours: its apps see its files, not this computer's."
            }
            Self::Windows => {
                "Each app opens in a window of its own. Windows runs in a virtual PC of yours, \
                 which sees your home folder as a network drive."
            }
            Self::MacOs => {
                "Each app opens in a window of its own. macOS runs in a virtual Mac of yours: \
                 its apps see its files, not this computer's."
            }
            Self::PureDarwin => {
                "Each app opens in a window of its own. PureDarwin is a free system that opens \
                 some Mac apps, and its makers call it experimental."
            }
            Self::TvOs => {
                "Your keyboard is its remote: the arrows, Enter to select, Escape to go back and \
                 Home for the TV button. Closing its screen leaves it running."
            }
            Self::MacOsArm64 => {
                "The Super key is Command. Its login window asks for the password, which is \
                 darwin until you change it. Closing its screen leaves it running."
            }
            Self::Ios | Self::IpadOs | Self::WatchOs | Self::HomeView => {
                "It runs without a virtual machine. Its apps see its files, not this computer's. \
                 Closing its screen leaves it running."
            }
            Self::Ubuntu | Self::Fedora => {
                "Each app opens in a window of its own. The system runs in a virtual PC of yours: \
                 its apps see its files, not this computer's."
            }
        }
    }
}
