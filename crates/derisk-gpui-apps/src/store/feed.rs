//! The feed: a release, and the updates waiting.

use derisk_store::{App, Page, When};
use derisk_words::t;
use gpui::{AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Measure};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    /// One release in the feed: the app, its version and when,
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
            .map_or_default(|at| When::ago(When::now(), at));
        let version = if release.version.is_empty() {
            t!("New release").to_owned()
        } else {
            t!("Version %{version}", version = release.version)
        };
        let line = if when.is_empty() {
            version
        } else {
            format!("{version} · {when}")
        };
        let icon = self.icon(app, 40.0, cx);
        let head = div()
            .flex()
            .items_center()
            .gap(Measure::space(12.0))
            .child(icon)
            .child(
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
            .gap(Measure::space(8.0))
            .p(Measure::space(10.0))
            .child(head)
            .child(Self::notes(cx, &release.notes, 4))
            .into_any_element(),
        )
    }

    /// The updates waiting, under Update all.
    pub(super) fn updates_section(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let known = self.model.apps();
        let ids = self.model.updates.clone();
        let idle = self.model.doing.is_none();
        let waiting = match ids.len() {
            1 => t!("1 app has an update waiting").to_owned(),
            n => t!("%{n} apps have an update waiting", n),
        };
        // For one app its own button does the same.
        let all = (ids.len() > 1).then(|| {
            Button::new(t!("Update all"))
                .enabled(idle)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.update(None);
                    cx.notify();
                }))
        });
        let mut list = Frame::group().gap(Measure::space(10.0)).child(
            div()
                .flex()
                .items_center()
                .child(div().flex_1().child(Frame::subheading(cx, waiting)))
                .children(all),
        );
        // The only one stands open: there is no Update all over it.
        let only = ids.len() == 1;
        for id in ids {
            let name = self.model.name(&id);
            let icon = known.get(&id).map(|app| self.icon(app, 32.0, cx));
            let (open, update) = (id.clone(), id.clone());
            let head = div()
                .flex()
                .items_center()
                .gap(Measure::space(10.0))
                .py(Measure::space(4.0))
                .children(icon)
                .child(div().flex_1().min_w_0().truncate().child(name.clone()));
            let update = Button::new(t!("Update"))
                .id(Self::key(&["update", &id]))
                .variant(ButtonVariant::Outline)
                .enabled(idle)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.update(Some(&update));
                    cx.notify();
                }));
            let details = Button::new(t!("Details"))
                .id(Self::key(&["details", &id]))
                .variant(ButtonVariant::Ghost)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.go(Page::App(open.clone()), cx);
                }));
            let app = Frame::actions(Self::key(&["updating", &id]), name, [update, details]);
            list = list.child(app.header(head).default_open(only));
        }
        list.into_any_element()
    }
}
