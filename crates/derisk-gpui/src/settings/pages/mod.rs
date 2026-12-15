//! The pages of Settings, one file each.

mod about;
mod appearance;
mod desktop;
mod input;
mod motion;
mod notifications;
mod power;
mod top_bar;

use derisk_settings::Page;
use gpui::{AnyElement, Context, IntoElement};

pub(super) use power::PowerModes;

use super::SettingsWindow;
use crate::frame::Frame;

impl SettingsWindow {
    /// The open page's rows.
    pub(super) fn page_body(&mut self, cx: &mut Context<Self>) -> AnyElement {
        match self.app.page {
            Page::Appearance => self.appearance(cx),
            Page::TopBar => self.top_bar(cx),
            Page::Desktop => self.desktop(cx),
            Page::Input => self.input(cx),
            Page::Notifications => self.notifications(cx),
            Page::Power => self.power(cx),
            Page::About => self.about(cx),
            Page::Wallpaper
            | Page::Assistant
            | Page::Shortcuts
            | Page::Network
            | Page::Bluetooth
            | Page::Privacy
            | Page::SignIn
            | Page::Users
            | Page::Backups
            | Page::DefaultApps
            | Page::System => {
                Frame::empty(cx, "Not here yet", "This page is not drawn yet.").into_any_element()
            }
        }
    }
}
