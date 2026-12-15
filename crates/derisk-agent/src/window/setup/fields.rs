//! The wizard's text fields and the answers they edit.

use gpui::{AppContext as _, Context, Entity, Subscription};
use mcsapi_components_gpui::TextInput;

use crate::{questions::SetupForm, window::Agent};

/// A field of the wizard, and the answer it edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::window) enum SetupField {
    Name,
    DisplayName,
    Summary,
    Version,
    License,
    Homepage,
    Folder,
    PmDependencies,
    FlatpakId,
    RuntimeVersion,
    PwaShortName,
    PwaStartUrl,
    PwaThemeColor,
    PwaBackgroundColor,
    Description,
    Prompt,
}

impl SetupField {
    pub(in crate::window) const ALL: [Self; 16] = [
        Self::Name,
        Self::DisplayName,
        Self::Summary,
        Self::Version,
        Self::License,
        Self::Homepage,
        Self::Folder,
        Self::PmDependencies,
        Self::FlatpakId,
        Self::RuntimeVersion,
        Self::PwaShortName,
        Self::PwaStartUrl,
        Self::PwaThemeColor,
        Self::PwaBackgroundColor,
        Self::Description,
        Self::Prompt,
    ];

    fn placeholder(self) -> &'static str {
        match self {
            Self::Name => "todo-app",
            Self::DisplayName => "Todo App",
            Self::Summary => "One line for app stores",
            Self::License => "SPDX expression",
            Self::Homepage => "https://…",
            Self::Folder => "Where the app's folder goes",
            Self::PmDependencies => "pm packages, comma separated",
            Self::FlatpakId => "org.example.TodoApp",
            Self::PwaShortName => "Todo",
            Self::Description => "A todo list with due dates, filtered by done, today and overdue…",
            _ => "",
        }
    }

    const fn multiline(self) -> bool {
        matches!(self, Self::Description | Self::Prompt)
    }

    fn get(self, form: &SetupForm) -> &str {
        let metadata = &form.setup.metadata;
        match self {
            Self::Name => &metadata.name,
            Self::DisplayName => &metadata.display_name,
            Self::Summary => &metadata.summary,
            Self::Version => &metadata.version,
            Self::License => &metadata.license,
            Self::Homepage => &metadata.homepage,
            Self::Folder => &metadata.folder,
            Self::PmDependencies => &metadata.pm_dependencies,
            Self::FlatpakId => &metadata.flatpak_id,
            Self::RuntimeVersion => &metadata.flatpak_runtime_version,
            Self::PwaShortName => &metadata.pwa_short_name,
            Self::PwaStartUrl => &metadata.pwa_start_url,
            Self::PwaThemeColor => &metadata.pwa_theme_color,
            Self::PwaBackgroundColor => &metadata.pwa_background_color,
            Self::Description => &form.setup.description,
            Self::Prompt => &form.prompt,
        }
    }

    fn set(self, form: &mut SetupForm, text: String) {
        let metadata = &mut form.setup.metadata;
        match self {
            Self::Name => metadata.name = text,
            Self::DisplayName => metadata.display_name = text,
            Self::Summary => metadata.summary = text,
            Self::Version => metadata.version = text,
            Self::License => metadata.license = text,
            Self::Homepage => metadata.homepage = text,
            Self::Folder => metadata.folder = text,
            Self::PmDependencies => metadata.pm_dependencies = text,
            Self::FlatpakId => metadata.flatpak_id = text,
            Self::RuntimeVersion => metadata.flatpak_runtime_version = text,
            Self::PwaShortName => metadata.pwa_short_name = text,
            Self::PwaStartUrl => metadata.pwa_start_url = text,
            Self::PwaThemeColor => metadata.pwa_theme_color = text,
            Self::PwaBackgroundColor => metadata.pwa_background_color = text,
            Self::Description => form.setup.description = text,
            Self::Prompt => {
                if form.prompt != text {
                    form.prompt = text;
                    form.prompt_edited = true;
                }
            }
        }
    }
}

/// One field entity per answer, kept in step with the form both ways.
pub(in crate::window) struct SetupFields {
    inputs: Vec<(SetupField, Entity<TextInput>)>,
    _subscriptions: Vec<Subscription>,
}

impl SetupFields {
    pub(in crate::window) fn new(form: &SetupForm, cx: &mut Context<Agent>) -> Self {
        let mut inputs = Vec::new();
        let mut subscriptions = Vec::new();
        for field in SetupField::ALL {
            let text = field.get(form).to_owned();
            let input = cx.new(|cx| {
                TextInput::new(cx)
                    .placeholder(field.placeholder())
                    .multiline(field.multiline())
                    .with_text(text)
            });
            subscriptions.push(cx.observe(&input, move |this: &mut Agent, input, cx| {
                let text = input.read(cx).text().to_owned();
                if let Some(state) = &mut this.setup {
                    field.set(&mut state.form, text);
                }
                cx.notify();
            }));
            inputs.push((field, input));
        }
        Self {
            inputs,
            _subscriptions: subscriptions,
        }
    }

    /// The field editing `field`.
    pub(in crate::window) fn input(&self, field: SetupField) -> &Entity<TextInput> {
        self.inputs
            .iter()
            .find(|(candidate, _)| *candidate == field)
            .map(|(_, input)| input)
            .unwrap_or_else(|| unreachable!("every field has an entity"))
    }

    /// Puts the form's answers in the fields, for a change that did not
    /// come from typing.
    pub(in crate::window) fn sync(&self, form: &SetupForm, cx: &mut Context<Agent>) {
        for (field, input) in &self.inputs {
            let text = field.get(form).to_owned();
            input.update(cx, |input, cx| {
                if input.text() != text {
                    input.set_text(text, cx);
                }
            });
        }
    }
}
