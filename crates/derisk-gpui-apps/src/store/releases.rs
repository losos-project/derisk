//! What is new in an app, on its page.

use derisk_store::App;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement};
use mcsapi_components_gpui::Collapsible;

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    /// The latest release, with the earlier ones to unfold under it.
    pub(super) fn whats_new(app: &App, cx: &Context<Self>) -> Option<AnyElement> {
        let releases: Vec<_> = app
            .component
            .releases
            .iter()
            .filter(|release| !release.development)
            .collect();
        let (latest, earlier) = releases.split_first()?;
        let mut part = Frame::group()
            .child(Frame::subheading(cx, t!("What's new")))
            .child(Self::release(cx, latest));
        if !earlier.is_empty() {
            let releases = earlier.iter().map(|release| Self::release(cx, release));
            part = part.child(
                Collapsible::new(format!("earlier-{}", app.id()), t!("Earlier releases"))
                    .detail(earlier.len().to_string())
                    .children(releases),
            );
        }
        Some(part.into_any_element())
    }
}
