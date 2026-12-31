//! Drawing the editor: the page under its menus.

use derisk_gpui_kit::{
    AddressBox,
    frame::{Frame, Page},
};
use gpui::{Context, IntoElement, ParentElement, Render, Window};
use mcsapi_components_gpui::ErrorAlert;

use super::Editor;

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = Frame::is_phone(window);
        // An open dialog says it instead.
        let error = self.app.error().filter(|_| self.app.asking.is_none());
        let error = error.map(|error| {
            ErrorAlert::new(error).on_dismiss(cx.listener(|this, (): &(), _, cx| {
                this.app.error = None;
                this.app.status = None;
                cx.notify();
            }))
        });
        let content = Frame::column("editor-page")
            .child(self.header(phone, cx))
            .child(AddressBox::show(&self.location, window, cx))
            .children(error)
            .child(Frame::list(self.area(window, cx)));
        let page = Page::new().wide().show(phone, content);
        self.root(cx)
            .child(self.menus(cx))
            .child(page)
            .children(self.dialog(window, cx))
            .children(self.right_click.menu())
    }
}
