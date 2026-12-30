//! The installed apps, and the updates waiting for them.

use derisk_store::Page;
use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled,
    div, px,
};
use mcsapi_components_gpui::Tokens;

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    pub(super) fn installed(&mut self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let catalog = self.model.catalog.clone().unwrap_or_default();
        let mut apps: Vec<_> = self.model.installed.values().cloned().collect();
        apps.retain(|item| !item.comes_with_the_system());
        apps.sort_by_cached_key(|item| self.model.name(&item.id).to_lowercase());
        let count = match apps.len() {
            0 => String::new(),
            1 => "1 app from Flathub".to_owned(),
            n => format!("{n} apps from Flathub"),
        };
        let mut page = Self::scroller("installed").children(self.unknown(cx));
        if !self.model.updates.is_empty() {
            page = page
                .child(self.updates_section(&catalog, cx))
                .child(Frame::subheading(cx, "Your apps"));
        }
        let mut card = Frame::card(cx).flex().flex_col().gap(px(10.0)).p(px(14.0));
        if apps.is_empty() {
            card = card.child(match &self.model.installed_error {
                _ if self.model.doing.is_some() => Frame::empty(cx, "Looking…", ""),
                Some(why) => Frame::empty(cx, Self::UNLISTED, why.clone()),
                None => Frame::empty(cx, "No apps from Flathub yet", "Explore finds some."),
            });
        }
        for item in apps {
            let name = self.model.name(&item.id);
            let icon = match catalog.get(&item.id) {
                Some(app) => self.icon(app, 40.0, cx),
                None => div()
                    .size(px(40.0))
                    .flex_none()
                    .rounded(px(8.0))
                    .bg(t.field)
                    .into_any_element(),
            };
            let version = if item.version.is_empty() {
                item.branch.clone()
            } else {
                item.version.clone()
            };
            let id = item.id.clone();
            card = card.child(
                div().flex().items_center().gap(px(12.0)).child(icon).child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            Self::link(cx, Self::key(&["installed", &item.id]), name).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.go(Page::App(id.clone()), cx);
                                }),
                            ),
                        )
                        .child(Frame::note(cx, version)),
                ),
            );
        }
        let body = page.child(card).into_any_element();
        self.shell(phone, "Installed", &count, None, body, cx)
    }

    const UNLISTED: &str = "The installed apps could not be listed";

    /// What could not be found out about the apps below, and why.
    fn unknown(&self, cx: &App) -> Option<AnyElement> {
        // With no apps to show, the page says why in their place.
        let unlisted = self.model.installed_error.as_ref();
        let unlisted = unlisted.filter(|_| !self.model.installed.is_empty());
        let unchecked = self.model.updates_error.as_ref();
        let lines: Vec<_> = [
            (Self::UNLISTED, unlisted),
            ("Updates could not be checked", unchecked),
        ]
        .into_iter()
        .filter_map(|(what, why)| Some(Frame::note(cx, format!("{what}. {}", why?))))
        .collect();
        let card = Frame::card(cx).flex().flex_col().gap(px(8.0)).p(px(14.0));
        (!lines.is_empty()).then(|| card.children(lines).into_any_element())
    }
}
