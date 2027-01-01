//! The facts about an app: its ID, licence, where it is installed, and the
//! links its developers give.

use derisk_store::{App, Link, When};
use derisk_words::t;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled, div,
    px,
};
use mcsapi_components_gpui::Tokens;

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    pub(super) fn details(&self, id: &str, app: &App, cx: &mut Context<Self>) -> AnyElement {
        let offer = app.offer();
        let mut rows = vec![
            (t!("App ID"), offer.map_or(id, |offer| &offer.id).to_owned()),
            (t!("Licence"), app.component.license.clone()),
        ];
        // What's new has the version already, unless a newer one is on trial.
        let latest = app.latest().filter(|latest| app.newest() != Some(latest));
        let version = latest.map(|release| release.version.clone());
        rows.push((t!("Version"), version.unwrap_or_default()));
        rows.extend(self.facts(app));
        let remote = app.remote().map(|remote| remote.title.clone());
        rows.push((t!("From"), remote.unwrap_or_default()));
        if let Some(offer) = offer {
            let checksum = if offer.unchecked {
                t!("None given")
            } else {
                ""
            };
            // The choice above names the stores when there are several.
            let is_chosen = self.model.choices(id).len() > 1;
            let from = if is_chosen { "" } else { offer.source.name() };
            rows.extend([
                (t!("System"), offer.source.platform().name().to_owned()),
                (t!("From"), from.to_owned()),
                (t!("Price"), offer.price.clone()),
                (t!("Checksum"), checksum.to_owned()),
            ]);
        }
        if let Some(installed) = self.model.installed.get(id) {
            rows.push((t!("Installed"), installed.version.clone()));
            rows.push((
                t!("Where"),
                if installed.installation == "user" {
                    t!("For you").to_owned()
                } else {
                    t!("For everyone on this computer").to_owned()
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
            .filter_map(|(kind, url)| Some((Link::name(kind)?, url.clone())))
            .map(|(name, url)| {
                Self::link(cx, Self::key(&["link", id, name]), name)
                    .on_click(move |_, _, _| Link::open(&url))
            })
            .collect();
        Frame::group()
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

    /// What its remote and flatpak know of `app`: each with its name.
    fn facts(&self, app: &App) -> Vec<(&'static str, String)> {
        let mut rows = Vec::new();
        if let Some(facts) = self.model.facts_of(app) {
            rows.extend([
                (
                    t!("Updated"),
                    facts.updated.map(When::date).unwrap_or_default(),
                ),
                (t!("Download"), facts.download.clone()),
                (t!("Disk space"), facts.installed.clone()),
                (t!("Runtime"), facts.runtime.clone()),
            ]);
        }
        let age = app.component.age.map(|age| match age {
            0 => t!("All ages").to_owned(),
            age => t!("%{age} and over", age),
        });
        rows.push((t!("Age"), age.unwrap_or_default()));
        rows.push((t!("Verified as"), app.component.verified_by.clone()));
        rows
    }
}
