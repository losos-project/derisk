//! What the backend printed, with the newest line in view.

use gpui::{
    App, Div, InteractiveElement as _, ParentElement as _, ScrollHandle,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use mcsapi_components_gpui::Tokens;

use crate::frame::Frame;

/// The output's place on the page.
#[derive(Default)]
pub struct Log {
    scroll: ScrollHandle,
}

impl Log {
    /// The lines. New ones come into view, as the last ones say why an
    /// install failed, unless someone has scrolled up to read.
    pub fn view(&self, lines: &[String], cx: &App) -> Div {
        if self.at_the_end() {
            self.scroll.scroll_to_bottom();
        }
        let (mono, _) = Frame::monospace(cx);
        let lines = lines.iter().map(|line| div().child(line.clone()));
        div().flex_1().min_h(px(80.0)).child(
            div()
                .id("install-log")
                .size_full()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .font_family(mono)
                .text_size(px(12.0))
                .text_color(Tokens::get(cx).muted_foreground)
                .children(lines),
        )
    }

    /// Whether the last line was in view when it was last drawn.
    fn at_the_end(&self) -> bool {
        self.scroll.offset().y <= px(1.0) - self.scroll.max_offset().y
    }
}
