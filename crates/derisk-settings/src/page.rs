//! The pages of the Settings app, as its sidebar lists them.

/// A page of the Settings app.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Page {
    /// Colors, text size, motion, blur, panel opacity, and window frames.
    #[default]
    Appearance,
    /// The desktop background: color, gradient, picture, slideshow, video.
    Wallpaper,
    /// The top bar's position and contents.
    TopBar,
    /// The iCal files and links in the top bar's calendar.
    Calendars,
    /// Layout, gaps, workspaces, profile, and variable refresh rate.
    Desktop,
    /// The palette's assistant, its language model, and Enhanced Assistance.
    Assistant,
    /// Keyboard and pointer.
    Input,
    /// Rebindable keyboard shortcuts.
    Shortcuts,
    /// Wired ports and Wi-Fi networks.
    Network,
    /// The adapter and paired devices.
    Bluetooth,
    /// Device access, history, trash, and Flatpak app permissions.
    Privacy,
    /// The password, fingerprints, verification codes and security keys.
    SignIn,
    /// Everyone with an account, and who administers the machine.
    Users,
    /// Banners and sounds.
    Notifications,
    /// Dimming, locking, suspend, low power mode, and the power mode.
    Power,
    /// Which apps draw with the graphics card.
    Graphics,
    /// Backups of the home to a LosOS box ([`derisk_system_settings::backup`]).
    Backups,
    /// The browser and search engine choice screens; listed only while the
    /// policy turns one on ([`derisk_settings_model::choice`]).
    DefaultApps,
    /// Which releases updates come from, the security report and the
    /// factory reset.
    System,
    /// Version and file location.
    About,
}

impl Page {
    /// Every page, in sidebar order.
    pub const ALL: [Self; 20] = [
        Self::Appearance,
        Self::Wallpaper,
        Self::TopBar,
        Self::Calendars,
        Self::Desktop,
        Self::Assistant,
        Self::Input,
        Self::Shortcuts,
        Self::Network,
        Self::Bluetooth,
        Self::Privacy,
        Self::SignIn,
        Self::Users,
        Self::Notifications,
        Self::Power,
        Self::Graphics,
        Self::Backups,
        Self::DefaultApps,
        Self::System,
        Self::About,
    ];

    /// The page's sidebar label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::Wallpaper => "Wallpaper",
            Self::TopBar => "Top bar",
            Self::Calendars => "Calendars",
            Self::Shortcuts => "Shortcuts",
            Self::Network => "Network",
            Self::Bluetooth => "Bluetooth",
            Self::Privacy => "Privacy",
            Self::SignIn => "Sign-in",
            Self::Users => "Users",
            Self::Desktop => "Desktop",
            Self::Assistant => "Assistant",
            Self::Input => "Keyboard & pointer",
            Self::Notifications => "Notifications",
            Self::Power => "Power",
            Self::Graphics => "Graphics card",
            Self::Backups => "Backups",
            Self::DefaultApps => "Default apps",
            Self::System => "System",
            Self::About => "About",
        }
    }

    /// The line under the page's title, saying what it holds.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Appearance => "Theme, accent colour, text size, blur and motion.",
            Self::Wallpaper => "What the desktop and the lock screen show behind windows.",
            Self::TopBar => "Where the top bar sits and what it shows.",
            Self::Calendars => "The calendars that open from the clock.",
            Self::Desktop => "How windows are laid out, and on which workspaces.",
            Self::Assistant => "The language model behind Ask derisk, and Enhanced Assistance.",
            Self::Input => "Scrolling, the touchpad and key repeat.",
            Self::Shortcuts => "Keys for the desktop's actions, single or in sequence.",
            Self::Network => "Wired ports and Wi-Fi networks.",
            Self::Bluetooth => "The adapter and the devices paired with it.",
            Self::Privacy => "What apps may reach, what is remembered, and the privacy display.",
            Self::SignIn => "Your password and the other ways you can sign in.",
            Self::Users => "Everyone who can log in to this computer, and who administers it.",
            Self::Notifications => "Banners, sounds and what the lock screen shows.",
            Self::Power => "When the screen dims and locks, and when the computer sleeps.",
            Self::Graphics => "The apps that draw with it.",
            Self::Backups => "Copies of your files and repositories on a LosOS box.",
            Self::DefaultApps => "The browser and search engine the desktop opens.",
            Self::System => {
                "Where updates come from, the security report, Secure Boot and resetting this computer."
            }
            Self::About => "This version of Settings and where it keeps them.",
        }
    }
}
