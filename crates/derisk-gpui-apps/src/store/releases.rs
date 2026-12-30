//! What is new in an app, on its page.

use derisk_store::App;
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div, px};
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
        let mut card = Frame::card(cx)
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(14.0))
            .child(Self::release(cx, latest));
        if !earlier.is_empty() {
            let open = self.earlier.contains(&id);
            let label = if open {
                "Hide earlier releases".to_owned()
            } else {
                format!("Earlier releases ({})", earlier.len())
            };
            let toggle = id.clone();
            card = card.child(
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
                    card = card.child(Self::release(cx, release));
                }
            }
        }
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(Frame::subheading(cx, "What's new"))
                .child(card)
                .into_any_element(),
        )
    }
}
