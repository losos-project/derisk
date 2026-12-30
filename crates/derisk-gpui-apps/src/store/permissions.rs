//! What an app may do outside its sandbox, on its page.

use derisk_store::App;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    /// The heading and the card, once flatpak has said.
    pub(super) fn permissions(&self, app: &App, cx: &mut Context<Self>) -> Option<AnyElement> {
        let all = &self.model.facts_of(app)?.permissions;
        let mut card = Frame::card(cx).flex().flex_col().gap(px(8.0)).p(px(14.0));
        if all.is_empty() {
            card = card.child("Nothing outside its sandbox");
        }
        let card = card.children(all.iter().map(|one| div().child(one.words())));
        let part = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(Frame::subheading(cx, "Permissions"))
            .child(card);
        Some(part.into_any_element())
    }
}
