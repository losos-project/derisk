//! derisk Settings: appearance, desktop, input, notification, and power
//! preferences, stored as `key = value` lines in
//! `$XDG_CONFIG_HOME/derisk/settings.conf`.
//!
//! [`Settings`] is the model the shell and other apps read; [`SettingsApp`]
//! is the app that edits it, which `derisk-gpui` draws.
//!
//! ```
//! use derisk_settings::{Accent, Settings};
//!
//! let (settings, warnings) = Settings::parse("appearance.accent = sky\nbogus = 1\n");
//! assert_eq!(settings.appearance.accent, Accent::Sky);
//! assert_eq!(warnings.len(), 1);
//! assert_eq!(Settings::parse(&settings.to_text()).0, settings);
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod access;
mod assistant;
pub mod backup;
pub mod bluetooth;
mod candidates;
pub mod choice;
#[cfg(not(target_family = "wasm"))]
pub mod encrypted_dns;
pub mod familiarity;
pub mod flatpak;
mod model;
#[cfg(not(target_family = "wasm"))]
pub mod network;
pub mod privacy;
pub mod profiles;
#[cfg(not(target_family = "wasm"))]
pub mod schizo;
mod shortcuts;
pub mod signin;
mod skydive;
pub mod stuck;
pub mod system;
mod thumbs;
mod totp;
pub mod users;

use std::{path::PathBuf, time::Duration};

pub use assistant::{AssistantPrefs, model_name, model_server_url};
pub use candidates::{IMAGE_EXTENSIONS, candidates, wallpaper_dirs};
use mcsapi_ui::{
    Context as _, DocLink, Error,
    error::miette::{MietteDiagnostic, Severity},
};
pub use model::{
    Accent, Appearance, BarPosition, ColorScheme, Defaults, DesktopPrefs, FileSearch, Fit, Input,
    Layout, LowPower, MachinePrefs, Notifications, PanelOpacity, Power, Privacy, PrivacyDisplay,
    Profile, Rgb, Settings, ThemeId, TopBar, Vrr, Wallpaper, WallpaperKind, Warning, WindowStyle,
    default_path, machine_name, web_background_url,
};
pub use shortcuts::{Chord, Group, KeyName, Keys, Resolved, Shortcut, Shortcuts};
pub use skydive::{ActionSpeed, PillPlace, SkydivePrefs};
pub use thumbs::{Thumbnail, thumbnail_rgba};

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
    /// Layout, gaps, workspaces, profile, and variable refresh rate.
    Desktop,
    /// The palette's assistant, its language model, and Skydive.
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
    /// Backups of the home to a LosOS box ([`backup`]).
    Backups,
    /// The browser and search engine choice screens; listed only while the
    /// policy turns one on ([`choice`]).
    DefaultApps,
    /// Which releases updates come from, the security report and the
    /// factory reset.
    System,
    /// Version and file location.
    About,
}

impl Page {
    /// Every page, in sidebar order.
    pub const ALL: [Self; 18] = [
        Self::Appearance,
        Self::Wallpaper,
        Self::TopBar,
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
        Self::Backups,
        Self::DefaultApps,
        Self::System,
        Self::About,
    ];

