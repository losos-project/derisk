//! The Notifications page.

use gpui::{AnyElement, Context};

use crate::settings::SettingsWindow;

impl SettingsWindow {
    pub(super) fn notifications(&self, cx: &mut Context<Self>) -> AnyElement {
        let n = self.app.settings.notifications;
        Self::rows(vec![
            self.row(
                "Do not disturb",
                Self::check(cx, "dnd", "Hide banners", n.do_not_disturb, |s, on| {
                    s.notifications.do_not_disturb = on;
                }),
            ),
            self.row(
                "Sounds",
                Self::check(cx, "sounds", "Play a sound", n.sounds, |s, on| {
                    s.notifications.sounds = on;
                }),
            ),
            self.row(
                "Lock screen",
                Self::check(
                    cx,
                    "previews",
                    "Show message previews",
                    n.lock_screen_previews,
                    |s, on| s.notifications.lock_screen_previews = on,
                ),
            ),
        ])
    }
}
