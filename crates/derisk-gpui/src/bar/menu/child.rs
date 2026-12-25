//! A submenu: a menu of its own, opened beside the row that names it.

use gpui::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, Window,
    popup::{PopupAnchor, PopupGravity},
};

use super::{MenuView, measure::MARGIN, open::Hang};
use derisk_bar::MenuEntry;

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
        if self
            .child
            .is_some_and(|(row, open)| row == index && there(open, cx))
        {
            return;
        }
        self.close_child(window, cx);
        let row: Bounds<_> = self.spots.bounds(index);
        let handle = Hang {
            link: self.link.clone(),
            owner: self.owner.clone(),
            entries,
            anchor: row,
            at: (PopupAnchor::TopRight, PopupGravity::BottomRight),
            parent: Some(window.window_handle()),
            // The first row of the submenu lines up with the row that opened it.
            offset: (0.0, -(MARGIN + 1.0)),
            room: self.room,
        }
        .open(window, cx);
        self.child = handle.map(|handle| (index, handle));
    }

    /// Closes the submenu, if one is open.
    pub(super) fn close_child(&mut self, _: &Window, cx: &mut Context<Self>) {
        if let Some((_, handle)) = self.child.take() {
            let _ = cx.update_window(handle, |_, window, _| window.remove_window());
        }
    }
}
