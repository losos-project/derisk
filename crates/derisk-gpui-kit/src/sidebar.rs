//! An app's sidebar: beside the page in a wide window, and folded away in a
//! narrow one, where the bar under the page opens it.

mod accordion;
mod fold;

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use derisk_words::t;
use gpui::{
    AnyElement, App, Div, ElementId, FocusHandle, IntoElement, KeyBinding, ParentElement as _,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window, actions, div,
};
use mcsapi_components_gpui::MenuItem;

use crate::{frame::Frame, glyph::Glyphs, menus::Menus};

actions!(
    sidebar,
    [
        /// Folds the sidebar of a narrow window away.
        CloseSidebar,
    ]
);

/// A view's sidebar. Whether it is open only matters in a narrow window, and
/// it is folded in every new one.
#[derive(Clone)]
pub struct Sidebar {
    open: Rc<Cell<bool>>,
    /// The name of the open page, for the bar under it. None where no entry
    /// leads, such as an app's page in the Store.
    here: Rc<RefCell<Option<SharedString>>>,
    /// The keyboard, while it is open.
    focus: FocusHandle,
    /// Who has the keyboard otherwise.
    home: FocusHandle,
}

impl Sidebar {
    /// The sidebar of the view that `home` is the keyboard of.
    pub fn new(home: &FocusHandle, cx: &mut App) -> Self {
        // The menu shows the one bound last, which a swipe back looks for.
        let keys = ["escape", "alt-left"];
        let keys = keys.map(|key| KeyBinding::new(key, CloseSidebar, Some("Sidebar")));
        Menus::bind_keys(cx, keys);
        Self {
            open: Rc::default(),
            here: Rc::default(),
            focus: cx.focus_handle(),
            home: home.clone(),
        }
    }

    /// Folds it away.
    pub fn fold(&self) {
        self.open.set(false);
    }

    /// Calls the page that is shown `name`, until an entry that is open says
    /// its own.
    pub fn at(&self, name: impl Into<SharedString>) {
        self.here.replace(Some(name.into()));
    }

    /// The entry of a page: its icon, then its name.
    #[must_use]
    pub fn entry(
        &self,
        cx: &App,
        id: impl Into<ElementId>,
        icon: AnyElement,
        label: &str,
        open: bool,
    ) -> Stateful<Div> {
        self.item(cx, id, label, open)
            .child(icon)
            // A name too long for the sidebar goes on in a second line.
            .child(div().min_w_0().child(label.to_owned()))
    }

    /// The entry of the page `name`, as [`Frame::nav_item`] draws it, for one
    /// with its own content. A click folds the sidebar and does what the
    /// `on_click` added to it does.
    #[must_use]
    pub fn item(
        &self,
        cx: &App,
        id: impl Into<ElementId>,
        name: &str,
        open: bool,
    ) -> Stateful<Div> {
        if open {
            self.at(name.to_owned());
        }
        let sidebar = self.clone();
        Frame::nav_item(cx, id, open).on_click(move |_, window, _| {
            sidebar.fold();
            window.refresh();
        })
    }

    /// `items` of the app's first menu, after the one that closes the sidebar
    /// while it is open. There a swipe back finds it before the app's own way
    /// back. The app has no menu more for it, as one could be too many for the
    /// bar at the bottom of the screen.
    pub fn menu(&self, items: impl IntoIterator<Item = MenuItem>) -> Vec<MenuItem> {
        let close = || {
            let close = MenuItem::action(t!("Close sidebar"), CloseSidebar);
            [close, MenuItem::separator()]
        };
        let close = self.open.get().then(close).into_iter().flatten();
        close.chain(items).collect()
    }

    /// The window's body: `list` beside `page`, or `page` over a bar that
    /// opens `list` in a narrow window.
    #[must_use]
    pub fn beside(
        &self,
        glyphs: &Glyphs,
        list: AnyElement,
        page: impl IntoElement,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        if Frame::is_phone(window) {
            return self.under(glyphs, list, page, Vec::new(), window, cx);
        }
        self.fold();
        self.take_keyboard(window, cx);
        let body = div().flex_1().min_h_0().flex();
        body.child(list).child(page)
    }
}
