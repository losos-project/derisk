//! The About page.

use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement};

use crate::SettingsWindow;

impl SettingsWindow {
    pub(super) fn about(&self, _cx: &mut Context<Self>) -> AnyElement {
        let file = self.app.path().map_or_else(
            || t!("Not available").to_owned(),
            |path| path.display().to_string(),
        );
        Self::rows(vec![
            self.row(t!("derisk Settings"), env!("CARGO_PKG_VERSION")),
            self.row(t!("Settings file"), file),
            self.row(t!("License"), env!("CARGO_PKG_LICENSE")),
        ])
        .into_any_element()
    }
}
