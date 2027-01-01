//! The installed apps, and the updates waiting for them.

use derisk_store::Page;
use derisk_words::{Words, mark, t};
use gpui::{AnyElement, App, Context, FontWeight, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::Measure;

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    pub(super) fn installed(&mut self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let known = self.model.apps();
        let mut apps: Vec<_> = self.model.installed.values().cloned().collect();
        apps.retain(|item| !item.comes_with_the_system());
        apps.sort_by_cached_key(|item| self.model.name(&item.id).to_lowercase());
        let count = match apps.len() {
            0 => String::new(),
            1 => t!("1 app").to_owned(),
            n => t!("%{n} apps", n),
        };
        let mut page = Self::scroller("installed").children(self.unknown(cx));
        if !self.model.updates.is_empty() {
            page = page.child(self.updates_section(cx));
            // Those are listed there already.
            apps.retain(|item| !self.model.updates.contains(&item.id));
            if apps.is_empty() {
                let body = page.into_any_element();
                return self.shell(phone, t!("Installed"), &count, None, body, cx);
            }
            page = page.child(Frame::subheading(cx, t!("Other apps")));
        }
        let mut list = Frame::group().gap(px(2.0));
        if apps.is_empty() {
            list = list.child(match &self.model.installed_error {
                _ if self.model.doing.is_some() => Frame::empty(cx, t!("Looking…"), ""),
                Some(why) => Frame::empty(cx, Words::of(Self::UNLISTED), why.clone()),
                None => Frame::empty(cx, t!("No apps yet"), ""),
            });
        }
        for item in apps {
            let name = self.model.name(&item.id);
            let icon = known.get(&item.id).map(|app| self.icon(app, 40.0, cx));
            let version = if item.version.is_empty() {
                item.branch.clone()
            } else {
                item.version.clone()
            };
            let name = div()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .child(name);
            let words = div().flex_1().min_w_0().child(name);
            let id = Self::key(&["installed", &item.id]);
            list = list.child(
                Self::tappable(cx, id, Page::App(item.id.clone()))
                    .flex()
                    .items_center()
                    .gap(Measure::space(12.0))
                    .px(Measure::space(10.0))
                    .py(Measure::space(6.0))
                    .children(icon)
                    .child(words.child(Frame::note(cx, version))),
            );
        }
        let body = page.child(list).into_any_element();
        self.shell(phone, t!("Installed"), &count, None, body, cx)
    }

    const UNLISTED: &str = mark!("The installed apps could not be listed");

    /// What could not be found out about the apps below, and why.
    fn unknown(&self, cx: &App) -> Option<AnyElement> {
        // With no apps to show, the page says why in their place.
        let unlisted = self.model.installed_error.as_ref();
        let unlisted = unlisted.filter(|_| !self.model.installed.is_empty());
        let unchecked = self.model.updates_error.as_ref();
        let lines: Vec<_> = [
            (Words::of(Self::UNLISTED), unlisted),
            (t!("Updates could not be checked"), unchecked),
        ]
        .into_iter()
        .filter_map(|(what, why)| Some(Frame::note(cx, format!("{what}. {}", why?))))
        .collect();
        (!lines.is_empty()).then(|| Frame::group().children(lines).into_any_element())
    }
}
