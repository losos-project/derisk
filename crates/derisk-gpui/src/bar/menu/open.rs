//! Opening a menu's popup window.

use std::sync::Arc;

use derisk_bar::MenuEntry;
use gpui::{
    AnyWindowHandle, App, AppContext as _, Bounds, Pixels, Window, WindowBackgroundAppearance,
    WindowBounds, WindowKind, WindowOptions, point,
    popup::{PopupAnchor, PopupConstraintAdjustment, PopupGravity, PopupOptions},
    px, size,
};

use super::{MenuView, Owner, look::MenuLook, measure};
use crate::{
    bar::{look::Look, spots::Spots, wire::Wire},
    walk::Walk,
};

/// A menu to open and where it hangs.
pub(super) struct Hang {
    pub(super) link: Arc<dyn Wire>,
    pub(super) owner: Owner,
    pub(super) entries: Vec<MenuEntry>,
    /// A rectangle of the window it hangs from.
    pub(super) anchor: Bounds<Pixels>,
    /// Which point of the anchor, and which way it grows from there.
    pub(super) at: (PopupAnchor, PopupGravity),
    /// The menu this is a submenu of.
    pub(super) parent: Option<AnyWindowHandle>,
    /// How far from the anchor it hangs, right and down.
    pub(super) offset: (f32, f32),
}

impl Hang {
    /// Opens the menu as a popup of `window`.
    pub(super) fn open(self, window: &Window, cx: &mut App) -> Option<AnyWindowHandle> {
        open(self, window, cx)
    }
}

fn open(hang: Hang, window: &Window, cx: &mut App) -> Option<AnyWindowHandle> {
    let Hang {
        link,
        owner,
        entries,
        anchor,
        at,
        parent,
        offset,
    } = hang;
    if entries.is_empty() {
        return None;
    }
    let look = Look::new(false, 0.0, cx);
    let colours = MenuLook::of(cx);
    let (width, height) = measure::size(&entries, &look.font, look.size, window);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            point(px(0.0), px(0.0)),
            size(px(width), px(height)),
        ))),
        titlebar: None,
        // The corners the rounded outline leaves are the window's black,
        // which the compositor sees through.
        window_background: WindowBackgroundAppearance::Transparent,
        kind: WindowKind::AnchoredPopup(PopupOptions {
            parent: window.window_handle(),
            anchor_rect: anchor,
            anchor: at.0,
            gravity: at.1,
            constraint_adjustment: PopupConstraintAdjustment::SLIDE_X
                | PopupConstraintAdjustment::FLIP_Y,
            offset: point(px(offset.0), px(offset.1)),
            grab: true,
        }),
        is_resizable: false,
        ..Default::default()
    };
    cx.open_window(options, move |window, cx| {
        let walk = Walk::follow(window, cx);
        cx.new(|_| MenuView {
            link,
            owner,
            entries,
            colours,
            look,
            parent,
            child: None,
            spots: Spots::default(),
            _walk: walk,
        })
    })
    .inspect_err(|error| tracing::warn!("opening a menu: {error}"))
    .ok()
    .map(Into::into)
}
