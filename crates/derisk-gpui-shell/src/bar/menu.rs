//! Drop-down menus: the focused window's, and a tray item's.
//!
//! A menu is a native popup of the bar's window (an `xdg_popup`), so it can
//! reach below the bar's strip. The session is told of the pick, which it
//! sends on to the app that owns the menu.

use std::sync::Arc;

use derisk_bar::{MenuEntry, Press};
use gpui::{
    App, Bounds, Pixels, Window,
    popup::{PopupAnchor, PopupGravity},
};

use super::Bar;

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

mod child;
mod look;
mod measure;
mod open;
mod view;

use open::Hang;
use view::MenuView;

impl Bar {
    /// Opens `entries` as a menu hanging from `anchor`, the rectangle of the
    /// bar's window the button that asked for it fills.
    pub(super) fn open_menu(
        &self,
        owner: Owner,
        entries: Vec<MenuEntry>,
        anchor: Bounds<Pixels>,
        window: &Window,
        cx: &mut App,
    ) {
        Hang {
            link: Arc::clone(&self.link),
            owner,
            entries,
            anchor,
            at: (PopupAnchor::BottomLeft, PopupGravity::BottomRight),
            parent: None,
            offset: (0.0, 0.0),
            room: self.content.room,
        }
        .open(window, cx);
    }
}
