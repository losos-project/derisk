//! A category with its sections, and what a search found.

use derisk_store::{Category, category};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant};

use super::Store;
use crate::frame::Frame;

impl Store {
    pub(super) fn category(
        &mut self,
        category: Category,
        section: Option<&str>,
        phone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let count = self
            .model
            .catalog
            .as_ref()
            .map(|catalog| Self::apps(catalog.count(category)))
            .unwrap_or_default();
        let body = match self.model.catalog.clone() {
            None => self.pending(cx),
            Some(catalog) => {
                let sections = catalog.sections(category, 3);
                let ids: Vec<String> = catalog
                    .in_category(category, section)
                    .map(|app| app.id().to_owned())
                    .collect();
                let list = Self::key(&["category", category.name(), section.unwrap_or_default()]);
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .children(Self::sections(category, section, &sections, cx))
                    .child(Self::grid(list, ids, phone, window, cx))
                    .into_any_element()
            }
        };
        self.shell(phone, category.name(), &count, body, cx)
    }

    /// The row of a category's sections, which replace each other rather
    /// than stacking up Back.
    fn sections(
        category: Category,
        shown: Option<&str>,
        sections: &[(String, usize)],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if sections.is_empty() {
            return None;
        }
        let chip = |cx: &mut Context<Self>, label: String, section: Option<String>| {
            let on = shown == section.as_deref();
            let id = Self::key(&["section", section.as_deref().unwrap_or("all")]);
            Button::new(label)
                .id(id)
                .size(ButtonSize::Sm)
                .variant(if on {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Outline
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.section(category, section.clone());
                    cx.notify();
                }))
                .into_any_element()
        };
        let mut chips = vec![chip(cx, "All".to_owned(), None)];
        for (name, count) in sections {
            let label = format!("{} ({count})", category::section_name(name));
            chips.push(chip(cx, label, Some(name.clone())));
        }
        Some(
            div()
                .flex()
                .flex_wrap()
                .gap(px(6.0))
                .children(chips)
                .into_any_element(),
        )
    }

    /// What the search field found, in place of the page.
    pub(super) fn results(
        &mut self,
        phone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let words = self.model.query.trim().to_owned();
        let ids = self.model.found();
        let shown = format!("{} match “{words}”", Self::apps(ids.len()));
        let body = if self.model.catalog.is_none() {
            self.pending(cx)
        } else if ids.is_empty() {
            Frame::card(cx)
                .child(Frame::empty(
                    cx,
                    "No apps found",
                    format!("Nothing on Flathub matches “{words}”."),
                ))
                .into_any_element()
        } else {
            Self::grid("results".into(), ids, phone, window, cx)
        };
        self.shell(phone, "Search", &shown, body, cx)
    }
}
