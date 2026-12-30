//! The facts about an app: its ID, licence, where it is installed, and the
//! links its developers give.

use derisk_store::{App, Link, When};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled, div,
    px,
};
use mcsapi_components_gpui::Tokens;

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    pub(super) fn details(
        &self,
        id: &str,
        app: Option<&App>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let license = app.map(|app| app.component.license.clone());
        let offer = app.and_then(App::offer);
        let mut rows = vec![
            ("App ID", offer.map_or(id, |offer| &offer.id).to_owned()),
            ("Licence", license.unwrap_or_default()),
        ];
        let latest = app.and_then(App::latest);
        let version = latest.map(|release| release.version.clone());
        rows.push(("Version", version.unwrap_or_default()));
        rows.extend(app.map(|app| self.facts(app)).unwrap_or_default());
        if let Some(offer) = offer {
            let checksum = if offer.unchecked { "None given" } else { "" };
            rows.extend([
                ("System", offer.source.platform().name().to_owned()),
                ("From", offer.source.name().to_owned()),
                ("Price", offer.price.clone()),
                ("Checksum", checksum.to_owned()),
            ]);
        }
        if let Some(installed) = self.model.installed.get(id) {
            rows.push(("Installed", installed.version.clone()));
            rows.push((
                "Where",
                if installed.installation == "user" {
                    "For you".to_owned()
                } else {
                    "For everyone on this computer".to_owned()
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
            .map(|app| app.component.urls.as_slice())
            .unwrap_or_default()
            .iter()
            .filter_map(|(kind, url)| Some((Link::name(kind)?, url.clone())))
            .map(|(name, url)| {
                Self::link(cx, Self::key(&["link", id, name]), name)
                    .on_click(move |_, _, _| Link::open(&url))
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

    /// What Flathub and flatpak know of `app`: each with its name.
    fn facts(&self, app: &App) -> Vec<(&'static str, String)> {
        let mut rows = Vec::new();
        if let Some(facts) = self.model.facts_of(app) {
            rows.extend([
                ("Updated", facts.updated.map(When::date).unwrap_or_default()),
                ("Download size", facts.download.clone()),
                ("Installed size", facts.installed.clone()),
                ("Runtime", facts.runtime.clone()),
            ]);
        }
        let age = app.component.age.map(|age| match age {
            0 => "All ages".to_owned(),
            age => format!("{age} and over"),
        });
        rows.push(("Age", age.unwrap_or_default()));
        rows.push(("Verified as", app.component.verified_by.clone()));
        rows
    }
}
