//! The Notifications page.

use derisk_words::t;
use gpui::{AnyElement, Context};

use crate::SettingsWindow;

impl SettingsWindow {
    pub(super) fn notifications(&self, cx: &mut Context<Self>) -> AnyElement {
        let n = self.app.settings.notifications;
        Self::rows(vec![
            self.row(
                t!("Do not disturb"),
                Self::check(cx, "dnd", t!("Hide banners"), n.do_not_disturb, |s, on| {
                    s.notifications.do_not_disturb = on;
                }),
            ),
            self.row(
                t!("Sounds"),
                Self::check(cx, "sounds", t!("Play a sound"), n.sounds, |s, on| {
                    s.notifications.sounds = on;
                }),
            ),
            self.row(
                t!("Lock screen"),
                Self::check(
                    cx,
                    "previews",
                    t!("Show message previews"),
                    n.lock_screen_previews,
                    |s, on| s.notifications.lock_screen_previews = on,
                ),
            ),
        ])
    }
}
