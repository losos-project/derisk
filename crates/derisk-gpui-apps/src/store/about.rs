//! What an app says of itself, on its page.

use derisk_gpui_kit::frame::Frame;
use derisk_store::{App, appstream::Block};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant};

use super::Store;

impl Store {
    /// The first paragraph of its description, with the rest to unfold.
    pub(super) fn about(&self, app: &App, cx: &mut Context<Self>) -> Option<AnyElement> {
        let all = app.component.about();
        if all.is_empty() {
            return None;
        }
        let opening = Block::opening(all);
        let shown = if self.unfolded { all.len() } else { opening };
        let more = (all.len() > opening).then(|| {
            let label = if self.unfolded {
                t!("Show less")
            } else {
                t!("Show more")
            };
            let button = Button::new(label)
                .id("about-more")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.unfolded = !this.unfolded;
                    cx.notify();
                }));
            div().flex().child(button)
        });
        let about = Frame::group()
            .child(Frame::subheading(cx, t!("About")))
            .child(Self::notes(cx, &all[..shown], usize::MAX))
            .children(more);
        Some(about.into_any_element())
    }
}
