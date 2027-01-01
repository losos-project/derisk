//! What the picker says over the screenshot: what to do, and the color under
//! the pointer.

use gpui::{Div, ParentElement, Pixels, Point, Size, Styled, div, px, rgb};
use mcsapi_components_gpui::{Measure, Tokens};

pub(super) struct Hint;

impl Hint {
    /// How far from the pointer the color stands, and the room it takes.
    const AWAY: f32 = 16.0;
    const ROOM: (f32, f32) = (120.0, 40.0);

    fn card(t: &Tokens) -> Div {
        div()
            .rounded(t.radius)
            .bg(t.card)
            .border_1()
            .border_color(t.border)
            .text_color(t.foreground)
    }

    /// `text` at the top of the screen, on more lines when it is narrow.
    pub(super) fn banner(t: &Tokens, text: String) -> Div {
        let card = Self::card(t)
            .min_w_0()
            .px(Measure::space(16.0))
            .py(Measure::space(10.0));
        div()
            .absolute()
            .top(px(24.0))
            .w_full()
            .px(Measure::space(16.0))
            .flex()
            .justify_center()
            .child(card.child(text))
    }

    /// The color `[r, g, b]` beside the pointer `at`, on the side of it where
    /// a window of `view` size has room.
    pub(super) fn color(
        t: &Tokens,
        at: Point<Pixels>,
        view: Size<Pixels>,
        [r, g, b]: [u8; 3],
    ) -> Div {
        let swatch = div()
            .size(px(24.0))
            .rounded(t.radius)
            .border_1()
            .border_color(t.border)
            .bg(rgb(u32::from_be_bytes([0, r, g, b])));
        Self::card(t)
            .absolute()
            .left(Self::beside(at.x, view.width, Self::ROOM.0))
            .top(Self::beside(at.y, view.height, Self::ROOM.1))
            .flex()
            .gap(Measure::space(8.0))
            .items_center()
            .p(Measure::space(6.0))
            .child(swatch)
            .child(format!("#{r:02x}{g:02x}{b:02x}"))
    }

    /// Where something `long` starts beside `at` in a window `view` long.
    fn beside(at: Pixels, view: Pixels, long: f32) -> Pixels {
        if at + px(Self::AWAY + long) > view {
            at - px(Self::AWAY + long)
        } else {
            at + px(Self::AWAY)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Hint;
    use gpui::px;

    #[test]
    fn the_color_stays_on_the_screen() {
        assert_eq!(Hint::beside(px(100.0), px(636.0), 120.0), px(116.0));
        assert_eq!(Hint::beside(px(600.0), px(636.0), 120.0), px(464.0));
    }
}
