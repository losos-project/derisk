//! Settings as a GPUI view.
//!
//! The settings model, saving, and the pages' state come from
//! `derisk-settings`; this draws them in the shared frame.

mod controls;
mod dial;
mod field;
mod field_kind;
mod fields;
mod header;
mod menus;
mod monitors;
mod pages;
mod questions;
mod render;
mod room;
mod sections;
mod sidebar;
mod thumbs;
#[cfg(not(target_family = "wasm"))]
mod wallhaven;

use derisk_gpui_kit::{RightClick, Sidebar, glyph::Glyphs, menus::Menus};
use derisk_settings::{Page, SettingsApp};
use derisk_settings_model::WallpaperKind;
use derisk_words::t;
use gpui::{Context, FocusHandle, Subscription, Window};

#[cfg(not(target_family = "wasm"))]
use derisk_system_settings::phones::PhonesUi;
use derisk_system_settings::{bluetooth::state::BluetoothUi, printers::state::PrintersUi};
use fields::Fields;
use monitors::Screens;
use pages::{About, Calendars, PowerModes};
#[cfg(not(target_family = "wasm"))]
use pages::{Layouts, NetworkState};
use room::Room;
use sections::Work;
use thumbs::Thumbs;

/// The Settings window's root view.
pub struct SettingsWindow {
    app: SettingsApp,
    about: About,
    /// Whether the window is as narrow as a phone's, as of the last frame.
    phone: bool,
    /// How wide a row's parts are in that window.
    room: Room,
    power_modes: PowerModes,
    fields: Fields,
    glyphs: Glyphs,
    thumbs: Thumbs,
    #[cfg(not(target_family = "wasm"))]
    network: NetworkState,
    #[cfg(not(target_family = "wasm"))]
    wallhaven: wallhaven::Wallhaven,
    #[cfg(not(target_family = "wasm"))]
    layouts: Layouts,
    bluetooth: BluetoothUi,
    calendars: Calendars,
    #[cfg(not(target_family = "wasm"))]
    phones: PhonesUi,
    printers: PrintersUi,
    work: Work,
    screens: Screens,
    /// The files and folders offered for the wallpaper kind, listed when
    /// first shown.
    found: Option<(WallpaperKind, Vec<std::path::PathBuf>)>,
    /// The keyboard, while it is in no field.
    focus: FocusHandle,
    right_click: RightClick,
    sidebar: Sidebar,
    _keyboard: Subscription,
}

impl SettingsWindow {
    /// Settings on the page for desktop action `action` (`privacy`, `power`,
    /// ...), or on Appearance without one. An `action` that is no page is a
    /// calendar somebody opened, which Calendars offers to add.
    pub fn new(action: Option<&str>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut app = SettingsApp::default();
        if let Some(page) = action.and_then(Page::from_action) {
            app.page = page;
        }
        Self::bind_keys(cx);
        let focus = cx.focus_handle();
        let sidebar = Sidebar::new(&focus, cx);
        let keyboard = Menus::keep_keyboard(focus.clone(), window, cx);
        window.set_window_title(t!("Settings"));
        // The file may have been unreadable: say so once the window is up.
        cx.spawn(async move |this, cx| {
            this.update(cx, |this, cx| this.show_error(cx)).ok();
        })
        .detach();
        // Pages that wait on a worker thread need redrawing to see its answer.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(500))
                    .await;
                let live = this.update(cx, |this, cx| {
                    this.follow_monitors(cx);
                    if matches!(
                        this.app.page,
                        Page::Network
                            | Page::Bluetooth
                            | Page::Phones
                            | Page::Printers
                            | Page::DefaultApps
                            | Page::Input
                            | Page::Privacy
                            | Page::SignIn
                            | Page::Users
                    ) {
                        cx.notify();
                    }
                });
                if live.is_err() {
                    break;
                }
            }
        })
        .detach();
        let mut this = Self {
            app,
            about: About::default(),
            phone: false,
            room: Room::new(false, f32::from(window.viewport_size().width)),
            power_modes: PowerModes::default(),
            fields: Fields::default(),
            glyphs: Glyphs::default(),
            thumbs: Thumbs::default(),
            #[cfg(not(target_family = "wasm"))]
            network: NetworkState::default(),
            #[cfg(not(target_family = "wasm"))]
            wallhaven: wallhaven::Wallhaven::new(window, cx),
            #[cfg(not(target_family = "wasm"))]
            layouts: Layouts::default(),
            bluetooth: BluetoothUi::default(),
            calendars: Calendars::default(),
            #[cfg(not(target_family = "wasm"))]
            phones: PhonesUi::default(),
            printers: PrintersUi::default(),
            work: Work::default(),
            screens: Screens::default(),
            found: None,
            focus,
            right_click: RightClick::default(),
            sidebar,
            _keyboard: keyboard,
        };
        if let Some(calendar) = action.filter(|action| Page::from_action(action).is_none()) {
            this.offer_calendar(calendar, cx);
        }
        this
    }
}
