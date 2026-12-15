//! The pages of Settings, one file each.

mod about;
mod appearance;
mod assistant;
mod backups;
mod backups_accounts;
mod backups_box;
mod bluetooth;
mod desktop;
mod flatpak;
mod flatpak_app;
mod flatpak_portals;
mod input;
mod motion;
mod network;
mod network_sections;
mod notifications;
mod power;
mod preview;
mod privacy;
mod privacy_edit;
mod privacy_lists;
mod shortcuts;
mod signin;
mod signin_codes;
mod signin_keys;
mod top_bar;
mod users;
mod users_add;
mod users_details;
mod wallpaper;
mod wallpaper_files;

use derisk_settings::Page;
use gpui::{AnyElement, Context, IntoElement};

pub(super) use network::NetworkState;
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
            Page::Wallpaper => self.wallpaper(cx),
            Page::Assistant => self.assistant(cx),
            Page::Network => self.network(cx),
            Page::Bluetooth => self.bluetooth(cx),
            Page::Shortcuts => self.shortcuts(cx),
            Page::About => self.about(cx),
            Page::Privacy => self.privacy(cx),
            Page::SignIn => self.signin(cx),
            Page::Users => self.users(cx),
            Page::Backups => self.backups(cx),
            Page::DefaultApps | Page::System => {
                Frame::empty(cx, "Not here yet", "This page is not drawn yet.").into_any_element()
            }
        }
    }
}
