//! The pages of Settings, one file each.

mod about;
mod appearance;
mod assistant;
mod backups;
mod backups_accounts;
mod backups_box;
mod bluetooth;
mod calendars;
mod default_apps;
mod desktop;
mod enhanced_assistance;
mod flatpak;
mod flatpak_app;
mod flatpak_group;
mod flatpak_portals;
mod graphics;
mod input;
#[cfg(not(target_family = "wasm"))]
mod layouts;
mod monitor_map;
mod monitors;
mod motion;
#[cfg(not(target_family = "wasm"))]
mod network;
#[cfg(target_family = "wasm")]
mod network_browser;
#[cfg(not(target_family = "wasm"))]
mod network_schizo;
#[cfg(not(target_family = "wasm"))]
mod network_sections;
mod notifications;
#[cfg(not(target_family = "wasm"))]
mod phones;
#[cfg(target_family = "wasm")]
mod phones_browser;
mod power;
mod preview;
mod printers;
mod printers_add;
mod privacy;
mod privacy_edit;
mod privacy_lists;
mod shortcuts;
mod signin;
mod signin_codes;
mod signin_keys;
mod system;
mod system_boot;
mod system_reset;
mod top_bar;
mod users;
mod users_add;
mod users_details;
mod wallpaper;
mod wallpaper_files;
#[cfg(not(target_family = "wasm"))]
mod wallpaper_online;

use derisk_settings::Page;
use gpui::{AnyElement, Context};

pub(super) use calendars::Calendars;
#[cfg(not(target_family = "wasm"))]
pub(super) use layouts::Layouts;
pub(super) use monitor_map::Drag;
#[cfg(not(target_family = "wasm"))]
pub(super) use network::NetworkState;
pub(super) use power::PowerModes;

use super::SettingsWindow;

impl SettingsWindow {
    /// The open page's rows.
    pub(super) fn page_body(&mut self, cx: &mut Context<Self>) -> AnyElement {
        match self.app.page {
            Page::Appearance => self.appearance(cx),
            Page::TopBar => self.top_bar(cx),
            Page::Calendars => self.calendars(cx),
            Page::Desktop => self.desktop(cx),
            Page::Input => self.input(cx),
            Page::Notifications => self.notifications(cx),
            Page::Power => self.power(cx),
            Page::Graphics => self.graphics(cx),
            Page::Wallpaper => self.wallpaper(cx),
            Page::Assistant => self.assistant(cx),
            #[cfg(not(target_family = "wasm"))]
            Page::Network => self.network(cx),
            #[cfg(target_family = "wasm")]
            Page::Network => Self::network(cx),
            Page::Bluetooth => self.bluetooth(cx),
            #[cfg(not(target_family = "wasm"))]
            Page::Phones => self.phones(cx),
            #[cfg(target_family = "wasm")]
            Page::Phones => Self::phones(cx),
            Page::Printers => self.printers(cx),
            Page::Shortcuts => self.shortcuts(cx),
            Page::About => self.about(cx),
            Page::Privacy => self.privacy(cx),
            Page::SignIn => self.signin(cx),
            Page::Users => self.users(cx),
            Page::Backups => self.backups(cx),
            Page::DefaultApps => self.default_apps(cx),
            Page::System => self.system(cx),
        }
    }
}
