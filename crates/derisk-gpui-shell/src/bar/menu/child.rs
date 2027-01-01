//! A submenu: a menu of its own, opened beside the row that names it.

use gpui::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, Task, Window,
    popup::{PopupAnchor, PopupGravity},
};

use super::{MenuView, measure::Part, open::Hang};
use derisk_bar::MenuEntry;

/// The submenu of a menu, and which row it is for.
#[derive(Default)]
pub(super) enum Child {
    #[default]
    None,
    /// On its way; dropping the task calls it off.
    Opening {
        row: usize,
        _task: Task<()>,
    },
    Open(usize, AnyWindowHandle),
}

impl Child {
    /// Whether row `index` has its submenu open.
    pub(super) const fn is_open_at(&self, index: usize) -> bool {
        matches!(self, Self::Open(row, _) if *row == index)
    }
}

impl MenuView {
    /// Opens `entries` beside row `index`, closing what another row opened.
    pub(super) fn open_child(
        &mut self,
        index: usize,
        entries: Vec<MenuEntry>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        // Escape may have closed it since.
        let there = |open: AnyWindowHandle, cx: &mut App| open.update(cx, |_, _, _| ()).is_ok();
        match self.child {
            Child::Opening { row, .. } if row == index => return,
            Child::Open(row, open) if row == index && there(open, cx) => return,
            _ => {}
        }
        self.close_child(window, cx);
        let row: Bounds<_> = self.spots.bounds(index);
        let opened = Hang {
            link: self.link.clone(),
            owner: self.owner.clone(),
            entries,
            anchor: row,
            at: (PopupAnchor::TopRight, PopupGravity::BottomRight),
            parent: Some(window.window_handle()),
            // The first row of the submenu lines up with the row that opened it.
            offset: (0.0, -(Part::Margin.pixels() + 1.0)),
            room: self.room,
        }
        .open(window, cx);
        let opening = cx.spawn(async move |this, cx| {
            let opened = opened.await;
            let _ = this.update(cx, |this, cx| {
                this.child = opened.map_or_default(|handle| Child::Open(index, handle));
                cx.notify();
            });
        });
        self.child = Child::Opening {
            row: index,
            _task: opening,
        };
    }

    /// Closes the submenu, if one is open, and calls off one on its way.
    pub(super) fn close_child(&mut self, _: &Window, cx: &mut Context<Self>) {
        if let Child::Open(_, handle) = std::mem::take(&mut self.child) {
            let _ = cx.update_window(handle, |_, window, _| window.remove_window());
        }
    }
}
