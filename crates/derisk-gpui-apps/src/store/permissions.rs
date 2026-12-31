//! What an app may do outside its sandbox, on its page.

use derisk_store::App;
use gpui::{AnyElement, Context, IntoElement, ParentElement, div};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    /// The heading and the list, once flatpak has said.
    pub(super) fn permissions(&self, app: &App, cx: &mut Context<Self>) -> Option<AnyElement> {
        let all = &self.model.facts_of(app)?.permissions;
        let mut part = Frame::group().child(Frame::subheading(cx, "Permissions"));
        if all.is_empty() {
            part = part.child("Nothing outside its sandbox");
        }
        let words = all.iter().map(|one| div().child(one.words()));
        Some(part.children(words).into_any_element())
    }
}
