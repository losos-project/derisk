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
    pub const ALL: [Self; 21] = [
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

    /// The line under the page's title, saying what it holds.
    #[must_use]
    pub fn description(self) -> &'static str {
        match self {
            Self::Appearance => t!("Theme, accent colour, text size, blur and motion."),
            Self::Wallpaper => t!("What the desktop and the lock screen show behind windows."),
            Self::TopBar => t!("Where the top bar sits and what it shows."),
            Self::Calendars => t!("The calendars that open from the clock."),
            Self::Desktop => t!("How windows are laid out, and on which workspaces."),
            Self::Assistant => {
                t!("The language model behind the assistant, and Enhanced Assistance.")
            }
            Self::Input => t!("Scrolling, the touchpad and key repeat."),
            Self::Shortcuts => t!("Keys for the desktop's actions, single or in sequence."),
            Self::Network => t!("Wired ports and Wi-Fi networks."),
            Self::Bluetooth => t!("The adapter and the devices paired with it."),
            Self::Printers => t!("The printers, how they print, and what waits for them."),
            Self::Privacy => {
                t!("What apps may reach, what is remembered, and the privacy display.")
            }
            Self::SignIn => t!("Your password and the other ways you can sign in."),
            Self::Users => t!("Everyone who can log in to this computer, and who administers it."),
            Self::Notifications => t!("Banners, sounds and what the lock screen shows."),
            Self::Power => t!("When the screen dims and locks, and when the computer sleeps."),
            Self::Graphics => t!("The apps that draw with it."),
            Self::Backups => t!("Copies of your files and repositories on a LosOS box."),
            Self::DefaultApps => t!("The browser and search engine the desktop opens."),
            Self::System => {
                t!(
                    "Where updates come from, the security report, Secure Boot and resetting this computer."
                )
            }
            Self::About => t!("This version of Settings and where it keeps them."),
        }
    }
}
