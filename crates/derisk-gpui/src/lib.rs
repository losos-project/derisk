//! The derisk core apps drawn with GPUI.
//!
//! Each app runs as its own process and opens an ordinary Wayland (or X11)
//! window, so the compositor manages it like any other client, and `derisk
//! session` starts the binary beside its own. [`bar`] is the top bar, which the session runs
//! inside its compositor (`smithay-gpui`, drawing offscreen), or as a runtime
//! client: `--runtime panel:top:32 "derisk-gpui bar"`.
//!
//! Apps take their colors, radius and fonts from the desktop theme
//! (`mcsapi-theme`, chosen in Settings) and follow it while running: when the
//! settings file changes they re-read it and redraw.
//!
//! Beside the [`Program`]s it draws the screens with nothing around them,
//! each an overlay client: the login screen ([`greeter`]), the [`lock`]
//! screen, the [`installer`] and the first-boot [`setup`].
//!
//! [`ask`] is the portal's consent dialog, run as `derisk-gpui ask` so the
//! portal can show it from its D-Bus service by spawning a process, and
//! [`pick`] its color and area pickers, run as `derisk-gpui pick`.
//!
//! ```console
//! $ cargo run -p derisk-gpui --features gpui -- org.derisk.calculator
//! $ cargo run -p derisk-gpui --features gpui -- ask --title "Take a screenshot?"
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use std::{path::PathBuf, time::SystemTime};

use derisk_settings::Settings;
use mcsapi_theme::{Library, Theme};

mod actions;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod android;
pub mod ask;
// The top bar talks to the compositor over a Unix socket, so it is not part of
// the browser demo.
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod bar;
#[cfg(feature = "gpui")]
pub mod calculator;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod caption;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod cards;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod cover;
#[cfg(feature = "gpui")]
pub mod editor;
#[cfg(feature = "gpui")]
pub mod files;
#[cfg(feature = "gpui")]
pub mod frame;
#[cfg(feature = "gpui")]
pub mod glyph;
// The greeter, the lock screen, the installer and the first-boot setup talk to
// the system (a Unix socket, PAM, the disks), so they are not part of the
// browser demo.
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod greeter;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod guide;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod icon;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod installer;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod lock;
#[cfg(feature = "gpui")]
pub mod login;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod machines;
#[cfg(feature = "gpui")]
pub mod monitor;
// What the session draws inside its compositor.
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod osk;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod overlay;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod palette;
pub mod pick;
pub mod program;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
mod run;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
mod say;
#[cfg(feature = "gpui")]
pub mod settings;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod setup;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod sheet;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod sketch;
#[cfg(feature = "gpui")]
pub mod store;
#[cfg(feature = "gpui")]
pub mod theme;
#[cfg(feature = "gpui")]
mod view;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod viewer;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
mod walk;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod widgets;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub mod wizard;

pub use program::Program;
#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub use run::{run, run_view, run_with};
#[cfg(feature = "gpui")]
pub use view::Root;

/// Follows the theme chosen in the settings file.
#[derive(Debug)]
pub struct ThemeWatch {
    path: Option<PathBuf>,
    library: Library,
    modified: Option<Option<SystemTime>>,
}

impl ThemeWatch {
    /// Watches the settings at `path` (usually
    /// [`derisk_settings::default_path`]), loading themes from `library`.
    pub fn new(path: Option<PathBuf>, library: Library) -> Self {
        Self {
            path,
            library,
            modified: None,
        }
    }

    /// The theme the settings choose now.
    pub fn theme(&self) -> Theme {
        let settings = self
            .path
            .as_deref()
            .and_then(|path| Settings::load(path).ok())
            .map(|(settings, _)| settings)
            .unwrap_or_default();
        settings.theme_spec(&self.library).0
    }

    /// The theme on the first call and whenever the settings file's
    /// modification time changes (including when it appears or goes away),
    /// else `None`.
    pub fn poll(&mut self) -> Option<Theme> {
        let modified = self.path.as_deref().and_then(|path| {
            derisk_sys::fs::metadata(path)
                .and_then(|m| m.modified())
                .ok()
        });
        if self.modified == Some(modified) {
            return None;
        }
        self.modified = Some(modified);
        Some(self.theme())
    }
}

impl Default for ThemeWatch {
    /// The user's settings and theme files.
    fn default() -> Self {
        Self::new(derisk_settings::default_path(), Library::xdg("derisk"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_settings_file() {
        let dir = std::env::temp_dir().join(format!("derisk-gpui-watch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.conf");
        let mut watch = ThemeWatch::new(Some(path.clone()), Library::new([dir.clone()]));
        assert_eq!(watch.poll(), Some(Theme::dark()));
        assert_eq!(watch.poll(), None);

        std::fs::write(&path, "appearance.scheme = light\n").unwrap();
        let theme = watch.poll().expect("the file appeared");
        assert_eq!(theme.scheme, mcsapi_theme::Scheme::Light);
        assert_eq!(watch.poll(), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
