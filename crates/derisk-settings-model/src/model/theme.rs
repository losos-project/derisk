//! Which theme the desktop uses, and the colours it gives.

use std::fmt;

use mcsapi_canvas::Theme;

use super::{ColorScheme, Settings};

/// Which theme the desktop uses: [`ThemeId::AUTOMATIC`] (the built-in light
/// or dark theme for [`ColorScheme`], with the chosen
/// [`Accent`](super::Accent)) or the ID of a theme file,
/// `derisk/themes/<id>.theme` in an XDG data directory.
///
/// Stored inline so [`Settings`] stays `Copy`.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct ThemeId {
    bytes: [u8; Self::MAX],
    len: u8,
}

impl ThemeId {
    /// Longest ID accepted.
    pub const MAX: usize = 48;
    /// Follow the color scheme and accent settings.
    pub const AUTOMATIC: Self = Self {
        bytes: [0; Self::MAX],
        len: 0,
    };

    /// Parses `auto` or a theme ID: letters, digits, `-`, `_` and `.`, not
    /// starting with a dot, at most [`ThemeId::MAX`] bytes.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        if text == "auto" {
            return Some(Self::AUTOMATIC);
        }
        let valid = !text.is_empty()
            && text.len() <= Self::MAX
            && !text.starts_with('.')
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
        if !valid {
            return None;
        }
        let mut bytes = [0; Self::MAX];
        bytes[..text.len()].copy_from_slice(text.as_bytes());
        let len = u8::try_from(text.len()).ok()?;
        Some(Self { bytes, len })
    }

    /// Whether this follows the scheme and accent settings.
    #[must_use]
    pub fn is_automatic(self) -> bool {
        self.len == 0
    }

    /// The ID, or `auto`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        if self.is_automatic() {
            return "auto";
        }
        // Infallible: `parse` only stores ASCII.
        std::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or("auto")
    }
}

impl Default for ThemeId {
    fn default() -> Self {
        Self::AUTOMATIC
    }
}

impl fmt::Debug for ThemeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ThemeId({})", self.as_str())
    }
}

impl fmt::Display for ThemeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Settings {
    /// The theme these settings select, looking theme files up in
    /// `library` (usually [`mcsapi_theme::Library::xdg`]`("derisk")`).
    ///
    /// An automatic theme is the built-in `derisk-dark` or `derisk-light`
    /// with the chosen accent, kept legible on the background. A named theme
    /// brings its own accent; if it cannot be loaded, the automatic theme is
    /// used and the error is returned alongside it.
    #[must_use]
    pub fn theme_spec(
        &self,
        library: &mcsapi_theme::Library,
    ) -> (mcsapi_theme::Theme, Option<mcsapi_theme::LoadError>) {
        let a = &self.appearance;
        let automatic = || {
            let base = match a.scheme {
                ColorScheme::Dark => mcsapi_theme::Theme::dark(),
                ColorScheme::Light => mcsapi_theme::Theme::light(),
            };
            base.with_accent(a.accent.spec_color())
        };
        if a.theme.is_automatic() {
            return (automatic(), None);
        }
        match library.load(a.theme.as_str()) {
            Ok(parsed) => (parsed.theme, None),
            Err(error) => (automatic(), Some(error)),
        }
    }

    /// The shell and app colors these settings select, with theme files from
    /// the XDG data directories.
    #[must_use]
    pub fn theme(&self) -> Theme {
        Theme::from(&self.theme_spec(&mcsapi_theme::Library::xdg("derisk")).0)
    }
}
