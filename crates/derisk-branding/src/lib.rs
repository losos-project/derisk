//! The brand of the system derisk runs on: its name, logo, accent color and
//! wallpaper. derisk reads them from [os-release] when it starts, so a
//! distribution changes them without a patch and without a build.
//!
//! | Field | What derisk does with it |
//! | --- | --- |
//! | `NAME` | the name in the search field and on notifications |
//! | `LOGO` | the icon on the wallpaper, a name from an icon theme or a path |
//! | `DERISK_ACCENT` | the accent until a person picks one, as `#rrggbb` |
//! | `DERISK_WALLPAPER` | the picture of the default wallpaper, a path |
//!
//! What a system leaves out is derisk's own.
//!
//! ```
//! use derisk_branding::Branding;
//!
//! let branding = Branding::parse("NAME=\"Example OS\"\nDERISK_ACCENT=\"#ff8800\"\n");
//! assert_eq!(branding.name(), "Example OS");
//! assert_eq!(branding.accent(), Some("#ff8800"));
//! assert_eq!(branding.wallpaper(), None);
//! ```
//!
//! [os-release]: https://www.freedesktop.org/software/systemd/man/latest/os-release.html

#![deny(missing_docs)]

use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};

use derisk_sys::{env, fs};

/// What the system's os-release says of its brand.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Branding {
    name: Option<String>,
    logo: Option<String>,
    accent: Option<String>,
    wallpaper: Option<PathBuf>,
}

impl Branding {
    /// Names a file to read in place of the system's os-release, to try a
    /// brand without changing the system.
    pub const FILE: &str = "DERISK_OS_RELEASE";

    /// Where the file is: first the computer's as a Flatpak sees it, whose
    /// own `/etc/os-release` is that of its runtime.
    const PLACES: [&str; 3] = [
        "/run/host/os-release",
        "/etc/os-release",
        "/usr/lib/os-release",
    ];

    /// The brand of this system, read once.
    #[must_use]
    pub fn system() -> &'static Self {
        static SYSTEM: LazyLock<Branding> = LazyLock::new(Branding::read);
        &SYSTEM
    }

    fn read() -> Self {
        let chosen = env::var_os(Self::FILE).map(PathBuf::from);
        let places = Self::PLACES.iter().map(PathBuf::from);
        let text = match chosen {
            Some(file) => fs::read_to_string(file).ok(),
            None => places
                .into_iter()
                .find_map(|file| fs::read_to_string(file).ok()),
        };
        text.map(|text| Self::parse(&text)).unwrap_or_default()
    }

    /// Reads an os-release file's text. Other fields, empty ones and lines
    /// that are not `FIELD=value` are skipped.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let mut branding = Self::default();
        for line in text.lines() {
            let Some((field, value)) = line.trim().split_once('=') else {
                continue;
            };
            let value = Some(Self::unquoted(value)).filter(|value| !value.is_empty());
            match field {
                "NAME" => branding.name = value,
                "LOGO" => branding.logo = value,
                "DERISK_ACCENT" => branding.accent = value,
                "DERISK_WALLPAPER" => branding.wallpaper = value.map(PathBuf::from),
                _ => {}
            }
        }
        branding
    }

    /// A value without its quotes, and without the backslash before each
    /// character that a shell wants one for.
    fn unquoted(value: &str) -> String {
        let value = value.trim();
        let inside = |quote| value.strip_prefix(quote)?.strip_suffix(quote);
        if let Some(plain) = inside('\'') {
            return plain.to_owned();
        }
        let mut escaped = false;
        inside('"')
            .unwrap_or(value)
            .chars()
            .filter(|&c| {
                escaped = c == '\\' && !escaped;
                !escaped
            })
            .collect()
    }

    /// The system's name, or derisk's where it has none.
    #[must_use]
    pub fn name(&self) -> &str {
        self.name.as_deref().unwrap_or("derisk")
    }

    /// The file of the system's logo closest to `want` pixels square; `None`
    /// where the system has no logo and derisk's own mark shows.
    #[must_use]
    pub fn logo(&self, want: u32) -> Option<PathBuf> {
        derisk_icons::find(self.logo.as_deref()?, want)
    }

    /// The accent color as the system wrote it.
    #[must_use]
    pub fn accent(&self) -> Option<&str> {
        self.accent.as_deref()
    }

    /// The picture the default wallpaper shows.
    #[must_use]
    pub fn wallpaper(&self) -> Option<&Path> {
        self.wallpaper.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_system_without_a_brand_is_derisk() {
        let branding = Branding::parse("# nothing\nID=linux\nNAME=\nLOGO=\"\"\ngarbage\n");
        assert_eq!(branding, Branding::default());
        assert_eq!(branding.name(), "derisk");
        assert_eq!(branding.logo(64), None);
    }

    #[test]
    fn values_lose_their_quotes() {
        let name = |value: &str| Branding::parse(&format!("NAME={value}")).name().to_owned();
        assert_eq!(name("Fedora"), "Fedora");
        assert_eq!(name("\"LosOS Desktop\""), "LosOS Desktop");
        assert_eq!(name("'It costs $5'"), "It costs $5");
        assert_eq!(name(r#""a \"b\" \$c \\d""#), r#"a "b" $c \d"#);
    }

    #[test]
    fn a_logo_can_be_a_file() {
        let file = std::env::temp_dir().join(format!("derisk-logo-{}.png", std::process::id()));
        let branding = Branding::parse(&format!("LOGO={}", file.display()));
        assert_eq!(branding.logo(64), None);
        std::fs::write(&file, "").unwrap();
        assert_eq!(branding.logo(64), Some(file.clone()));
        std::fs::remove_file(&file).unwrap();
    }
}
