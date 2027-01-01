//! What an app says of its system.

use crate::Guest;
use derisk_words::t;

impl Guest {
    /// What the first setup downloads and how long it takes, before it starts.
    #[must_use]
    pub fn setup_note(self) -> &'static str {
        match self {
            Self::Android => {
                t!(
                    "Android is downloaded from Google the first time, about 3 GB, and the Pixel \
                 then starts for the first time. It carries on while this window is closed, and \
                 a notification says when it is ready."
                )
            }
            Self::Windows => {
                t!(
                    "Windows is downloaded from Microsoft the first time, about 8.5 GB, and then \
                 installs itself, which takes most of an hour. It carries on while this window \
                 is closed, and a notification says when it is ready."
                )
            }
            Self::MacOs => {
                t!(
                    "macOS is downloaded from Apple the first time. Its own screen then asks you to \
                 install it and set it up. The download carries on while this window is closed."
                )
            }
            Self::PureDarwin => {
                t!(
                    "PureDarwin is downloaded from its makers the first time, about 660 MB. It \
                 carries on while this window is closed, and its apps are in the app grid when \
                 it is ready."
                )
            }
            Self::Ios => {
                t!(
                    "iOS is downloaded from Apple the first time, about 11 GB, and then unpacked. It \
                 carries on while this window is closed, and a notification says when it is \
                 ready."
                )
            }
            Self::IpadOs => {
                t!(
                    "iPadOS is downloaded from Apple the first time, about 11 GB, and then unpacked. \
                 It carries on while this window is closed, and a notification says when it is \
                 ready."
                )
            }
            Self::WatchOs => {
                t!(
                    "watchOS is downloaded from Apple the first time, about 5 GB, and then unpacked. \
                 It carries on while this window is closed, and a notification says when it is \
                 ready."
                )
            }
            Self::TvOs => {
                t!(
                    "tvOS is downloaded from Apple the first time, about 5 GB, and then unpacked. It \
                 carries on while this window is closed, and a notification says when it is \
                 ready."
                )
            }
            Self::HomeView => {
                t!(
                    "HomeView is downloaded from Apple the first time, about 7 GB, and then \
                 unpacked. It carries on while this window is closed, and a notification says \
                 when it is ready."
                )
            }
            Self::MacOsArm64 => {
                t!(
                    "macOS 27 is downloaded from Apple the first time, about 14 GB, and then \
                 unpacked. It needs 65 GB of free space, carries on while this window is closed, \
                 and a notification says when it is ready."
                )
            }
            Self::Ubuntu => {
                t!(
                    "Ubuntu is downloaded from its makers the first time, about 1 GB, and then \
                 installs what its apps need. It carries on while this window is closed, and a \
                 notification says when it is ready."
                )
            }
            Self::Fedora => {
                t!(
                    "Fedora is downloaded from its makers the first time, about 1 GB, and then \
                 installs what its apps need. It carries on while this window is closed, and a \
                 notification says when it is ready."
                )
            }
        }
    }

    /// Where its apps come from once it is set up, while it has none.
    #[must_use]
    pub fn no_apps_note(self) -> &'static str {
        match self {
            Self::Android => {
                t!(
                    "Apps you install from Google Play, or by opening an APK in Files, show up here \
                 and in the app grid."
                )
            }
            Self::Windows | Self::MacOs | Self::PureDarwin => {
                t!("Its apps show up here and in the app grid once it has started.")
            }
            Self::Ios
            | Self::IpadOs
            | Self::WatchOs
            | Self::TvOs
            | Self::HomeView
            | Self::MacOsArm64 => {
                t!("Its apps open on its own screen, not in windows of their own.")
            }
            Self::Ubuntu => {
                t!(
                    "Apps you install with apt in its terminal, or by opening a .deb in Files, show \
                 up here and in the app grid."
                )
            }
            Self::Fedora => {
                t!(
                    "Apps you install with dnf in its terminal, or by opening an .rpm in Files, show \
                 up here and in the app grid."
                )
            }
        }
    }

    /// What a person has to know to use its screen, where it differs from
    /// any other.
    #[must_use]
    pub fn how_to(self) -> Option<&'static str> {
        match self {
            Self::TvOs => Some(t!(
                "Your keyboard is its remote: the arrows, Enter to select, Escape to go back and \
                 Home for the TV button."
            )),
            Self::MacOsArm64 => Some(t!(
                "The Super key is Command. Its login window asks for the password, which is \
                 darwin until you change it."
            )),
            _ => None,
        }
    }
}
