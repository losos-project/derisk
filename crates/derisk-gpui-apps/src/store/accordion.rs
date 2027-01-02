//! The accordions of the sidebar: a category with its sections, and another
//! system with the categories of its apps.

use derisk_store::{Catalog, Category, Page, Platform, Shelves, category};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, StatefulInteractiveElement as _};

use super::Store;

/// A page under another in the sidebar.
pub(super) struct Part {
    icon: &'static str,
    label: String,
    /// How many apps it has.
    count: usize,
    page: Page,
}

impl Part {
    /// The icon of all that an accordion has.
    const fn all() -> &'static str {
        "view-list-bullet"
    }

    /// The sections of `category`, after all of it.
    pub(super) fn of_category(catalog: &Catalog, category: Category) -> Vec<Self> {
        let all = Self {
            icon: Self::all(),
            label: t!("All").to_owned(),
            count: catalog.count(category),
            page: Page::Category(category, None),
        };
        let sections = catalog.sections(category, Store::few()).iter();
        let sections = sections.map(|(name, count)| Self {
            icon: Category::section_icon(name),
            label: category::section_name(name),
            count: *count,
            page: Page::Category(category, Some(name.clone())),
        });
        std::iter::once(all).chain(sections).collect()
    }

    /// The categories `platform` has apps in, after all of them.
    pub(super) fn of_platform(shelves: &Shelves, platform: Platform) -> Vec<Self> {
        let all = Self {
            icon: Self::all(),
            label: t!("All").to_owned(),
            count: shelves.of(platform, None).count(),
            page: Page::Platform(platform, None),
        };
        let kinds = shelves.categories(platform).into_iter();
        let kinds = kinds.map(|(kind, count)| Self {
            icon: kind.icon(),
            label: kind.name().to_owned(),
            count,
            page: Page::Platform(platform, Some(kind)),
        });
        std::iter::once(all).chain(kinds).collect()
    }
}

impl Store {
    /// A section with fewer apps than this is not listed.
    pub(super) const fn few() -> usize {
        3
    }

    /// The entry of `whole` and, once it is unfolded, those of its `parts`.
    pub(super) fn accordion(
        &self,
        icon: &str,
        name: &str,
        whole: Page,
        parts: impl FnOnce() -> Vec<Part>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let unfolded = self.listed.contains(&whole);
        let open = !unfolded && self.shows_part_of(&whole);
        let parts = if unfolded { parts() } else { Vec::new() };
        let header = self
            .sidebar
            .accordion(cx, &self.glyphs, icon, name, unfolded, open)
            .on_click(cx.listener(move |this, _, _, cx| this.turn_over(&whole, cx)))
            .into_any_element();
        let mut entries = vec![header];
        entries.extend(parts.into_iter().map(|part| self.part(name, part, cx)));
        entries
    }

    fn part(&self, of: &str, part: Part, cx: &mut Context<Self>) -> AnyElement {
        let Part {
            icon,
            label,
            count,
            page,
        } = part;
        let open = self.shows(&page);
        let id = Self::key(&["part", of, &label]);
        let icon = self.glyphs.entry(icon, cx);
        let entry = self.sidebar.part(cx, id, icon, &label, count, open);
        // The bar of a narrow window says what "All" is all of.
        if open && matches!(page, Page::Category(_, None) | Page::Platform(_, None)) {
            self.sidebar.at(of.to_owned());
        }
        entry
            .on_click(cx.listener(move |this, _, _, cx| this.go(page.clone(), cx)))
            .into_any_element()
    }

    /// Folds `whole`, or unfolds it and opens it unless a part of it is open.
    fn turn_over(&mut self, whole: &Page, cx: &mut Context<Self>) {
        if let Some(at) = self.listed.iter().position(|page| page == whole) {
            self.listed.remove(at);
        } else {
            self.listed.push(whole.clone());
            if !self.shows_part_of(whole) {
                self.go(whole.clone(), cx);
            }
        }
        cx.notify();
    }

    /// Whether `page` is what the window shows. A search replaces the page,
    /// but one on a system's page stays on it.
    pub(super) fn shows(&self, page: &Page) -> bool {
        self.model.page == *page && self.keeps_page()
    }

    fn shows_part_of(&self, whole: &Page) -> bool {
        self.model.page.is_beside(whole) && self.keeps_page()
    }

    fn keeps_page(&self) -> bool {
        self.model.platform().is_some() || !self.model.searching()
    }
}
