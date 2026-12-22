//! Drawing Files: the page beside its places, over the action bar.

use derisk_files::ClipboardOp;
use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use mcsapi_components_gpui::{Checkbox, ErrorAlert, Input};

use super::Files;
use crate::frame::{Frame, Page};

impl Render for Files {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = Frame::is_phone(window);
        let summary = self.app.browser.as_ref().map(|b| {
            let clip = match b.clipboard() {
                Some((ClipboardOp::Copy, p)) => format!(" · {} to copy", p.len()),
                Some((ClipboardOp::Cut, p)) => format!(" · {} to move", p.len()),
                None => String::new(),
            };
            format!(
                "{} items · {} selected{clip}",
                b.visible().count(),
                b.selection().len()
            )
        });
        let hidden = self.app.browser.as_ref().map(|b| b.show_hidden);
        let error = self.app.error().map(|error| {
            ErrorAlert::new(error).on_dismiss(cx.listener(|this, (): &(), _, cx| {
                this.app.error = None;
                this.app.status = None;
                cx.notify();
            }))
        });
        let mut controls = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .flex_1()
                    .min_w(px(160.0))
                    .child(Input::new(&self.location)),
            )
            .child(
                div()
                    .w(px(if phone { 120.0 } else { 200.0 }))
                    .child(Input::new(&self.filter)),
            );
        if let (false, Some(hidden)) = (phone, hidden) {
            controls = controls.child(
                Checkbox::new("hidden", hidden)
                    .label("Hidden files")
                    .on_change(cx.listener(|this, shown: &bool, _, cx| {
                        if let Some(browser) = &mut this.app.browser {
                            browser.show_hidden = *shown;
                        }
                        cx.notify();
                    })),
            );
        }
        let moves = self.moves(cx);
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(Frame::header(
                cx,
                phone,
                self.app.title_of_cwd(),
                summary.unwrap_or_default(),
                moves,
            ))
            .child(controls)
            .children(self.prompt_row(cx))
            .children(error)
            .child(
                Frame::card(cx)
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(self.listing(phone, cx)),
            );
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
        Frame::root(cx)
            .child(div().flex_1().min_h_0().child(body))
            .child(self.action_bar(phone, cx))
    }
}
