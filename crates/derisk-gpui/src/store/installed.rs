//! The installed apps, and the updates waiting for them.

use derisk_store::Page;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled, div,
    px,
};
use mcsapi_components_gpui::Tokens;

use super::Store;
use crate::frame::Frame;

impl Store {
    pub(super) fn installed(&mut self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let catalog = self.model.catalog.clone().unwrap_or_default();
        let title = match self.model.machine() {
            Some(machine) => format!("Installed in {machine}"),
            None => "Installed".to_owned(),
        };
        let count = match self.model.installed.len() {
            0 => String::new(),
            1 => "1 app from Flathub".to_owned(),
            n => format!("{n} apps from Flathub"),
        };
        let mut page = Self::scroller("installed");
        if !self.model.updates.is_empty() {
            page = page
                .child(self.updates_section(&catalog, cx))
                .child(Frame::subheading(cx, "Your apps"));
        }
        let mut apps: Vec<_> = self.model.installed.values().cloned().collect();
        apps.sort_by_cached_key(|item| self.model.name(&item.id).to_lowercase());
        let mut card = Frame::card(cx).flex().flex_col().gap(px(10.0)).p(px(14.0));
        if apps.is_empty() {
            card = card.child(if self.model.doing.is_some() {
                Frame::empty(cx, "Looking…", "")
            } else {
                Frame::empty(cx, "No apps from Flathub yet", "Explore finds some.")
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
        self.shell(phone, &title, &count, None, body, cx)
    }
}
