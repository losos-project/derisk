//! Drawing the app: pages beside the sidebar, over the action bar.

use derisk_android::Page;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Render, StatefulInteractiveElement as _,
    Styled, Window, div,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Spinner, Tokens};

use super::Android;
use crate::frame::{Frame, Page as FramePage};

impl Render for Android {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = Frame::is_phone(window);
        let entries = [(Page::Home, "Home"), (Page::Apps, "Apps")]
            .into_iter()
            .map(|(page, label)| {
                Frame::nav_entry(cx, label, label, self.model.page == page)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model.page = page;
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();
        let navigation = Frame::navigation(cx, phone, "Android", entries);
        let content = match (&self.model.unavailable, self.model.page) {
            (Some(why), _) => Frame::unavailable(
                cx,
                phone,
                "Android",
                "Android app support is not available",
                why.clone(),
            )
            .into_any_element(),
            (None, Page::Home) => self.home(phone, cx),
            (None, Page::Apps) => self.apps_page(phone, cx),
        };
        let page = FramePage::new().wide().show(phone, content);
        let body = if phone {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(navigation)
                .child(page)
        } else {
            div().size_full().flex().child(navigation).child(page)
        };
        Frame::root(cx)
            .child(div().flex_1().min_h_0().child(body))
            .child(self.action_bar(cx))
    }
}

impl Android {
    /// What the Pixel is doing along the bottom, in words.
    fn action_bar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let mut status: Vec<AnyElement> = Vec::new();
        let mut buttons = Vec::new();
        if let Some(busy) = &self.model.busy {
            status.push(Spinner::new().into_any_element());
            status.push(div().child(busy.clone()).into_any_element());
        } else {
            match &self.model.said {
                Some(Ok(done)) => status.push(div().child(done.clone()).into_any_element()),
                Some(Err(error)) => status.push(
                    div()
                        .text_color(t.destructive)
                        .child(error.clone())
                        .into_any_element(),
                ),
                None => status.push(Frame::note(cx, self.model.count_text()).into_any_element()),
            }
            if self.model.said.is_some() {
                buttons.push(
                    Button::new("Dismiss")
                        .variant(ButtonVariant::Ghost)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.model.said = None;
                            cx.notify();
                        }))
                        .into_any_element(),
                );
            }
        }
        Frame::action_bar(cx, status, buttons).into_any_element()
    }
}
