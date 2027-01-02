//! The desktop background and the lock screen's picture.

use derisk_words::t;
use std::path::PathBuf;

use derisk_branding::Branding;
use mcsapi_canvas::Color32;

use super::Fit;

/// An sRGB color, written `#rrggbb`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// Parses `#rrggbb`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let hex = text.strip_prefix('#')?;
        if hex.len() != 6 || !hex.is_ascii() {
            return None;
        }
        let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
        Some(Self(byte(0)?, byte(2)?, byte(4)?))
    }

    /// The color as `#rrggbb`.
    #[must_use]
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }

    /// The color to paint with.
    #[must_use]
    pub const fn color(self) -> Color32 {
        Color32::from_rgb(self.0, self.1, self.2)
    }
}

/// What the desktop background shows.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WallpaperKind {
    /// The system's picture ([`derisk_branding`]), or derisk's gradient,
    /// tinted by the accent.
    #[default]
    Default,
    /// One color.
    Color,
    /// A top-to-bottom gradient between two colors.
    Gradient,
    /// A PNG, JPEG or WebP picture.
    Image,
    /// Pictures from a folder, changing on a timer.
    Slideshow,
    /// A looping video, decoded by ffmpeg.
    Video,
    /// A web page, drawn by Danube.
    Web,
}

impl WallpaperKind {
    /// Every kind, in display order.
    pub const ALL: [Self; 7] = [
        Self::Default,
        Self::Color,
        Self::Gradient,
        Self::Image,
        Self::Slideshow,
        Self::Video,
        Self::Web,
    ];

    /// The kind's label in the Settings app.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => t!("Default"),
            Self::Color => t!("Color"),
            Self::Gradient => t!("Gradient"),
            Self::Image => t!("Picture"),
            Self::Slideshow => t!("Slideshow"),
            Self::Video => t!("Video"),
            Self::Web => t!("Web page"),
        }
    }
}

/// Whether `url` can be a web page background: an http(s) address or a
/// local file (`file:///…`). Nothing else: the settings file is plain
/// text a program could write, and `javascript:` or `data:` make no
/// background.
pub fn web_background_url(url: &str) -> bool {
    !url.chars().any(char::is_whitespace)
        && ["https://", "http://", "file:///"]
            .iter()
            .any(|scheme| url.len() > scheme.len() && url.starts_with(scheme))
}

/// The desktop background.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Wallpaper {
    /// What to show.
    pub kind: WallpaperKind,
    /// The picture or video file, or the slideshow's folder.
    pub path: PathBuf,
    /// The web page's address (see [`web_background_url`]).
    pub url: String,
    /// How pictures and videos fill the screen.
    pub fit: Fit,
    /// The color, the gradient's top, and the bars around a fitted picture.
    pub color: Rgb,
    /// The gradient's bottom.
    pub color2: Rgb,
    /// Minutes between slideshow pictures, 1 to 1440.
    pub interval_min: u16,
    /// Show slideshow pictures in random order.
    pub shuffle: bool,
    /// Stop a video or web page while a window covers the whole screen.
    pub pause_when_covered: bool,
    /// Stop a video or web page in low power mode (on battery, by default).
    pub pause_in_low_power: bool,
    /// The lock screen's picture, filling the screen; empty for derisk's
    /// gradient. Apps set it through the Wallpaper portal.
    pub lock_screen: PathBuf,
}

impl Wallpaper {
    /// What to draw: the system's picture, filling the screen, in place of
    /// the default where the system brings one.
    #[must_use]
    pub fn shown(&self) -> Self {
        match Branding::system().wallpaper() {
            Some(path) if self.kind == WallpaperKind::Default => Self {
                kind: WallpaperKind::Image,
                path: path.to_owned(),
                fit: Fit::Fill,
                ..self.clone()
            },
            _ => self.clone(),
        }
    }

    /// Whether the system's logo shows on the desktop: only on the default,
    /// and no longer once a person picked another wallpaper.
    #[must_use]
    pub fn has_logo(&self) -> bool {
        self.kind == WallpaperKind::Default
    }

    /// Whether the logo shows on the lock screen, where a picture of its own
    /// is another wallpaper too.
    #[must_use]
    pub fn has_logo_locked(&self) -> bool {
        self.has_logo() && self.lock_screen.as_os_str().is_empty()
    }

    /// Where a downloaded wallpaper goes, `None` without a home folder.
    #[must_use]
    pub fn folder() -> Option<PathBuf> {
        let home = derisk_sys::env::var_os("HOME").map(PathBuf::from)?;
        Some(home.join("Pictures/Wallpapers"))
    }
}

impl Default for Wallpaper {
    fn default() -> Self {
        Self {
            kind: WallpaperKind::Default,
            path: PathBuf::new(),
            url: String::new(),
            fit: Fit::Fill,
            color: Rgb(17, 24, 39),
            color2: Rgb(30, 27, 75),
            interval_min: 30,
            shuffle: false,
            pause_when_covered: true,
            pause_in_low_power: true,
            lock_screen: PathBuf::new(),
        }
    }
}
