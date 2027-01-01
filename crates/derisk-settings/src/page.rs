//! The pages of the Settings app, as its sidebar lists them.

use derisk_words::t;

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
    /// The monitors, layout, gaps, workspaces, and variable refresh rate.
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
    /// The phones connected to this computer.
    Phones,
    /// The printers, how each prints, and what waits for them.
    Printers,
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
    pub const ALL: [Self; 22] = [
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
        Self::Phones,
        Self::Printers,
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
    pub fn label(self) -> &'static str {
        match self {
            Self::Appearance => t!("Appearance"),
            Self::Wallpaper => t!("Wallpaper"),
            Self::TopBar => t!("Top bar"),
            Self::Calendars => t!("Calendars"),
            Self::Shortcuts => t!("Shortcuts"),
            Self::Network => t!("Network"),
            Self::Bluetooth => t!("Bluetooth"),
            Self::Phones => t!("Phones"),
            Self::Printers => t!("Printers"),
            Self::Privacy => t!("Privacy"),
            Self::SignIn => t!("Sign-in"),
            Self::Users => t!("Users"),
            Self::Desktop => t!("Desktop"),
            Self::Assistant => t!("Assistant"),
            Self::Input => t!("Keyboard & pointer"),
            Self::Notifications => t!("Notifications"),
            Self::Power => t!("Power"),
            Self::Graphics => t!("Graphics card"),
            Self::Backups => t!("Backups"),
            Self::DefaultApps => t!("Default apps"),
            Self::System => t!("System"),
            Self::About => t!("About"),
        }
    }

    /// The symbolic icon beside the label: a name Papirus has one for.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Appearance => "preferences-color",
            Self::Wallpaper => "preferences-desktop-wallpaper",
            Self::TopBar => "top_bar",
            Self::Calendars => "office-calendar",
            Self::Desktop => "user-desktop",
            Self::Assistant => "tool-magic",
            Self::Input => "input-keyboard",
            Self::Shortcuts => "preferences-desktop-keyboard-shortcuts",
            Self::Network => "network-wireless",
            Self::Bluetooth => "bluetooth",
            Self::Phones => "phone",
            Self::Printers => "printer",
            Self::Privacy => "preferences-system-privacy",
            Self::SignIn => "dialog-password",
            Self::Users => "system-users",
            Self::Notifications => "preferences-system-notifications",
            Self::Power => "preferences-system-power",
            Self::Graphics => "freon-gpu-temperature",
            Self::Backups => "drive-multidisk",
            Self::DefaultApps => "preferences-desktop-default-applications",
            Self::System => "computer",
            Self::About => "help-about",
        }
    }
}
