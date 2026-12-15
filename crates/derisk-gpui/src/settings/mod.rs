//! Settings as a GPUI view.
//!
//! The settings model, saving, and the pages' state come from
//! `derisk-settings`; this draws them in the shared frame.

mod bars;
mod controls;
mod dial;
mod fields;
mod pages;
mod render;
mod sidebar;
mod thumbs;

use derisk_settings::{Page, SettingsApp, WallpaperKind};
use gpui::{Context, Window};

use fields::Fields;
use pages::PowerModes;
use thumbs::Thumbs;

/// The Settings window's root view.
pub struct SettingsWindow {
    app: SettingsApp,
    /// Whether the window is as narrow as a phone's, as of the last frame.
    phone: bool,
    power_modes: PowerModes,
    fields: Fields,
    thumbs: Thumbs,
    /// The files and folders offered for the wallpaper kind, listed when
    /// first shown.
    found: Option<(WallpaperKind, Vec<std::path::PathBuf>)>,
}

impl SettingsWindow {
    /// Settings on the page for desktop action `action` (`privacy`, `power`,
    /// ...), or on Appearance without one.
    pub fn new(action: Option<&str>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut app = SettingsApp::default();
        if let Some(page) = action.and_then(Page::from_action) {
            app.page = page;
        }
        window.set_window_title("Settings");
        // The file may have been unreadable: say so once the window is up.
        cx.spawn(async move |this, cx| {
            this.update(cx, |this, cx| this.show_error(cx)).ok();
        })
        .detach();
        Self {
            app,
            phone: false,
            power_modes: PowerModes::default(),
            fields: Fields::default(),
            thumbs: Thumbs::default(),
            found: None,
        }
    }
}
