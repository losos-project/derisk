//! One app's page: what it is, what people think of it, what is new in it,
//! and the facts about it.

use derisk_store::{App, Page, category};
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    pub(super) fn app_page(&mut self, id: &str, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let known = self
            .model
            .catalog
            .as_ref()
            .and_then(|catalog| catalog.get(id))
            .cloned();
        let (title, by) = match &known {
            Some(app) => {
                let mut by = app.component.developer.clone();
                if app.component.verified {
                    by.push_str(if by.is_empty() {
                        "✔ Verified"
                    } else {
                        " · ✔ Verified"
                    });
                }
                (app.component.name.clone(), by)
            }
            None => (id.to_owned(), String::new()),
        };
        let body = match (&self.model.catalog, known) {
            (_, None) if self.model.installed.contains_key(id) => self.unlisted(id, cx),
            (None, _) => self.pending(cx),
            (Some(_), None) => Self::message(
                cx,
                "No such app",
                format!("{id} is not in Flathub's catalogue."),
            ),
            (Some(_), Some(app)) => self.app_sections(&app, phone, cx),
        };
        self.shell(phone, &title, &by, None, body, cx)
    }

    fn app_sections(&mut self, app: &App, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let id = app.id().to_owned();
        self.model.ask_reviews(&id);
        let icon = self.icon(app, if phone { 64.0 } else { 96.0 }, cx);
        let actions = self.actions(&id, cx);
        let top = Frame::card(cx)
            .flex()
            .gap(px(16.0))
            .p(px(16.0))
            .child(icon)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(app.component.summary.clone())
                    .child(actions)
                    .child(Self::kinds(app, cx)),
            );
        let mut page = Self::scroller(Self::key(&["app", &id])).child(top);
        // What the app is and what people think of it come first; its
        // release notes are for those who already know it.
        if !app.component.description.is_empty() {
            page = page.child(Frame::subheading(cx, "About")).child(
                Frame::card(cx).p(px(14.0)).child(Self::notes(
                    cx,
                    &app.component.description,
                    usize::MAX,
                )),
            );
        }
        page = page
            .child(Frame::subheading(cx, "Ratings and reviews"))
            .child(self.reviews_card(&id, cx))
            .children(self.whats_new(app, cx))
            .child(Frame::subheading(cx, "Details"))
            .child(self.details(&id, Some(app), cx));
        page.into_any_element()
    }

    /// An installed app the catalogue does not list, or there is no
    /// catalogue to: what flatpak knows of it, and what can be done to it.
    fn unlisted(&mut self, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let why = match (&self.model.catalog, &self.model.catalog_error) {
            (Some(_), _) => "It is not on Flathub, or no longer.".to_owned(),
            (None, Some(error)) => format!("Flathub's catalogue could not be read. {error}"),
            (None, None) => "Flathub's catalogue is not here yet.".to_owned(),
        };
        let top = Frame::card(cx)
            .flex()
            .flex_col()
            .gap(px(10.0))
            .p(px(16.0))
            .child(Frame::note(cx, why))
            .child(self.actions(id, cx));
        Self::scroller(Self::key(&["app", id]))
            .child(top)
            .child(Frame::subheading(cx, "Details"))
            .child(self.details(id, None, cx))
            .into_any_element()
    }

    /// The categories the app is in, and their sections, to open.
    fn kinds(app: &App, cx: &mut Context<Self>) -> AnyElement {
        let mut chips: Vec<AnyElement> = Vec::new();
        for &kind in &app.categories {
            let chip = |cx: &mut Context<Self>, label: &str, section: Option<String>| {
                let id = Self::key(&["kind", kind.name(), section.as_deref().unwrap_or("")]);
                Button::new(label.to_owned())
                    .id(id)
                    .size(ButtonSize::Sm)
                    .variant(if section.is_none() {
                        ButtonVariant::Outline
                    } else {
                        ButtonVariant::Ghost
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.go(Page::Category(kind, section.clone()), cx);
                    }))
                    .into_any_element()
            };
            chips.push(chip(cx, kind.name(), None));
            for section in category::sections(&app.component, kind) {
                chips.push(chip(
                    cx,
                    &category::section_name(section),
                    Some(section.to_owned()),
                ));
            }
        }
        div()
            .flex()
            .flex_wrap()
            .gap(px(6.0))
            .children(chips)
            .into_any_element()
    }

    /// The latest release, with the earlier ones to unfold under it.
    fn whats_new(&mut self, app: &App, cx: &mut Context<Self>) -> Option<AnyElement> {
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
