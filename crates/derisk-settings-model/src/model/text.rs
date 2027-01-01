//! The settings file's text: `key = value` lines, read here, set one at a
//! time in `set` and written in `write`.

mod set;
mod write;

use std::fmt;

use super::{
    Accent, BarPosition, ColorScheme, Fit, Layout, LowPower, Notch, Profile, Settings, Vrr,
    WallpaperKind,
};

/// A line of a settings file that was ignored while loading.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Warning {
    /// 1-based line number.
    pub line: usize,
    /// What was wrong.
    pub message: String,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

macro_rules! enum_text {
    ($ty:ty { $($variant:ident => $text:literal),+ $(,)? }) => {
        impl $ty {
            /// The value as written in the settings file.
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }

            fn parse(text: &str) -> Option<Self> {
                match text { $($text => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

enum_text!(ColorScheme { Dark => "dark", Light => "light" });
enum_text!(Accent { System => "system", Teal => "teal", Lime => "lime", Sky => "sky", Violet => "violet", Rose => "rose", Amber => "amber" });
enum_text!(Layout { Tall => "tall", Monocle => "monocle" });
enum_text!(Vrr { Automatic => "auto", On => "on", Off => "off" });
enum_text!(LowPower { Off => "off", OnBattery => "on_battery", On => "on" });
enum_text!(Profile { Automatic => "automatic", Tablet => "tablet", Desktop => "desktop" });
enum_text!(BarPosition { Top => "top", Bottom => "bottom" });
enum_text!(WallpaperKind { Default => "default", Color => "color", Gradient => "gradient", Image => "image", Slideshow => "slideshow", Video => "video", Web => "web" });
enum_text!(Fit { Fill => "fill", Fit => "fit", Stretch => "stretch", Center => "center", Tile => "tile" });

impl Notch {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "auto" => Some(Self::Automatic),
            width => parse_in(width, 0, 400).map(Self::Width),
        }
    }
}

impl fmt::Display for Notch {
    /// The value as written in the settings file.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Automatic => f.write_str("auto"),
            Self::Width(width) => width.fmt(f),
        }
    }
}

/// The line without its comment. `#` starts a comment at the start of a
/// line or as a word of its own after a space, so `#rrggbb` colors and
/// paths with `#` in them survive.
fn strip_comment(line: &str) -> &str {
    if line.trim_start().starts_with('#') {
        return "";
    }
    let bytes = line.as_bytes();
    let end = (1..bytes.len())
        .find(|&i| {
            bytes[i] == b'#'
                && bytes[i - 1].is_ascii_whitespace()
                && bytes.get(i + 1).is_none_or(u8::is_ascii_whitespace)
        })
        .unwrap_or(bytes.len());
    &line[..end]
}

fn parse_bool(text: &str) -> Option<bool> {
    match text {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn parse_in<T: std::str::FromStr + PartialOrd + Copy>(text: &str, min: T, max: T) -> Option<T> {
    text.parse().ok().filter(|v| *v >= min && *v <= max)
}

impl Settings {
    /// Parses `key = value` lines. `#` starts a comment (see
    /// [`strip_comment`]).
    ///
    /// Unknown keys and invalid values are skipped with a warning and leave
    /// the default in place, so an old or hand-edited file never blocks login.
    #[must_use]
    pub fn parse(text: &str) -> (Self, Vec<Warning>) {
        let mut settings = Self::default();
        let mut warnings = Vec::new();
        // A file without a `shortcut.edition` line predates it.
        settings.shortcuts.read_as(1);
        for (index, raw) in text.lines().enumerate() {
            let line = strip_comment(raw).trim();
            if line.is_empty() {
                continue;
            }
            let warn = |message: String| Warning {
                line: index + 1,
                message,
            };
            let Some((key, value)) = line.split_once('=') else {
                warnings.push(warn(format!("expected `key = value`, found `{line}`")));
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            if !settings.set(key, value) {
                warnings.push(warn(format!("ignored `{key} = {value}`")));
            }
        }
        settings.shortcuts.upgrade();
        (settings, warnings)
    }
}