    /// The page's sidebar label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::Wallpaper => "Wallpaper",
            Self::TopBar => "Top bar",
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
            Self::Backups => "Backups",
            Self::DefaultApps => "Default apps",
            Self::System => "System",
            Self::About => "About",
        }
    }

    /// The line under the page's title, saying what it holds.
    pub const fn description(self) -> &'static str {
        match self {
            Self::Appearance => "Theme, accent colour, text size, blur and motion.",
            Self::Wallpaper => "What the desktop and the lock screen show behind windows.",
            Self::TopBar => "Where the top bar sits and what it shows.",
            Self::Desktop => "How windows are laid out, and on which workspaces.",
            Self::Assistant => "The language model behind Ask derisk, and Skydive.",
            Self::Input => "Scrolling, the touchpad and key repeat.",
            Self::Shortcuts => "Keys for the desktop's actions, single or in sequence.",
            Self::Network => "Wired ports and Wi-Fi networks.",
            Self::Bluetooth => "The adapter and the devices paired with it.",
            Self::Privacy => "What apps may reach, what is remembered, and the privacy display.",
            Self::SignIn => "Your password and the other ways you can sign in.",
            Self::Users => "Everyone who can log in to this computer, and who administers it.",
            Self::Notifications => "Banners, sounds and what the lock screen shows.",
            Self::Power => "When the screen dims and locks, and when the computer sleeps.",
            Self::Backups => "Copies of your files and repositories on a LosOS box.",
            Self::DefaultApps => "The browser and search engine the desktop opens.",
            Self::System => {
                "Where updates come from, the security report, Secure Boot and resetting this computer."
            }
            Self::About => "This version of Settings and where it keeps them.",
        }
    }
}

/// The Settings app.
#[derive(Debug)]
pub struct SettingsApp {
    path: Option<PathBuf>,
    saved: Settings,
    /// The settings being edited; saved with [`SettingsApp::save`].
    pub settings: Settings,
    /// The visible page.
    pub page: Page,
    status: Option<String>,
    error: Option<Error>,
    privacy: privacy::state::PrivacyUi,
    signin: signin::state::SigninUi,
    users: users::state::UsersUi,
    system: system::state::SystemUi,
    backup: backup::state::BackupUi,
    /// Theme IDs offered on the Appearance page, read once when opened.
    themes: Vec<String>,
    /// Which choice screens are on, read once when opened.
    policy: choice::Policy,
    /// The choice screens' lists, built when first shown.
    choice: Option<choice::ChoiceUi>,
    /// Time spent at the desktop, read when the Appearance page first shows.
    familiar: Option<Duration>,
}

/// The documentation section on `heading` of the troubleshooting page.
fn doc(heading: &'static str) -> DocLink {
    DocLink::new("troubleshooting").section(heading)
}

/// Settings edits in memory when there is nowhere to save them.
fn no_config_dir() -> Error {
    let diagnostic = MietteDiagnostic::new("Not saved: no config directory")
        .with_help("Settings saves to $XDG_CONFIG_HOME/derisk, or ~/.config/derisk without it.");
    Error::new(diagnostic).with_doc(doc("settings-could-not-be-read-or-saved"))
}

