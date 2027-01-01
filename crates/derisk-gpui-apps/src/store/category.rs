//! A category with its sections, and what a search found.

use derisk_store::{Category, Platform, category};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant};

use super::Store;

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
        let (above, body) = match self.model.catalog.clone() {
            None => (None, self.pending(cx)),
            Some(catalog) => {
                let sections = catalog.sections(category, 3);
                let ids: Vec<String> = catalog
                    .in_category(category, section)
                    .map(|app| app.id().to_owned())
                    .collect();
                let list = Self::key(&["category", category.name(), section.unwrap_or_default()]);
                (
                    Self::sections(category, section, &sections, cx),
                    Self::grid(list, ids, phone, window, cx),
                )
            }
        };
        self.shell(phone, category.name(), &count, above, body, cx)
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
        let mut chips = vec![chip(cx, t!("All").to_owned(), None)];
        for (name, count) in sections {
            let label = format!("{} ({count})", category::section_name(name));
            chips.push(chip(cx, label, Some(name.clone())));
        }
        Some(
            div()
                .flex_none()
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
        let shown = t!(
            "%{count} match “%{words}”",
            count = Self::apps(ids.len()),
            words
        );
        let title = self.model.platform().map_or(t!("Search"), Platform::name);
        let body = if ids.is_empty() && self.model.catalog.is_none() {
            self.pending(cx)
        } else if ids.is_empty() && self.model.waits() {
            Self::busy(t!("Searching").to_owned())
        } else if ids.is_empty() && self.model.refused() {
            // The line above says who refused, and why.
            Self::scroller("refused").into_any_element()
        } else if ids.is_empty() {
            Self::message(
                cx,
                t!("No apps found"),
                t!("Nothing matches “%{words}”.", words),
            )
        } else {
            // By its words, so that a new search starts at the top.
            Self::grid(Self::key(&["results", &words]), ids, phone, window, cx)
        };
        let above = self.asking(cx);
        self.shell(phone, title, &shown, above, body, cx)
    }
}
