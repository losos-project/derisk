//! Text fields whose typing edits a setting once it parses, so a half-typed
//! path or chord never reaches the settings file.

use std::path::PathBuf;

use derisk_settings::{
    AssistantPrefs, Keys, Rgb, Settings as Model, Shortcut, model_name, model_server_url,
    web_background_url,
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
    /// The Wi-Fi passphrase, which is never a setting.
    Passphrase,
    /// What is typed to be added to the privacy display's apps.
    NewApp,
    /// What is typed to be added to the indexed folders.
    NewFolder,
    /// What is typed to narrow the Flatpak app list.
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
            _ => String::new(),
        }
    }

    /// What the empty field suggests.
    pub(super) const fn hint(self) -> &'static str {
        match self {
            Self::ModelUrl => AssistantPrefs::DEFAULT_URL,
            Self::Model => AssistantPrefs::DEFAULT_MODEL,
            Self::WebUrl => "https://example.org/ or /home/you/page/index.html",
            Self::Path => "/home/you/Pictures/wallpaper.jpg",
            Self::LockPath => "Empty for derisk's gradient",
            Self::Color | Self::Color2 => "#1f2937",
            Self::Chord(_) => "none",
            Self::Passphrase => "Passphrase",
            Self::NewApp => "App ID, such as org.mozilla.firefox",
            Self::NewFolder => "Another folder, such as /mnt/data",
            Self::Filter => "Filter apps",
            Self::KeyPin => "If it has one",
            Self::Code => "Code from the app",
            Self::Rename | Self::NewReal => "Full name",
            Self::NewUser => "User name",
            Self::NewPass | Self::NewAgain => "",
            Self::BoxName => "mattbox.local",
            Self::CloudName => "Name",
            Self::CloudPassword => "Password",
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
            Self::Path => text.is_empty() || PathBuf::from(text).is_absolute(),
            Self::LockPath => text.is_empty() || PathBuf::from(text).is_absolute(),
            Self::Color | Self::Color2 => Rgb::parse(text).is_some(),
            Self::Chord(_) => Self::chord(text).is_some(),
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

    /// `Some(None)` for "none", the keys for a chord, `None` for neither.
    fn chord(text: &str) -> Option<Option<Keys>> {
        if text.trim().eq_ignore_ascii_case("none") {
            Some(None)
        } else {
            Keys::parse(text).map(Some)
        }
    }

    /// Puts `text` in the setting, if it is valid.
    pub(super) fn apply(self, s: &mut Model, text: &str) {
        if !self.valid(text) || self.scratch() {
            return;
        }
        let text = text.trim();
        match self {
            Self::ModelUrl => s.assistant.url = text.trim_end_matches('/').to_owned(),
            Self::Model => s.assistant.model = text.to_owned(),
            Self::WebUrl => s.wallpaper.url = Self::web_address(text),
            Self::Path => s.wallpaper.path = PathBuf::from(text),
            Self::LockPath => s.wallpaper.lock_screen = PathBuf::from(text),
            Self::Color => s.wallpaper.color = Rgb::parse(text).unwrap_or(s.wallpaper.color),
            Self::Color2 => s.wallpaper.color2 = Rgb::parse(text).unwrap_or(s.wallpaper.color2),
            Self::Chord(shortcut) => {
                if let Some(keys) = Self::chord(text) {
                    s.shortcuts.set(shortcut, keys);
                }
            }
            _ => {}
        }
    }

    /// Whether the text is only typed, never a setting.
    const fn scratch(self) -> bool {
        matches!(
            self,
            Self::Passphrase
                | Self::NewApp
                | Self::NewFolder
                | Self::Filter
                | Self::Current
                | Self::New
                | Self::Again
                | Self::KeyPassword
                | Self::KeyPin
                | Self::Code
                | Self::Rename
                | Self::BoxName
                | Self::CloudName
                | Self::CloudPassword
                | Self::NewReal
                | Self::NewUser
                | Self::NewPass
                | Self::NewAgain
        )
    }

    /// Whether the typing is hidden.
    pub(super) const fn masked(self) -> bool {
        matches!(
            self,
            Self::Passphrase
                | Self::Current
                | Self::New
                | Self::Again
                | Self::KeyPassword
                | Self::KeyPin
                | Self::NewPass
                | Self::NewAgain
                | Self::CloudPassword
        )
    }
}
