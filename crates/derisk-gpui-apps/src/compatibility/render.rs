//! Drawing the app: the systems beside a system's page, over the action bar.

use derisk_guests::{Guest, GuestModel, State};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Render, StatefulInteractiveElement as _,
    Styled, Window, div, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Spinner, Tokens};

use super::Compatibility;
use derisk_gpui_kit::frame::{Frame, Page as FramePage};

impl Render for Compatibility {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = Frame::is_phone(window);
        let entries: Vec<_> = self
            .systems
            .listed()
            .map(|page| self.entry(page, cx))
            .collect();
        let navigation = Frame::navigation(cx, phone, Self::NAME, entries);
        let content = match self.systems.shown() {
            None => Self::unavailable(phone, Self::NAME, Self::NONE.to_owned(), cx),
            Some(page) => match &page.unavailable {
                Some(why) => Self::unavailable(phone, page.guest.name(), why.clone(), cx),
                None => self.page(page, phone, cx),
            },
        };
        let page = FramePage::new().wide().show(phone, content);
        let body = if phone {
            div().size_full().flex().flex_col()
        } else {
            div().size_full().flex()
        };
        Frame::root(cx)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(body.child(navigation).child(page)),
            )
            .child(self.action_bar(cx))
    }
}

impl Compatibility {
    /// The app's name.
    const NAME: &'static str = "Compatibility";
    /// Why there is no page.
    const NONE: &'static str = "This system has no support for the apps of other systems.";

    /// `page`'s system in the list, with a word for what it is doing.
    fn entry(&self, page: &GuestModel, cx: &Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        // macOS keeps its place in the list while PureDarwin runs there.
        let system = match page.guest {
            Guest::PureDarwin => Guest::MacOs,
            guest => guest,
        };
        let colour = match page.status.state {
            State::Failed => t.destructive,
            _ => t.primary,
        };
        let mark = page.status.state.mark().map(|mark| {
            div()
                .flex_none()
                .text_size(px(12.0))
                .text_color(colour)
                .child(mark)
        });
        Frame::nav_item(cx, system.key(), self.systems.is_shown(page))
            .child(div().flex_1().min_w_0().child(system.name()))
            .children(mark)
            .on_click(cx.listener(move |this, _, _, cx| this.choose(system, cx)))
            .into_any_element()
    }

    fn unavailable(
        phone: bool,
        name: &'static str,
        why: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        Frame::unavailable(cx, phone, name, "App support is not available", why).into_any_element()
    }

    /// What the system shown is doing along the bottom, in words.
    fn action_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let mut status: Vec<AnyElement> = Vec::new();
        let mut buttons = Vec::new();
        let page = self.systems.shown();
        if let Some(busy) = page.and_then(|page| page.busy.as_ref()) {
            status.push(Spinner::new().into_any_element());
            status.push(div().child(busy.clone()).into_any_element());
        } else if let Some(said) = page.and_then(|page| page.said.as_ref()) {
            let line = match said {
                Ok(done) => div().child(done.clone()),
                Err(error) => div().text_color(t.destructive).child(error.clone()),
            };
            status.push(line.into_any_element());
            buttons.push(
                Button::new("Dismiss")
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(page) = this.systems.shown_mut() {
                            page.said = None;
                            cx.notify();
                        }
                    }))
                    .into_any_element(),
            );
        } else if let Some(page) = page {
            status.push(Frame::note(cx, page.count_text()).into_any_element());
        }
        Frame::action_bar(cx, status, buttons).into_any_element()
    }
}
