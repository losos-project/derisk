//! The Assistant page: whether Ask derisk hands requests to a language
//! model, and which one, where, and how Enhanced Assistance works.

use derisk_settings_model::AssistantPrefs;
use derisk_words::t;
use gpui::{AnyElement, Context, Div};
use mcsapi_components_gpui::{Button, ButtonVariant};

use crate::{SettingsWindow, field::Field};
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn assistant(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let a = self.app.settings.assistant.clone();
        let mut rows = vec![self.row(
            t!("Language model"),
            // Short enough for a half-width window.
            Self::check(cx, "use-model", t!("Ask one"), a.use_model, |s, on| {
                s.assistant.use_model = on;
            }),
        )];
        if a.use_model {
            rows.extend(self.model_rows(cx));
        }
        rows.extend(self.enhanced_assistance_rows(cx));
        Self::rows(rows)
    }

    fn model_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        let mut rows = vec![self.text_row(cx, t!("Server"), Field::ModelUrl)];
        let valid = self.typed_valid(Field::ModelUrl, cx);
        let local = self.app.settings.assistant.url == AssistantPrefs::DEFAULT_URL;
        if !valid {
            let line = t!("Type an address starting with http:// or https://.");
            rows.push(self.note_row(cx, line));
        }
        if !local && valid {
            let reset = Button::new(t!("Use the local one"))
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(|this, _, _, cx| {
                    AssistantPrefs::DEFAULT_URL.clone_into(&mut this.app.settings.assistant.url);
                    this.type_into(Field::ModelUrl, AssistantPrefs::DEFAULT_URL.to_owned(), cx);
                }));
            let changed = Frame::actions("server-changed", t!("Changed by you"), [reset]);
            rows.push(self.row("", changed));
        }
        rows.push(self.text_row(cx, t!("Name"), Field::Model));
        if !self.typed_valid(Field::Model, cx) {
            let line =
                t!("Type a model's name as the server spells it, such as qwen3:4b-instruct.");
            rows.push(self.note_row(cx, line));
        }
        if self.app.settings.assistant.model != AssistantPrefs::DEFAULT_MODEL {
            let reset = Button::new(t!("Use %{model}", model = AssistantPrefs::DEFAULT_MODEL))
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(|this, _, _, cx| {
                    AssistantPrefs::DEFAULT_MODEL
                        .clone_into(&mut this.app.settings.assistant.model);
                    this.type_into(Field::Model, AssistantPrefs::DEFAULT_MODEL.to_owned(), cx);
                }));
            let changed = Frame::actions("model-changed", t!("Changed by you"), [reset]);
            rows.push(self.row("", changed));
        }
        rows
    }
}
