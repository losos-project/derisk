//! The About page.

use gpui::{AnyElement, Context, IntoElement};

use crate::settings::SettingsWindow;

impl SettingsWindow {
    pub(super) fn about(&self, _cx: &mut Context<Self>) -> AnyElement {
        let file = self.app.path().map_or_else(
            || "Not available".to_owned(),
            |path| path.display().to_string(),
        );
        Self::rows(vec![
            self.row("derisk Settings", env!("CARGO_PKG_VERSION")),
            self.row("Settings file", file),
            self.row("License", env!("CARGO_PKG_LICENSE")),
        ])
        .into_any_element()
    }
}
