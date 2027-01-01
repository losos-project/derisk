//! Another system's apps, from the stores that list theirs.

use derisk_store::{Category, Page, Platform};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Measure};

use super::Store;

impl Store {
    pub(super) fn platform(
        &mut self,
        platform: Platform,
        category: Option<Category>,
        phone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shelves = self.model.stores.shelves.clone().unwrap_or_default();
        let entries = shelves.of(platform, category);
        let ids: Vec<String> = entries.map(|entry| entry.first().id().to_owned()).collect();
        let shown = category.map_or("", Category::name);
        let (count, body) = if ids.is_empty() {
            let why = if platform.is_listed() {
                t!("Its lists are not here yet.")
            } else {
                t!("The App Store has no list, only a search.")
            };
            let body = Self::message(cx, why, String::new());
            (String::new(), body)
        } else {
            let list = Self::key(&["platform", platform.name(), shown]);
            let count = Self::apps(ids.len());
            (count, Self::grid(list, ids, phone, window, cx))
        };
        let kinds = Self::platform_kinds(platform, category, &shelves.categories(platform), cx);
        let above = div()
            .flex()
            .flex_col()
            .gap(Measure::space(8.0))
            .children(self.asking(cx))
            .children(kinds)
            .into_any_element();
        self.shell(phone, platform.name(), &count, Some(above), body, cx)
    }

    /// The categories a system has apps in, which replace each other rather
    /// than stacking up Back.
    fn platform_kinds(
        platform: Platform,
        shown: Option<Category>,
        counts: &[(Category, usize)],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if counts.is_empty() {
            return None;
        }
        let all = std::iter::once((None, t!("All").to_owned()));
        let kinds = counts
            .iter()
            .map(|(kind, count)| (Some(*kind), format!("{} ({count})", kind.name())));
        let chips = all.chain(kinds).map(|(kind, label)| {
            Button::new(label)
                .id(Self::key(&["kind-of", kind.map_or("all", Category::name)]))
                .size(ButtonSize::Sm)
                .variant(if shown == kind {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Outline
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.page = Page::Platform(platform, kind);
                    cx.notify();
                }))
        });
        let row = div()
            .flex_none()
            .flex()
            .flex_wrap()
            .gap(Measure::space(6.0));
        Some(row.children(chips.collect::<Vec<_>>()).into_any_element())
    }
}