/// Restarts derisk-index so it reads the file search settings just saved.
/// The service reads them only when it starts, and a restart is cheap: it
/// walks again and keeps what it already indexed. Without a user manager,
/// as under a test, nothing restarts and nothing needs to.
fn restart_index() {
    let child = std::process::Command::new("systemctl")
        .args(["--user", "--no-block", "restart", "derisk-index.service"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    // Reaped on its own thread, so the frame never waits on systemd and no
    // zombie is left behind.
    if let Ok(mut child) = child {
        std::thread::spawn(move || child.wait());
    }
}

impl Default for SettingsApp {
    /// Opens the user's settings file from [`default_path`].
    fn default() -> Self {
        Self::open(default_path())
    }
}

impl SettingsApp {
    /// Reads Flatpak apps from `dirs` instead of the standard places.
    pub fn with_flatpak_dirs(mut self, dirs: flatpak::Dirs) -> Self {
        self.privacy = privacy::state::PrivacyUi::with_dirs(dirs);
        self
    }

    /// Looks for Flatpak apps with `find` before this computer's standard
    /// places: derisk-machines finds the machine Flatpak runs in.
    pub fn with_flatpak_finder(mut self, find: flatpak::FindInstallation) -> Self {
        self.privacy = privacy::state::PrivacyUi::with_finder(find);
        self
    }

    /// Opens the Privacy page on one Flatpak app's permissions.
    pub fn show_flatpak_app(&mut self, id: &str) {
        self.page = Page::Privacy;
        self.privacy.select(id);
    }

    /// Opens the settings file at `path`, or edits in memory when `None`.
    ///
    /// A missing file starts from defaults; an unreadable or partly invalid
    /// one is reported in the status line.
    pub fn open(path: Option<PathBuf>) -> Self {
        let (saved, error) = match path.as_deref().map(Settings::load) {
            None => (Settings::default(), Some(no_config_dir())),
            Some(Ok((settings, warnings))) if warnings.is_empty() => (settings, None),
            Some(Ok((settings, warnings))) => {
                let skipped = MietteDiagnostic::new(format!(
                    "Skipped {} invalid line(s): {}",
                    warnings.len(),
                    warnings[0]
                ))
                .with_severity(Severity::Warning)
                .with_help("Those settings keep their defaults until the lines are fixed.");
                let error = Error::new(skipped).with_doc(doc("settings-skipped-some-lines"));
                (settings, Some(error))
            }
            Some(Err(error)) => (
                Settings::default(),
                Some(
                    Error::plain(error)
                        .context("Could not read the settings file")
                        .with_doc(doc("settings-could-not-be-read-or-saved")),
                ),
            ),
        };
        Self {
            path,
            settings: saved.clone(),
            privacy: privacy::state::PrivacyUi::default(),
            signin: signin::state::SigninUi::default(),
            users: users::state::UsersUi::default(),
            system: system::state::SystemUi::default(),
            backup: backup::state::BackupUi::default(),
            saved,
            page: Page::default(),
            status: error.as_ref().map(ToString::to_string),
            error,
            themes: mcsapi_theme::Library::xdg("derisk").ids(),
            policy: choice::Policy::load(),
            choice: None,
            familiar: None,
        }
    }

    /// Shows the choice screens as `policy` says, instead of the policy file.
    pub fn with_policy(mut self, policy: choice::Policy) -> Self {
        self.policy = policy;
        self
    }

    /// Whether `page` is in the sidebar: every page but Default apps, which
    /// shows only once the policy turns a choice screen on.
    pub fn listed(&self, page: Page) -> bool {
        page != Page::DefaultApps || self.policy.any()
    }

    /// The file being edited.
    pub fn path(&self) -> Option<&std::path::Path> {
        self.path.as_deref()
    }

    /// Whether there are unsaved changes.
    pub fn is_dirty(&self) -> bool {
        self.settings != self.saved
    }

    /// The latest status or error message.
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// The error or warning the app is showing, with its causes and
    /// documentation.
    pub fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    /// Shows `error` in a dialog until the next save or revert, or until
    /// "OK"; the status line carries its message too.
    fn fail(&mut self, error: Error) {
        self.status = Some(error.to_string());
        self.error = Some(error);
    }

    /// Writes the edited settings to the file.
    pub fn save(&mut self) {
        self.error = None;
        let Some(path) = &self.path else {
            return self.fail(no_config_dir());
        };
        self.settings.skydive.keep_pill(&self.saved.skydive, path);
        let saved = self
            .settings
            .save(path)
            .context("Could not save")
            .doc(doc("settings-could-not-be-read-or-saved"));
        match saved {
            Err(error) => self.fail(error),
            Ok(()) => {
                let before = std::mem::replace(&mut self.saved, self.settings.clone());
                if before.search != self.settings.search {
                    restart_index();
                }
                let browser = &self.settings.defaults.browser;
                let mimeapps = (before.defaults.browser != *browser && !browser.is_empty())
                    .then(choice::mimeapps_path)
                    .flatten()
                    .and_then(|path| choice::apply_browser(&path, browser).err());
                if let Some(error) = mimeapps {
                    self.fail(
                        Error::plain(error)
                            .context("Saved, but could not set the browser")
                            .with_doc(doc("the-default-browser-did-not-change")),
                    );
                    return;
                }
                self.status = Some(
                    self.privacy
                        .apply_masters(&before.privacy, &self.settings.privacy)
                        .unwrap_or_else(|| "Saved".into()),
                );
            }
        }
    }

    /// Discards unsaved changes.
    pub fn revert(&mut self) {
        self.settings = self.saved.clone();
        self.status = None;
        self.error = None;
    }
}
