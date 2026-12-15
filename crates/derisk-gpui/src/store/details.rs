//! The facts about an app: its ID, licence, where it is installed, and the
//! links its developers give.

use derisk_store::{App, flatpak::Installed, link_name, open_link};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled, div,
    px,
};
use mcsapi_components_gpui::Tokens;

use super::Store;
use crate::frame::Frame;

impl Store {
    pub(super) fn details(
        &self,
        app: &App,
        installed: Option<&Installed>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut rows = vec![
            ("App ID", app.component.id.clone()),
            ("Licence", app.component.license.clone()),
        ];
        if let Some(installed) = installed {
            rows.push(("Installed", installed.version.clone()));
            rows.push((
                "Where",
                match self.model.machine() {
                    Some(machine) => format!("In the {machine} machine"),
                    None if installed.installation == "user" => "For you".to_owned(),
                    None => "For everyone on this computer".to_owned(),
                },
            ));
        }
        let t = Tokens::get(cx);
        let rows = rows
            .into_iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(label, value)| {
                div()
                    .flex()
                    .gap(px(16.0))
                    .child(div().w(px(110.0)).flex_none().child(label))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_color(t.muted_foreground)
                            .child(value),
                    )
            });
        let links: Vec<_> = app
            .component
            .urls
            .iter()
            .filter_map(|(kind, url)| Some((link_name(kind)?, url.clone())))
            .map(|(name, url)| {
                Self::link(cx, Self::key(&["link", app.id(), name]), name)
                    .on_click(move |_, _, _| open_link(&url))
            })
            .collect();
        Frame::card(cx)
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(14.0))
            .children(rows)
            .children((!links.is_empty()).then(|| {
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(14.0))
                    .pt(px(6.0))
                    .children(links)
            }))
            .into_any_element()
    }
}
