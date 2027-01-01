//! The Default apps page: the browser and the search engine, each a list
//! with none chosen for the person until they choose.

use derisk_settings_model::choice::SearchEngine;
use derisk_words::t;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
};
use mcsapi_components_gpui::Measure;

use crate::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn default_apps(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let policy = self.app.policy();
        let mut parts = Vec::new();
        if policy.browser {
            parts.push(self.browsers(cx));
        }
        if policy.search {
            parts.push(self.engines(cx));
        }
        div()
            .flex()
            .flex_col()
            .gap(Measure::space(24.0))
            .children(parts)
            .into_any_element()
    }

    fn browsers(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(id) = self.app.choice_ui().poll() {
            self.app.settings.defaults.browser = id;
        }
        let ui = self.app.choice_ui();
        let installing = ui.installing().map(str::to_owned);
        let status = ui.status().map(str::to_owned);
        let rows = ui.browsers().to_vec();
        let mut parts = vec![
            Self::heading(t!("Browser")).into_any_element(),
            div()
                .child(t!(
                    "Choose the browser that opens links. You can change it later in Settings."
                ))
                .into_any_element(),
        ];
        for browser in rows {
            let (id, installed) = (browser.id, browser.remote.is_none());
            let selected = self.app.settings.defaults.browser == id;
            let detail = match browser.remote {
                None => t!("Installed").to_owned(),
                Some(_) if installing.as_ref() == Some(&id) => t!("Installing…").to_owned(),
                Some(remote) => t!("From %{title}", title = remote.title),
            };
            let enabled = installed || installing.is_none();
            let row = Self::option(
                cx,
                format!("browser-{id}"),
                selected,
                &browser.name,
                Frame::note(cx, detail),
            );
            parts.push(if enabled {
                row.on_click(cx.listener(move |this, _, _, cx| {
                    if installed {
                        this.app.settings.defaults.browser.clone_from(&id);
                    } else {
                        this.app.choice_ui().install(&id);
                    }
                    cx.notify();
                }))
                .into_any_element()
            } else {
                row.opacity(0.5).into_any_element()
            });
        }
        if let Some(status) = status {
            parts.push(Frame::subheading(cx, status).into_any_element());
        }
        Self::section(parts).into_any_element()
    }

    fn engines(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let engines: Vec<SearchEngine> = self.app.choice_ui().engines().to_vec();
        let mut parts = vec![
            Self::heading(t!("Search engine")).into_any_element(),
            div()
                .child(t!(
                    "Choose the search engine the command palette sends web searches to. You \
                     can change it later in Settings."
                ))
                .into_any_element(),
        ];
        for engine in engines {
            let selected = self.app.settings.defaults.search == Some(engine);
            parts.push(
                Self::option(
                    cx,
                    format!("engine-{}", engine.as_str()),
                    selected,
                    engine.name(),
                    Frame::about_app(cx, engine.summary()),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.app.settings.defaults.search = Some(engine);
                    cx.notify();
                }))
                .into_any_element(),
            );
        }
        Self::section(parts).into_any_element()
    }

    /// One option: its name and a line under it, alike for every option so
    /// none stands out.
    fn option(
        cx: &gpui::App,
        id: String,
        selected: bool,
        name: &str,
        detail: gpui::Div,
    ) -> gpui::Stateful<gpui::Div> {
        Frame::list_row(cx, id, selected)
            .h_auto()
            .px(Measure::space(10.0))
            .py(Measure::space(8.0))
            .flex_col()
            .items_start()
            .child(name.to_owned())
            .child(detail)
    }
}
