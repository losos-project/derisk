//! The terminal's colours and font, from the desktop theme.
//!
//! derisk publishes its theme for apps outside its own process as
//! `$XDG_RUNTIME_DIR/derisk/theme.json` (derisk's `theme` module), rewritten
//! by rename whenever it changes. The terminal reads that file, so it follows
//! whatever theme Settings picked, a theme file included, without linking
//! Settings. Outside a derisk session there is no file and the built-in dark
//! theme stands in.
//!
//! The theme names five shell colours, not sixteen ANSI ones, so the ANSI
//! palette is fixed per scheme and takes red and cyan from the theme's
//! destructive and accent colours: a restyled theme still recolours the
//! terminal's background, text, cursor, selection and those two.

mod palette;
mod watch;

pub use watch::{Watch, published_path};

use alacritty_terminal::vte::ansi::Rgb;
use derisk_nearest::Nearest;
use mcsapi_theme::{Color, Scheme, Theme};

/// Everything the terminal takes from the theme.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// Light or dark, which picks the ANSI palette.
    pub scheme: Scheme,
    /// The page behind the text.
    pub background: Rgb,
    /// Text in the default colour.
    pub foreground: Rgb,
    /// The cursor.
    pub accent: Rgb,
    /// ANSI red.
    pub destructive: Rgb,
    /// Behind selected text.
    pub selection: Rgb,
    /// Font family to look up, before its Nerd Font variants.
    pub family: String,
    /// Font size in logical pixels.
    pub size: f32,
}

impl Look {
    /// The look of a theme.
    #[must_use]
    pub fn from_theme(theme: &Theme) -> Self {
        let p = &theme.palette;
        Self {
            scheme: theme.scheme,
            background: rgb(p.background),
            foreground: rgb(p.foreground),
            accent: rgb(p.accent),
            destructive: rgb(p.destructive),
            selection: rgb(theme.tokens().selection),
            family: theme.fonts.monospace.clone(),
            size: theme.fonts.monospace_size,
        }
    }

    /// The look in a published `theme.json`, or `None` when it does not
    /// parse. A missing key keeps the built-in dark theme's value, so an
    /// older derisk's file still works.
    pub fn from_json(text: &str) -> Option<Self> {
        let json: serde_json::Value = serde_json::from_str(text).ok()?;
        let mut look = Self::from_theme(&Theme::dark());
        if let Some(scheme) = json["scheme"].as_str().and_then(Scheme::parse) {
            look.scheme = scheme;
        }
        let color = |value: &serde_json::Value| {
            value
                .as_str()
                .and_then(|text| text.parse::<Color>().ok())
                .map(rgb)
        };
        let palette = &json["palette"];
        for (key, slot) in [
            ("background", &mut look.background),
            ("foreground", &mut look.foreground),
            ("accent", &mut look.accent),
            ("destructive", &mut look.destructive),
        ] {
            if let Some(value) = color(&palette[key]) {
                *slot = value;
            }
        }
        if let Some(value) = color(&json["tokens"]["selection"]) {
            look.selection = value;
        }
        if let Some(family) = json["fonts"]["monospace"]
            .as_str()
            .filter(|f| !f.is_empty())
        {
            family.clone_into(&mut look.family);
        }
        if let Some(size) = json["fonts"]["monospace_size"].as_f64() {
            // A theme file can say anything; a terminal at 0 or 500 pixels
            // is not one anybody meant.
            look.size = size.clamp(6.0, 72.0).nearest();
        }
        Some(look)
    }
}

fn rgb(color: Color) -> Rgb {
    Rgb {
        r: color.r,
        g: color.g,
        b: color.b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_derisk_publishes() {
        let json = mcsapi_theme::export::json("derisk-light", &Theme::light());
        let look = Look::from_json(&json).expect("derisk's own JSON parses");
        assert_eq!(look, Look::from_theme(&Theme::light()));
    }

    #[test]
    fn keeps_defaults_for_what_is_missing() {
        let look = Look::from_json(r##"{"palette":{"accent":"#ff0000"}}"##).unwrap();
        assert_eq!(look.accent, Rgb { r: 255, g: 0, b: 0 });
        assert_eq!(look.background, Look::from_theme(&Theme::dark()).background);
        assert_eq!(Look::from_json("not json"), None);
    }
}
