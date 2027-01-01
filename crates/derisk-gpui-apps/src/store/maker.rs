//! Who made an app, under its name on its page.

use derisk_gpui_kit::say::Named as _;
use derisk_store::App;
use derisk_words::t;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement, Role, Styled, div,
};
use mcsapi_components_gpui::{Measure, Tokens};

use super::Store;

impl Store {
    /// The developer's name, with a check mark beside it once it is proven,
    /// and what the last order did.
    pub(super) fn maker(&self, app: &App, cx: &mut Context<Self>) -> Option<AnyElement> {
        let name = app.component.developer.clone();
        let done = self.done();
        if name.is_empty() {
            return (!done.is_empty()).then(|| div().child(done).into_any_element());
        }
        let ink = Tokens::get(cx).primary;
        let mark = app.component.verified.then(|| {
            div()
                .id("verified")
                .flex_none()
                .named(Role::Image, t!("Verified"))
                .child(self.glyphs.show("emblem-default", 14.0, ink))
        });
        let line = div()
            .flex()
            .items_center()
            .gap(Measure::space(5.0))
            .child(div().min_w_0().truncate().child(name))
            .children(mark)
            .children((!done.is_empty()).then(|| format!("· {done}")));
        Some(line.into_any_element())
    }
}
