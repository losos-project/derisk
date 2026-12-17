//! The forward button of a page.

use gpui::{App, ClickEvent, Window};

/// What a click on a page's button does.
pub(super) type Handler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The forward button: Next, Install, Restart.
pub struct Forward {
    pub(super) label: String,
    pub(super) enabled: bool,
    pub(super) destructive: bool,
    pub(super) on_click: Handler,
}

impl Forward {
    /// A button called `label` that runs `on_click`.
    pub fn new(
        label: impl Into<String>,
        enabled: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            enabled,
            destructive: false,
            on_click: Box::new(on_click),
        }
    }

    /// Draws it in the destructive colour, for what cannot be undone.
    #[must_use]
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }
}
