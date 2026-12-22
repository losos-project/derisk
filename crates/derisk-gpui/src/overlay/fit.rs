//! Making an overlay's window as large as what is in it.

use gpui::{IntoElement, Styled, canvas, px, size};

/// The last child of an overlay's content.
pub struct Fit;

impl Fit {
    /// Gives the window the size of the element this fills and `padding`
    /// around it. Once it is drawn at that size the window's title becomes
    /// `title`, so the session shows no picture of the wrong size.
    pub fn around(padding: f32, title: impl Fn() -> String + 'static) -> impl IntoElement {
        canvas(
            move |bounds, window, cx| {
                let height = bounds.size.height + px(2.0 * padding);
                let width = bounds.size.width + px(2.0 * padding);
                let now = window.viewport_size();
                if (now.height - height).abs() > px(0.5) || (now.width - width).abs() > px(0.5) {
                    window.resize(size(width, height));
                    return;
                }
                let title = title();
                if window.window_title() != title {
                    // Once this picture is out.
                    window.defer(cx, move |window, _| window.set_window_title(&title));
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_full()
    }
}
