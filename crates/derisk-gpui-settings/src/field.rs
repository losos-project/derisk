//! Text fields whose typing edits a setting once it parses, so a half-typed
//! path or chord never reaches the settings file.

use derisk_words::t;
use std::path::PathBuf;

use derisk_settings_model::{
    AssistantPrefs, EnhancedAssistancePrefs, Keys, Rgb, Settings as Model, Shortcut, model_name,
    model_server_url, web_background_url,
};

/// A text field of Settings, named by the setting it edits.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Field {
    ModelUrl,
    Model,
    WebUrl,
    Path,
    LockPath,
    Color,
    Color2,
    Chord(Shortcut),
    EnhancedAssistanceChord,
    EnhancedAssistanceWishes,
    /// The Wi-Fi passphrase, which is never a setting.
    #[cfg(not(target_family = "wasm"))]
    Passphrase,
    /// What to look for on Wallhaven.
    #[cfg(not(target_family = "wasm"))]
    Wallhaven,
    /// What is typed to be added to the privacy display's apps.
    NewApp,
    /// What is typed to be added to the indexed folders.
    NewFolder,
    /// The link or the file of a calendar being added.
    NewCalendar,
    /// What is typed to find a keyboard layout to add.
    #[cfg(not(target_family = "wasm"))]
    NewLayout,
    /// What is typed to narrow a list of apps.
    Filter,
    /// The password being changed, the new one and its repeat.
    Current,
    New,
    Again,
    /// The password and PIN asked for before a security key changes.
    KeyPassword,
    KeyPin,
    /// A code from the authenticator app.
    Code,
    /// Where a printer is that is added by hand.
    PrinterAddress,
    /// The LosOS box to back up to.
    BoxName,
    /// The name and password for LosOS cloud.
    CloudName,
    CloudPassword,
    /// The full name being edited for someone with an account.
    Rename,
    /// The full name, user name, password and its repeat of someone being
    /// added.
    NewReal,
    NewUser,
    NewPass,
    NewAgain,
}

impl Field {
    /// The text the field starts with: the setting as saved.
    pub(super) fn initial(self, s: &Model) -> String {
        match self {
            Self::ModelUrl => s.assistant.url.clone(),
            Self::Model => s.assistant.model.clone(),
            Self::WebUrl => s.wallpaper.url.clone(),
            Self::Path => s.wallpaper.path.display().to_string(),
            Self::LockPath => s.wallpaper.lock_screen.display().to_string(),
            Self::Color => s.wallpaper.color.to_hex(),
            Self::Color2 => s.wallpaper.color2.to_hex(),
            Self::Chord(shortcut) => s
                .shortcuts
                .get(shortcut)
                .map_or_else(|| "none".to_owned(), |keys| keys.to_string()),
            Self::EnhancedAssistanceChord => s.enhanced_assistance.shortcut_text(),
            Self::EnhancedAssistanceWishes => s.enhanced_assistance.instructions.clone(),
            _ => String::new(),
        }
    }

    /// What the empty field suggests.
    pub(super) fn hint(self) -> &'static str {
        match self {
            Self::ModelUrl => AssistantPrefs::DEFAULT_URL,
            Self::Model => AssistantPrefs::DEFAULT_MODEL,
            Self::WebUrl => "https://example.org/ or /home/you/page/index.html",
            Self::Path => "/home/you/Pictures/wallpaper.jpg",
            Self::LockPath => t!("Empty for derisk's gradient"),
            Self::Color | Self::Color2 => "#1f2937",
            Self::Chord(_) | Self::EnhancedAssistanceChord => "none",
            Self::EnhancedAssistanceWishes => t!("Such as: use Danube for the web"),
            #[cfg(not(target_family = "wasm"))]
            Self::Passphrase => t!("Passphrase"),
            #[cfg(not(target_family = "wasm"))]
            Self::Wallhaven => t!("Search Wallhaven"),
            #[cfg(not(target_family = "wasm"))]
            Self::NewLayout => t!("Add a layout, such as German"),
            Self::NewApp => t!("App ID, such as org.mozilla.firefox"),
            Self::NewFolder => t!("Another folder, such as /mnt/data"),
            Self::NewCalendar => t!("iCal link, or a file such as /home/you/work.ics"),
            Self::Filter => t!("Filter apps"),
            Self::KeyPin => t!("If it has one"),
            Self::Code => t!("Code from the app"),
            Self::Rename | Self::NewReal => t!("Full name"),
            Self::NewUser => t!("User name"),
            Self::NewPass | Self::NewAgain => "",
            Self::PrinterAddress => t!("Address, such as 192.168.1.20"),
            Self::BoxName => "mattbox.local",
            Self::CloudName => t!("Name"),
            Self::CloudPassword => t!("Password"),
            Self::Current | Self::New | Self::Again | Self::KeyPassword => "",
        }
    }

    /// Whether `text` is something the setting can hold.
    pub(super) fn valid(self, text: &str) -> bool {
        let text = text.trim();
        match self {
            Self::ModelUrl => model_server_url(text.trim_end_matches('/')),
            Self::Model => model_name(text),
            Self::WebUrl => text.is_empty() || web_background_url(&Self::web_address(text)),
            Self::Path | Self::LockPath => text.is_empty() || PathBuf::from(text).is_absolute(),
            Self::Color | Self::Color2 => Rgb::parse(text).is_some(),
            Self::Chord(_) => text.eq_ignore_ascii_case("none") || Keys::parse(text).is_some(),
            Self::EnhancedAssistanceChord => {
                EnhancedAssistancePrefs::parse_shortcut(text).is_some()
            }
            Self::EnhancedAssistanceWishes => {
                text.chars().count() <= EnhancedAssistancePrefs::LONGEST
            }
            _ => true,
        }
    }

    /// A full path is a local page.
    fn web_address(typed: &str) -> String {
        if typed.starts_with('/') {
            format!("file://{typed}")
        } else {
            typed.to_owned()
        }
    }

    /// Puts `text` in the setting, if it is valid.
    pub(super) fn apply(self, s: &mut Model, text: &str) {
        if !self.valid(text) || self.scratch() {
            return;
        }
        let text = text.trim();
        match self {
            Self::ModelUrl => text.trim_end_matches('/').clone_into(&mut s.assistant.url),
            Self::Model => text.clone_into(&mut s.assistant.model),
            Self::WebUrl => s.wallpaper.url = Self::web_address(text),
            Self::Path => s.wallpaper.path = PathBuf::from(text),
            Self::LockPath => s.wallpaper.lock_screen = PathBuf::from(text),
            Self::Color => s.wallpaper.color = Rgb::parse(text).unwrap_or(s.wallpaper.color),
            Self::Color2 => s.wallpaper.color2 = Rgb::parse(text).unwrap_or(s.wallpaper.color2),
            // The one valid text that is no keys is "none".
            Self::Chord(shortcut) => s.shortcuts.set(shortcut, Keys::parse(text)),
            Self::EnhancedAssistanceChord => {
                if let Some(chord) = EnhancedAssistancePrefs::parse_shortcut(text) {
                    s.enhanced_assistance.shortcut = chord;
                }
            }
            Self::EnhancedAssistanceWishes => {
                text.clone_into(&mut s.enhanced_assistance.instructions);
            }
            _ => {}
        }
    }
}
