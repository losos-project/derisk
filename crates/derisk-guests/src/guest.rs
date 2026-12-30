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
        }
    }

    /// The program the OS ships that does everything the app asks for.
    #[must_use]
    pub const fn command(self) -> &'static str {
        match self {
            Self::Android => "android-app-support",
            Self::Windows => "windows-app-support",
            Self::MacOs | Self::PureDarwin => "macos-app-support",
        }
    }

    /// The system whose app `program` opens.
    #[must_use]
    pub fn opened_by(program: &str) -> Option<Self> {
        let name = program.rsplit('/').next();
        let guests = [Self::Android, Self::Windows, Self::MacOs];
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
        }
    }

    /// The button that shows the machine's own screen.
    #[must_use]
    pub const fn screen_label(self) -> &'static str {
        match self {
            Self::Android => "Show phone",
            Self::Windows | Self::MacOs | Self::PureDarwin => "Show screen",
        }
    }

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
                 carries on while this window is closed, and its screen opens when it is ready."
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
            Self::Windows | Self::MacOs => {
                "Its apps show up here and in the app grid once it has started."
            }
            Self::PureDarwin => "Its apps open on its own screen, not in windows of their own.",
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
                "PureDarwin is a free system that opens some Mac apps. Its makers call it \
                 experimental. Closing its screen leaves it running."
            }
        }
    }
}
