//! The header every page has, and what a page shows before the catalogue is
//! here.

use derisk_words::t;
use gpui::{AnyElement, App, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, Input, Measure, ScrollArea, Spinner, Tokens};

use super::Store;
use derisk_gpui_kit::frame::{Frame, Page};

impl Store {
    /// A page: its title and what it holds with Back at the right, and the
    /// search as every page has them, over what is `above` the list and
    /// `body`, which scrolls by itself.
    pub(super) fn shell(
        &self,
        phone: bool,
        title: impl IntoElement,
        description: &str,
        above: Option<AnyElement>,
        body: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let said = Frame::facts([description.to_owned(), self.done()]);
        let under = (!said.is_empty()).then(|| div().overflow_hidden().child(said));
        let under = under.map(IntoElement::into_any_element);
        self.shell_over(phone, title, under, above, body, cx)
    }

    /// [`Self::shell`] with a line under the title that is more than words.
    pub(super) fn shell_over(
        &self,
        phone: bool,
        title: impl IntoElement,
        under: Option<AnyElement>,
        above: Option<AnyElement>,
        body: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ink = Tokens::get(cx).foreground;
        let icon = self.glyphs.show("go-previous", 16.0, ink);
        let can = !self.model.history.is_empty();
        let go = cx.listener(|this, _, _, cx| this.back(cx));
        let back = Frame::tool(cx, t!("Back"), icon, can, go).into_any_element();
        let header = Frame::header_over(cx, phone, title, under, vec![back]);
        // The list's own bar is beside the page, so the page reaches there.
        let list = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(Measure::space(8.0))
            .children(above)
            .child(Frame::list(body).min_h(px(Self::LIST)));
        let content = ScrollArea::down("store-page")
            .gap(Measure::space(12.0))
            .pr(px(Frame::BESIDE))
            .child(header)
            .child(Input::new(&self.search))
            .children(self.under_way(cx))
            .child(list);
        let content = div()
            .flex_1()
            .min_h_0()
            .mr(px(-Frame::BESIDE))
            .flex()
            .child(content);
        Page::new().text().show(phone, content).into_any_element()
    }

    /// What a page shows in place of its apps when there are none.
    pub(super) fn message(cx: &App, title: &'static str, why: String) -> AnyElement {
        let words = Frame::empty(cx, title, why);
        Self::scroller("message").child(words).into_any_element()
    }

    /// What a page shows until the catalogue is here: that it is being
    /// read, or why it could not be.
    pub(super) fn pending(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(error) = self.model.catalog_error.clone() else {
            // The line under the header says what is being done.
            if self.model.doing.is_some() {
                return div().into_any_element();
            }
            return Self::busy(t!("Reading the catalogue").to_owned());
        };
        let title = t!("The catalogue could not be read");
        let again = Button::new(t!("Try again"))
            .enabled(self.model.doing.is_none())
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.refresh();
                cx.notify();
            }));
        let words = Frame::group()
            .items_center()
            .child(Frame::empty(cx, title, error))
            .child(again);
        Self::scroller("pending").child(words).into_any_element()
    }

    /// What is being done, in place of the list.
    pub(super) fn busy(doing: String) -> AnyElement {
        let words = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(Measure::space(10.0))
            .p(Measure::space(24.0))
            .child(Spinner::new())
            .child(doing);
        Self::scroller("pending").child(words).into_any_element()
    }
}
