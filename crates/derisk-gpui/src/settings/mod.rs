//! Settings as a GPUI view.
//!
//! The settings model, saving, and the pages' state come from
//! `derisk-settings`; this draws them in the shared frame.

mod bars;
mod controls;
mod pages;
mod render;
mod sidebar;

use derisk_settings::{Page, SettingsApp};
use gpui::{Context, Window};

use pages::PowerModes;

/// The Settings window's root view.
pub struct SettingsWindow {
    app: SettingsApp,
    /// Whether the window is as narrow as a phone's, as of the last frame.
    phone: bool,
    power_modes: PowerModes,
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
        }
    }
}
