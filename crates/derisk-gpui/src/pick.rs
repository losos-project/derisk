//! The portal's pickers: a color, or an area, from a picture of the screen.
//!
//! The portal takes a screenshot through the session and runs
//! `derisk-gpui pick color` or `derisk-gpui pick area` on it. That opens one
//! fullscreen window showing the screenshot, frozen, so what the person
//! points at is exactly what the app will get. A click picks a color; a drag
//! picks an area, and Enter takes the whole screen. The answer is printed to
//! stdout in the screenshot's own pixels, `x y` or `x y width height`, and
//! the exit status says whether there is one: 0 picked, 1 cancelled with
//! Escape or by closing the window.

use derisk_words::t;
use std::path::PathBuf;

mod answer;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
mod hint;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
mod render;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
mod window;

pub use answer::{Answer, area, to_image};
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub use window::pick;

/// What to pick.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Mode {
    /// One pixel's color.
    #[default]
    Color,
    /// A rectangle.
    Area,
}

/// What `derisk-gpui pick` was asked.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Pick {
    /// Color or area.
    pub mode: Mode,
    /// The screenshot, a PNG.
    pub image: PathBuf,
    /// The asking app's name, said in the banner; empty for "An app".
    pub app: String,
}

impl Pick {
    /// Reads `color` or `area`, then `--image <path>` and `--app <name>`.
    ///
    /// # Errors
    /// The mode is neither, an option is unknown or has no value, or there
    /// is no image.
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut args = args.into_iter();
        let mode = match args.next().as_deref() {
            Some("color") => Mode::Color,
            Some("area") => Mode::Area,
            Some(other) => return Err(format!("pick what? {other} is not color or area")),
            None => return Err("pick color or pick area".into()),
        };
        let mut pick = Self {
            mode,
            ..Self::default()
        };
        while let Some(flag) = args.next() {
            let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
            match flag.as_str() {
                "--image" => pick.image = value.into(),
                "--app" => pick.app = value,
                _ => return Err(format!("unknown option {flag}")),
            }
        }
        if pick.image.as_os_str().is_empty() {
            return Err("--image is required".into());
        }
        Ok(pick)
    }

    /// The line across the top of the screen.
    #[must_use]
    pub fn banner(&self) -> String {
        let app = if self.app.is_empty() {
            t!("An app")
        } else {
            &self.app
        };
        match self.mode {
            Mode::Color => t!(
                "%{app} wants a color from the screen. Click it, or press Esc.",
                app
            ),
            Mode::Area => t!(
                "%{app} wants a picture of the screen. Drag over the part to share, press Enter for all of it, or Esc.",
                app
            ),
        }
    }
}
