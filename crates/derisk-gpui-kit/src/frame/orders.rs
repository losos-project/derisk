//! What an app is doing, and why it could not do what it was asked, on the
//! page itself.

use gpui::{AnyElement, App, Div, IntoElement, ParentElement, SharedString, Styled, div};
use mcsapi_components_gpui::{Measure, ScrollArea, Spinner, Tokens};

use super::Frame;

impl Frame {
    /// How far under a line its scrollbar is.
    const UNDER: f32 = 9.0;

    /// What is `doing`, with how far it is or what it says in `more`, and at
    /// the right the `buttons` that act on it.
    #[must_use]
    pub fn working(
        doing: impl Into<SharedString>,
        more: Vec<AnyElement>,
        buttons: Vec<AnyElement>,
    ) -> Div {
        let line = Self::line("doing")
            .child(Spinner::new())
            .child(div().flex_none().child(doing.into()))
            .children(more);
        Self::beside(line, buttons)
    }

    /// Why what was asked could not be done, with what is left to do about
    /// it in `buttons`.
    #[must_use]
    pub fn failed(cx: &App, why: impl Into<SharedString>, buttons: Vec<AnyElement>) -> Div {
        let t = Tokens::get(cx);
        // One line, which scrolls: a reason is read nowhere else.
        let why = div().flex_none().whitespace_nowrap().child(why.into());
        let line = Self::line("failed").child(why.text_color(t.destructive));
        Self::alert(
            cx,
            Self::beside(line, buttons)
                .px(Measure::space(16.0))
                .py(Measure::space(8.0)),
        )
    }

    /// What is worth saying under a title, in one line. A sentence keeps its
    /// full stop only at the end of it.
    #[must_use]
    pub fn facts(said: impl IntoIterator<Item = String>) -> String {
        let said = said.into_iter().filter(|said| !said.is_empty());
        said.collect::<Vec<_>>().join(" · ").replace(". · ", " · ")
    }

    fn line(id: &'static str) -> ScrollArea {
        ScrollArea::across(id)
            .bar_outside(Self::UNDER)
            .items_center()
            .gap(Measure::space(12.0))
    }

    fn beside(line: impl IntoElement, buttons: Vec<AnyElement>) -> Div {
        div()
            .flex()
            .items_center()
            .gap(Measure::space(12.0))
            .flex_none()
            .min_h(Measure::control(32.0))
            .child(div().flex_1().min_w_0().child(line))
            .children(
                (!buttons.is_empty())
                    .then(|| div().flex().gap(Measure::space(8.0)).children(buttons)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_leaves_out_what_there_is_nothing_of() {
        let said = ["Running", "", "2 apps"].map(str::to_owned);
        assert_eq!(Frame::facts(said), "Running · 2 apps");
        assert_eq!(Frame::facts([String::new()]), "");
        let said = ["Theme and motion.", "Saved."].map(str::to_owned);
        assert_eq!(Frame::facts(said), "Theme and motion · Saved.");
    }
}
