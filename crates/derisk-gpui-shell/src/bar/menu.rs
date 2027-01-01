//! Drop-down menus: the focused window's, and a tray item's.
//!
//! A menu is a native popup of the bar's window (an `xdg_popup`), so it can
//! reach below the bar's strip. The session is told of the pick, which it
//! sends on to the app that owns the menu.

use std::sync::Arc;

use derisk_bar::{Filled, Menu, MenuEntry, Press};
use gpui::{
    App, Bounds, Context, Pixels, Subscription, Window,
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
    /// The icon for something that is so now.
    Indicator(String),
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
            Self::Indicator(id) => Press::Indicator { id: id.clone() },
        }
    }
}

mod child;
pub(super) mod look;
mod measure;
mod open;
mod view;

use open::{Hang, Opening};
use view::MenuView;

impl Bar {
    /// Opens the menu `menu` of the window `of`, once its app has filled it
    /// in if it does that only now.
    pub(super) fn open_own(
        &mut self,
        of: u64,
        (spot, menu): (usize, &Menu),
        anchor: Bounds<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let owner = Owner::Window(of);
        let entries = menu.entries.clone();
        if self.content.filled == Filled::Ahead {
            let opened = self.open_menu(owner, entries, anchor, window, cx);
            Self::opened(spot, opened, cx);
            return;
        }
        let link = Arc::clone(&self.link);
        let title = menu.title.clone();
        let filled = cx
            .background_executor()
            .spawn(async move { link.fill(of, &title) });
        cx.spawn_in(window, async move |this, cx| {
            let entries = filled.await.unwrap_or(entries);
            let _ = this.update_in(cx, |this, window, cx| {
                let opened = this.open_menu(owner, entries, anchor, window, cx);
                Self::opened(spot, opened, cx);
            });
        })
        .detach();
    }

    /// Marks the button at `spot` once its menu is open.
    pub(super) fn opened(spot: usize, opening: Opening, cx: &Context<Self>) {
        cx.spawn(async move |this, cx| {
            let opened = opening.await;
            let _ = this.update(cx, |this, cx| {
                this.open = opened.map(|menu| (spot, menu));
                cx.notify();
            });
        })
        .detach();
    }

    /// Takes the mark off the button whose menu closes.
    pub(super) fn follow_menus(cx: &mut Context<Self>) -> Subscription {
        let bar = cx.weak_entity();
        cx.on_window_closed(move |cx, closed| {
            let _ = bar.update(cx, |this, cx| {
                if this
                    .open
                    .take_if(|(_, menu)| menu.window_id() == closed)
                    .is_some()
                {
                    cx.notify();
                }
            });
        })
    }

    /// Opens `entries` as a menu hanging from `anchor`, the rectangle of the
    /// bar's window the button that asked for it fills.
    pub(super) fn open_menu(
        &self,
        owner: Owner,
        entries: Vec<MenuEntry>,
        anchor: Bounds<Pixels>,
        window: &Window,
        cx: &mut App,
    ) -> Opening {
        Hang {
            link: Arc::clone(&self.link),
            owner,
            entries,
            anchor,
            at: (PopupAnchor::BottomLeft, PopupGravity::BottomRight),
            parent: None,
            offset: (0.0, 0.0),
            room: self.content.room.under(),
        }
        .open(window, cx)
    }
}
