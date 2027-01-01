//! The Network page in a browser, which has no network to set up.

use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement};

use crate::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn network(cx: &mut Context<Self>) -> AnyElement {
        Frame::note(
            cx,
            t!("A browser connects to the network for you; there is nothing to set up here."),
        )
        .into_any_element()
    }
}
