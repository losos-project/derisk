//! Drop-down menus: the focused window's, and a tray item's.
//!
//! A menu is a native popup of the bar's window (an `xdg_popup`), so it can
//! reach below the bar's strip. The session is told of the pick, which it
//! sends on to the app that owns the menu.

use std::sync::Arc;

use derisk_bar::{MenuEntry, Press};
use gpui::{
    App, AppContext as _, Bounds, Pixels, Point, Window, WindowBackgroundAppearance, WindowBounds,
    WindowKind, WindowOptions, point,
    popup::{PopupAnchor, PopupConstraintAdjustment, PopupGravity, PopupOptions},
    px, size,
};

use super::{Bar, parts::HEIGHT};

/// Whose menu it is, so a pick can be told to the right one.
#[derive(Clone, Debug)]
pub enum Owner {
    /// A window's global menu.
    Window(u64),
    /// A tray item's context menu.
    Tray(String),
}

impl Owner {
    /// What picking `item` asks of the session.
    fn press(&self, item: String) -> Press {
        match self {
            Self::Window(window) => Press::Menu {
                window: *window,
                item,
            },
            Self::Tray(id) => Press::Tray {
                id: id.clone(),
                item: Some(item),
            },
        }
    }
}

mod view;

use view::MenuView;

impl Bar {
    /// Opens `entries` as a menu under `at`, which is where the button that
    /// asked for it was pressed. Menus take the pointer's grab, so they are
    /// opened from a press, not from the click that follows.
    pub(super) fn open_menu(
        &self,
        owner: Owner,
        entries: Vec<MenuEntry>,
        at: Point<Pixels>,
        window: &Window,
        cx: &mut App,
    ) {
        if entries.is_empty() {
            return;
        }
        let (width, height) = MenuView::measure(&entries);
        let anchor = Bounds::new(point(at.x, px(0.0)), size(px(1.0), px(HEIGHT)));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.0), px(0.0)),
                size(px(width), px(height)),
            ))),
            titlebar: None,
            window_background: WindowBackgroundAppearance::Opaque,
            kind: WindowKind::AnchoredPopup(PopupOptions {
                parent: window.window_handle(),
                anchor_rect: anchor,
                anchor: PopupAnchor::BottomLeft,
                gravity: PopupGravity::BottomRight,
                constraint_adjustment: PopupConstraintAdjustment::SLIDE_X
                    | PopupConstraintAdjustment::FLIP_Y,
                offset: point(px(0.0), px(2.0)),
                grab: true,
            }),
            is_resizable: false,
            ..Default::default()
        };
        let link = Arc::clone(&self.link);
        if let Err(error) = cx.open_window(options, move |_, cx| {
            cx.new(|_| MenuView {
                link,
                owner,
                entries,
            })
        }) {
            tracing::warn!("opening a menu: {error}");
        }
    }
}
