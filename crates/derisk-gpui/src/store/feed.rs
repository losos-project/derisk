//! The feed's cards: a release, and the updates waiting.

use derisk_store::{App, Catalog, Page, When};
use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, StatefulInteractiveElement as _,
    Styled, div, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant};

use super::Store;
use crate::frame::Frame;

impl Store {
    /// One release in the feed, as a card: the app, its version and when,
    /// and its notes. A click opens the app's page.
    pub(super) fn news(
        &mut self,
        app: &App,
        list: &str,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let release = app
            .component
            .releases
            .iter()
            .find(|release| !release.development && !release.notes.is_empty())?;
        let when = release
            .timestamp
            .map(|at| When::ago(When::now(), at))
            .unwrap_or_default();
        let version = if release.version.is_empty() {
            "New release".to_owned()
        } else {
            format!("Version {}", release.version)
        };
        let line = if when.is_empty() {
            version
        } else {
            format!("{version} · {when}")
        };
        let icon = self.icon(app, 40.0, cx);
        let head = div().flex().items_center().gap(px(12.0)).child(icon).child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(app.component.name.clone()),
                )
                .child(Frame::note(cx, line)),
        );
        Some(
            Self::tappable(
                cx,
                Self::key(&["news", list, app.id()]),
                Page::App(app.id().to_owned()),
            )
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(14.0))
            .child(head)
            .child(Self::notes(cx, &release.notes, 4))
            .into_any_element(),
        )
    }

    /// The updates waiting, in a card with Update all over it.
    pub(super) fn updates_section(
        &mut self,
        catalog: &Catalog,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ids = self.model.updates.clone();
        let idle = self.model.doing.is_none();
        let waiting = match ids.len() {
            1 => "1 app has an update waiting".to_owned(),
            n => format!("{n} apps have an update waiting"),
        };
        let mut card = Frame::card(cx)
            .flex()
            .flex_col()
            .gap(px(10.0))
            .p(px(14.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(div().flex_1().child(Frame::note(cx, waiting)))
                    .child(
                        Button::new("Update all")
                            .enabled(idle)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.model.update(None);
                                cx.notify();
                            })),
                    ),
            );
        for id in ids {
            let app = catalog.get(&id);
            let name = app.map_or_else(|| id.clone(), |app| app.component.name.clone());
            let icon = app.map(|app| self.icon(app, 32.0, cx));
            let (open, update) = (id.clone(), (id.clone(), name.clone()));
            card = card.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .children(icon)
                    .child(div().flex_1().min_w_0().child(
                        Self::link(cx, Self::key(&["updating", &id]), name).on_click(cx.listener(
                            move |this, _, _, cx| {
                                this.go(Page::App(open.clone()), cx);
                            },
                        )),
                    ))
                    .child(
                        Button::new("Update")
                            .id(Self::key(&["update", &id]))
                            .variant(ButtonVariant::Outline)
                            .enabled(idle)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.model.update_named(&update.0, &update.1);
                                cx.notify();
                            })),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(Frame::subheading(cx, "Updates"))
            .child(card)
            .into_any_element()
    }
}
