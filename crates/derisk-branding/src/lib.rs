//! The brand of the system derisk runs on. derisk reads it from
//! [os-release], so a distribution changes it without a patch or a build.
//! What a system leaves out is derisk's own.
//!
//! [os-release]: https://www.freedesktop.org/software/systemd/man/latest/os-release.html

#![deny(missing_docs)]

mod place;

use std::path::{Path, PathBuf};

use derisk_sys::{env, fs};
use place::Place;

/// What the system's os-release says of its brand.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Branding {
    /// `NAME`: in the search field and on notifications.
    name: Option<String>,
    /// `VERSION`, or `VERSION_ID` where that is all there is.
    version: Option<String>,
    /// `IMAGE_VERSION`, or `BUILD_ID` on a system that is no image.
    build: Option<String>,
    /// `LOGO`: a name from an icon theme, or a path.
    logo: Option<String>,
    /// `DERISK_ACCENT`, as `#rrggbb`: the accent until a person picks one.
    accent: Option<String>,
    /// `DERISK_WALLPAPER`: the path of the default wallpaper's picture.
    wallpaper: Option<PathBuf>,
}

impl Branding {
    /// The brand of this system, or the one in the file `DERISK_OS_RELEASE`
    /// names, to try a brand without changing the system.
    #[must_use]
    pub fn system() -> Self {
        let text = match env::var_os("DERISK_OS_RELEASE") {
            Some(file) => fs::read_to_string(file).ok(),
            None => Place::in_order().find_map(|place| fs::read_to_string(place.path()).ok()),
        };
        text.map_or_default(|text| Self::parse(&text))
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
                "VERSION" => branding.version = value.or(branding.version),
                "VERSION_ID" => branding.version = branding.version.or(value),
                "IMAGE_VERSION" => branding.build = value.or(branding.build),
                "BUILD_ID" => branding.build = branding.build.or(value),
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
        self.own_name().unwrap_or("derisk")
    }

    /// The system's name, if it has one.
    #[must_use]
    pub fn own_name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The version as the system writes it for people.
    #[must_use]
    pub fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    /// Which build of that version it is.
    #[must_use]
    pub fn build(&self) -> Option<&str> {
        self.build.as_deref()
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
mod tests;
