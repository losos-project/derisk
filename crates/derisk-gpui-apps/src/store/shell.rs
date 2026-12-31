//! The header every page has, and what a page shows before the catalogue is
//! here.

use gpui::{AnyElement, App, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, ScrollArea, Spinner};

use super::Store;
use derisk_gpui_kit::frame::{Frame, Page};

impl Store {
    /// A page: its title and what it holds, with the search field and Back
    /// at the right as every page has them, over what is `above` the list and
    /// `body`, which scrolls by itself.
    pub(super) fn shell(
        &self,
        phone: bool,
        title: &str,
        description: &str,
        above: Option<AnyElement>,
        body: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let search = div()
            .w(px(if phone { 180.0 } else { 220.0 }))
            .child(Input::new(&self.search))
            .into_any_element();
        let back = Button::new("Back")
            .variant(ButtonVariant::Outline)
            .enabled(!self.model.history.is_empty())
            .on_click(cx.listener(|this, _, _, cx| this.back(cx)))
            .into_any_element();
        let header = Frame::header(
            cx,
            phone,
            title.to_owned(),
            Frame::facts([description.to_owned(), self.done()]),
            vec![search, back],
        );
        // The list's own bar is beside the page, so the page reaches there.
        let list = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .children(above)
            .child(Frame::list(body).min_h(px(Self::LIST)));
        let content = ScrollArea::down("store-page")
            .gap(px(12.0))
            .pr(px(Frame::BESIDE))
            .child(header)
            .children(self.under_way(cx))
            .child(list);
        let content = div()
            .flex_1()
            .min_h_0()
            .mr(px(-Frame::BESIDE))
            .flex()
            .child(content);
        Page::new().wide().show(phone, content).into_any_element()
    }

    /// What a page shows in place of its apps when there are none.
    pub(super) fn message(cx: &App, title: &'static str, why: String) -> AnyElement {
        let card = Frame::card(cx).child(Frame::empty(cx, title, why));
        Self::scroller("message").child(card).into_any_element()
    }

    /// What a page shows until the catalogue is here: a card saying it is
    /// being read, or why it could not be.
    pub(super) fn pending(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(error) = self.model.catalog_error.clone() else {
            // The card under the header says what is being done.
            if self.model.doing.is_some() {
                return div().into_any_element();
            }
            return Self::busy(cx, "Reading the catalogue".to_owned());
        };
        let title = "The catalogue could not be read";
        let again = Button::new("Try again")
            .enabled(self.model.doing.is_none())
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.refresh();
                cx.notify();
            }));
        let card = Frame::card(cx)
            .flex()
            .flex_col()
            .items_center()
            .child(Frame::empty(cx, title, error))
            .child(div().pb(px(24.0)).child(again));
        Self::scroller("pending").child(card).into_any_element()
    }

    /// A card that says what is being done.
    pub(super) fn busy(cx: &mut Context<Self>, doing: String) -> AnyElement {
        let card = Frame::card(cx)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(10.0))
            .p(px(24.0))
            .child(Spinner::new())
            .child(doing);
        Self::scroller("pending").child(card).into_any_element()
    }
}
