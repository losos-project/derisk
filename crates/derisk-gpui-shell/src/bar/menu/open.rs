//! Opening a menu's popup window.

use std::sync::Arc;

use derisk_bar::MenuEntry;
use gpui::{
    AnyWindowHandle, App, AppContext as _, Bounds, Pixels, Task, Window,
    WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, point,
    popup::{PopupAnchor, PopupConstraintAdjustment, PopupGravity, PopupOptions},
    px, size,
};

use super::{MenuView, Owner, child::Child, look::MenuLook, measure};
use crate::bar::{look::Look, spots::Spots, wire::Wire};
use derisk_gpui_kit::walk::{Stops, Walk};

/// A menu on its way; dropping this calls it off. None when it cannot open.
pub(super) type Opening = Task<Option<AnyWindowHandle>>;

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
    /// How high it may be, or 0 when nobody knows.
    pub(super) room: f32,
}

impl Hang {
    /// Opens the menu as a popup of `window`.
    pub(super) fn open(self, window: &Window, cx: &mut App) -> Opening {
        open(self, window, cx)
    }

    /// The size of a menu whose rows need `size`: no higher than `room`, and
    /// then wide enough for the bar that scrolls it.
    fn fit((width, height): (f32, f32), room: f32) -> (f32, f32) {
        if room <= 0.0 || height <= room {
            return (width, height);
        }
        (width + measure::Part::Bar.pixels(), room)
    }

    /// How far right of its anchor at `left` a menu as wide as `width` hangs:
    /// back from the end of a bar as wide as `bar`, where its marks would be
    /// off the screen.
    fn back(left: f32, width: f32, bar: f32) -> f32 {
        (bar - width - left).min(0.0).max(-left)
    }
}

fn open(hang: Hang, window: &Window, cx: &mut App) -> Opening {
    let Hang {
        link,
        owner,
        entries,
        anchor,
        at,
        parent,
        offset,
        room,
    } = hang;
    if entries.is_empty() {
        return Task::ready(None);
    }
    let look = Look::new(false, 0.0, cx);
    let colours = MenuLook::of(cx);
    let wanted = measure::size(&entries, &look.font, look.size, window);
    let (width, height) = Hang::fit(wanted, room);
    // Only the bar is as wide as the screen; where a menu is, nobody says.
    let back = if parent.is_none() {
        let (left, bar) = (anchor.left().into(), window.viewport_size().width.into());
        Hang::back(left, width, bar)
    } else {
        0.0
    };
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
            offset: point(px(offset.0 + back), px(offset.1)),
            grab: true,
        }),
        is_resizable: false,
        ..Default::default()
    };
    let opened = cx.open_window(options, move |window, cx| {
        let walk = Walk::follow(window, cx);
        cx.new(|_| MenuView {
            link,
            owner,
            entries,
            colours,
            look,
            parent,
            child: Child::None,
            spots: Spots::default(),
            stops: Stops::default(),
            scrolls: height < wanted.1,
            room,
            _walk: walk,
        })
    });
    cx.spawn(async move |_| {
        opened
            .await
            .inspect_err(|error| tracing::warn!("opening a menu: {error}"))
            .ok()
            .map(Into::into)
    })
}

#[cfg(test)]
mod tests {
    use super::{Hang, measure::Part};

    #[test]
    fn a_menu_is_no_higher_than_the_screen_under_the_bar() {
        assert_eq!(Hang::fit((200.0, 300.0), 448.0), (200.0, 300.0));
        assert_eq!(
            Hang::fit((200.0, 960.0), 448.0),
            (200.0 + Part::Bar.pixels(), 448.0)
        );
        // A session that does not say how much room there is.
        assert_eq!(Hang::fit((200.0, 960.0), 0.0), (200.0, 960.0));
    }

    #[test]
    fn a_menu_at_the_end_of_the_bar_is_on_the_screen() {
        assert_eq!(Hang::back(300.0, 200.0, 1280.0), 0.0);
        assert_eq!(Hang::back(1150.0, 200.0, 1280.0), -70.0);
        // One that is wider than the screen starts at its left edge.
        assert_eq!(Hang::back(100.0, 2000.0, 1280.0), -100.0);
    }
}
