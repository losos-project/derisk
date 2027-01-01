//! The Phones page in the browser demo, which has no phones to connect to.

use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, div};

use crate::SettingsWindow;

impl SettingsWindow {
    pub(super) fn phones(_: &mut Context<Self>) -> AnyElement {
        let line = t!("This computer cannot connect to phones.");
        div().child(line).into_any_element()
    }
}
