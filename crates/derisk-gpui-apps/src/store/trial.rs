//! What came of testing an app, on its page.

use derisk_store::{App, Trial};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Badge, BadgeVariant};

use super::Store;

impl Store {
    /// Whether the app works, where the computer has the results.
    pub(super) fn trial(&self, app: &App) -> Option<AnyElement> {
        let trial = self.model.catalog.as_ref()?.trial(app)?;
        let variant = match trial {
            Trial::Works => BadgeVariant::Secondary,
            Trial::Problem(_) => BadgeVariant::Destructive,
            Trial::NotTested => BadgeVariant::Outline,
        };
        let badge = Badge::new(trial.told()).variant(variant);
        Some(div().flex().child(badge).into_any_element())
    }
}
