//! The Assistant page: whether Ask derisk hands requests to a language
//! model, and which one, where, and how Enhanced Assistance works.

use derisk_settings_model::AssistantPrefs;
use derisk_words::t;
use gpui::{AnyElement, Context, Div};
use mcsapi_components_gpui::{Button, ButtonVariant};

use crate::{SettingsWindow, field::Field};

impl SettingsWindow {
    pub(super) fn assistant(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let a = self.app.settings.assistant.clone();
        let mut rows = vec![
            self.row(
                t!("Language model"),
                // Short enough for a half-width window: a checkbox label does
                // not wrap, so the sentence about which requests go to the
                // model is the note's.
                Self::check(
                    cx,
                    "use-model",
                    t!("Use a language model"),
                    a.use_model,
                    |s, on| {
                        s.assistant.use_model = on;
                    },
                ),
            ),
            self.note_row(
                cx,
                t!(
                    "Requests the palette's own rules can't follow go to the model. It works \
                 through the desktop's own tools: it opens apps and moves windows itself, \
                 and asks you in the palette before it clicks or types in an app, changes \
                 a setting or ends your session."
                ),
            ),
        ];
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
        rows.push(self.note_row(
            cx,
            if !valid {
                t!("Type an address starting with http:// or https://.")
            } else if local {
                t!("Ollama on this computer. Nothing you ask leaves it.")
            } else {
                t!(
                    "Any OpenAI-compatible server. What you ask, and what the model reads \
                 from your screen to do it, goes to that server."
                )
            },
        ));
        if !local && valid {
            let reset = Button::new(t!("Use this computer"))
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(|this, _, _, cx| {
                    AssistantPrefs::DEFAULT_URL.clone_into(&mut this.app.settings.assistant.url);
                    this.type_into(Field::ModelUrl, AssistantPrefs::DEFAULT_URL.to_owned(), cx);
                }));
            rows.push(self.row("", reset));
        }
        rows.push(self.text_row(cx, t!("Model"), Field::Model));
        let valid = self.typed_valid(Field::Model, cx);
        rows.push(self.note_row(
            cx,
            if valid {
                t!(
                    "The server downloads it the first time you ask, 2.5 GB for the default. \
                 It needs to support tool calling; granite4:micro is smaller, and a bigger \
                 model is better at long requests."
                )
            } else {
                t!("Type a model's name as the server spells it, such as qwen3:4b-instruct.")
            },
        ));
        if self.app.settings.assistant.model != AssistantPrefs::DEFAULT_MODEL {
            let reset = Button::new(t!("Use %{model}", model = AssistantPrefs::DEFAULT_MODEL))
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(|this, _, _, cx| {
                    AssistantPrefs::DEFAULT_MODEL
                        .clone_into(&mut this.app.settings.assistant.model);
                    this.type_into(Field::Model, AssistantPrefs::DEFAULT_MODEL.to_owned(), cx);
                }));
            rows.push(self.row("", reset));
        }
        rows
    }
}
