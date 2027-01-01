//! What is new in an app, on its page.

use derisk_store::App;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    /// The latest release, with the earlier ones to unfold under it.
    pub(super) fn whats_new(&mut self, app: &App, cx: &mut Context<Self>) -> Option<AnyElement> {
        let releases: Vec<_> = app
            .component
            .releases
            .iter()
            .filter(|release| !release.development)
            .collect();
        let (latest, earlier) = releases.split_first()?;
        let id = app.id().to_owned();
        let mut part = Frame::group()
            .child(Frame::subheading(cx, t!("What's new")))
            .child(Self::release(cx, latest));
        if !earlier.is_empty() {
            let open = self.earlier.contains(&id);
            let label = if open {
                t!("Hide earlier releases").to_owned()
            } else {
                t!("Earlier releases (%{count})", count = earlier.len())
            };
            let toggle = id.clone();
            part = part.child(
                div().flex().child(
                    Button::new(label)
                        .id(SharedString::from(format!("earlier-{id}")))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.earlier.remove(&toggle) {
                                this.earlier.insert(toggle.clone());
                            }
                            cx.notify();
                        })),
                ),
            );
            if open {
                for release in earlier {
                    part = part.child(Self::release(cx, release));
                }
            }
        }
        Some(part.into_any_element())
    }
}
