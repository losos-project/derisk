//! The box over the listing, for a path to go to or a filter.

use gpui::{Context, Focusable as _, IntoElement, div, prelude::*, px};
use mcsapi_components_gpui::Input;

use super::Files;

impl Files {
    /// The box. A click into it selects the path, so that typing replaces
    /// it; the next click puts the cursor in it as usual.
    pub(super) fn location_box(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .id("location")
            .flex_1()
            .min_w(px(160.0))
            .child(Input::new(&self.location))
            .capture_any_mouse_down(cx.listener(|this, _, window, cx| {
                this.location_entered = !this.location.focus_handle(cx).is_focused(window);
            }))
            .on_click(cx.listener(|this, _, window, cx| {
                if std::mem::take(&mut this.location_entered)
                    && let Ok(all) = cx.build_action("mcsapi_text_input::SelectAll", None)
                {
                    window.dispatch_action(all, cx);
                }
            }))
    }
}
