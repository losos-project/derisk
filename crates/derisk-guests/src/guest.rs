//! The systems, and what each is called.

/// A system whose apps open here as windows of their own.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Guest {
    /// Android, on a virtual Pixel.
    Android,
    /// Windows, in a virtual PC.
    Windows,
    /// macOS, in a virtual Mac.
    MacOs,
}

impl Guest {
    /// The app's ID.
    #[must_use]
    pub const fn app_id(self) -> &'static str {
        match self {
            Self::Android => "org.derisk.android",
            Self::Windows => "org.derisk.windows",
            Self::MacOs => "org.derisk.macos",
        }
    }

    /// Its name, which is also its app's.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Android => "Android",
            Self::Windows => "Windows",
            Self::MacOs => "macOS",
        }
    }

    /// The program the OS ships that does everything the app asks for.
    #[must_use]
    pub const fn command(self) -> &'static str {
        match self {
            Self::Android => "android-app-support",
            Self::Windows => "windows-app-support",
            Self::MacOs => "macos-app-support",
        }
    }

    /// What the page's header calls it.
    #[must_use]
    pub const fn device(self) -> &'static str {
        match self {
            Self::Android => "Pixel 10 Pro",
            Self::Windows => "Windows 11",
            Self::MacOs => "macOS 15",
        }
    }

    /// The system in full.
    #[must_use]
    pub const fn system(self) -> &'static str {
        match self {
            Self::Android => "Android 17 with Google Play",
            Self::Windows => "Windows 11 Pro, not activated",
            Self::MacOs => "macOS 15 Sequoia",
        }
    }

    /// The machine in a sentence: "The Pixel is running".
    #[must_use]
    pub const fn machine(self) -> &'static str {
        match self {
            Self::Android => "The Pixel",
            Self::Windows => "Windows",
            Self::MacOs => "macOS",
        }
    }

    /// The button that shows the machine's own screen.
    #[must_use]
    pub const fn screen_label(self) -> &'static str {
        match self {
            Self::Android => "Show phone",
            Self::Windows | Self::MacOs => "Show screen",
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
        }
    }
}
