//! The Network page in a browser, which has no network to set up.

use gpui::{AnyElement, Context, IntoElement};

use crate::{frame::Frame, settings::SettingsWindow};

impl SettingsWindow {
    pub(super) fn network(&mut self, cx: &mut Context<Self>) -> AnyElement {
        Frame::note(
            cx,
            "A browser connects to the network for you; there is nothing to set up here.",
        )
        .into_any_element()
    }
}
