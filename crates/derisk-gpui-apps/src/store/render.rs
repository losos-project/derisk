//! Drawing the Store: the pages beside the sidebar, under the menus.

use derisk_store::Page;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Render, Styled, Window, div};

use super::Store;
use derisk_gpui_kit::{RightClick, frame::Frame};

impl Store {
    /// The page shown: what the search found while the field holds
    /// something, the open page otherwise.
    fn current(&mut self, phone: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.model.searching() {
            return self.results(phone, window, cx);
        }
        match self.model.page.clone() {
            Page::Explore => self.explore(phone, cx),
            Page::Category(category, section) => {
                self.category(category, section.as_deref(), phone, window, cx)
            }
            Page::Platform(platform, category) => {
                self.platform(platform, category, phone, window, cx)
            }
            Page::App(id) => self.app_page(&id, phone, cx),
            Page::Developer(id) => self.developer_page(&id, phone, cx),
            Page::Package(path) => self.package_page(&path, phone, cx),
            Page::Installed => self.installed(phone, cx),
        }
    }
}

impl Render for Store {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = Frame::is_phone(window);
        let page = self.current(phone, window, cx);
        let sidebar = self.sidebar(phone, cx);
        let body = if phone {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(sidebar)
                .child(page)
        } else {
            div().size_full().flex().child(sidebar).child(page)
        };
        let body = div().flex_1().min_h_0().child(body);
        self.root(cx)
            .child(self.menus())
            .child(RightClick::on(body, &self.focus, cx))
            .children(self.removal(window, cx))
            .children(self.right_click.menu())
    }
}
