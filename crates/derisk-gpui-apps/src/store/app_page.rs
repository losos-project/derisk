//! One app's page: what it is, what people think of it, what is new in it,
//! and the facts about it.

use derisk_store::{App, Page, category};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    pub(super) fn app_page(&mut self, id: &str, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let known = self.model.apps().get(id).cloned();
        let (title, by) = match &known {
            Some(app) => {
                let mut by = app.component.developer.clone();
                if let Some(source) = app.source() {
                    if !by.is_empty() {
                        by.push_str(" · ");
                    }
                    by.push_str(source.name());
                }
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
            (_, Some(app)) => self.app_sections(&app, phone, cx),
            (None, None) => self.pending(cx),
            (Some(_), None) => Self::message(
                cx,
                "No such app",
                format!("{id} is not in Flathub's catalogue."),
            ),
        };
        self.shell(phone, &title, &by, None, body, cx)
    }

    fn app_sections(&mut self, app: &App, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let id = app.id().to_owned();
        // Reviews are GNOME's, of Flathub's apps.
        let flathub = app.offer().is_none();
        if flathub {
            self.model.ask_reviews(&id);
            self.model.ask_facts(app);
        } else {
            self.model.ask_more(&id);
        }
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
                    .children(self.choices(&id, cx))
                    .child(actions)
                    .children(self.trial(app))
                    .children(flathub.then(|| Self::kinds(app, cx))),
            );
        let mut page = Self::scroller(Self::key(&["app", &id]))
            .child(top)
            .children(self.screens(app, phone, cx));
        // Its release notes come later: they are for those who know it.
        if !app.component.description.is_empty() {
            page = page.child(Frame::subheading(cx, "About")).child(
                Frame::card(cx).p(px(14.0)).child(Self::notes(
                    cx,
                    &app.component.description,
                    usize::MAX,
                )),
            );
        }
        if flathub {
            page = page
                .child(Frame::subheading(cx, "Ratings and reviews"))
                .child(self.reviews_card(&id, cx));
        }
        page = page
            .children(self.whats_new(app, cx))
            .children(self.permissions(app, cx))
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
}
