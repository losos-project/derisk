//! Drawing Files: the page beside its places, under its menus.

use derisk_files::ClipboardOp;
use derisk_words::t;
use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use super::Files;
use derisk_gpui_kit::{
    AddressBox,
    frame::{Frame, Page},
};

impl Render for Files {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.take_keyboard_back(window, cx);
        let phone = Frame::is_phone(window);
        let summary = self.app.browser.as_ref().map(|b| {
            let clip = b.clipboard().map(|(op, p)| match op {
                ClipboardOp::Copy => t!("%{count} to copy", count = p.len()),
                ClipboardOp::Cut => t!("%{count} to move", count = p.len()),
            });
            // What the last action did, unless it failed.
            let done = self.app.status.as_ref();
            let done = done.filter(|_| self.app.error.is_none());
            let counts = t!(
                "%{count} items · %{selected} selected",
                count = b.visible().count(),
                selected = b.selection().len()
            );
            let asked = self.app.picking.as_ref();
            let asked = asked.map(|asked| asked.title().to_owned());
            let parts = [asked, Some(counts), clip, done.map(ToString::to_string)];
            parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
        });
        // The dialog of an open prompt says it instead.
        let error = match self.app.prompt {
            None => self.error_alert(cx),
            Some(_) => None,
        };
        let moves = self.moves(cx);
        let content = Frame::column("files-page")
            .child(Frame::header(
                cx,
                phone,
                self.app.title_of_cwd(),
                summary.unwrap_or_default(),
                moves,
            ))
            .child(AddressBox::show(&self.location, window, cx))
            .children(error)
            .child(Frame::list(self.listing(phone, cx)))
            .children(self.picker_bar(cx));
        let page = Page::new().wide().show(phone, content);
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
        self.with_actions(Frame::root(cx), cx)
            .child(self.menus())
            .child(div().flex_1().min_h_0().child(body))
            .children(self.prompt_dialog(cx))
            .children(self.open_with_dialog(cx))
            .children(self.replace_dialog(window, cx))
            .children(self.right_click.menu())
    }
}
