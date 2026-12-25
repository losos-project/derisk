//! The text fields, each made when its page first shows it.

use std::collections::HashMap;

use gpui::{AppContext as _, Context, Entity, Subscription};
use mcsapi_components_gpui::TextInput;

use super::{SettingsWindow, field::Field};

/// The fields made so far, each when its page first showed it.
#[derive(Default)]
pub(super) struct Fields {
    made: HashMap<Field, Entity<TextInput>>,
    subscriptions: Vec<Subscription>,
}

impl Fields {
    /// Forgets the fields, so they are made again from the settings.
    pub(super) fn clear(&mut self) {
        self.made.clear();
        self.subscriptions.clear();
    }
}

impl SettingsWindow {
    /// The field `which`, made on first use with the setting's text.
    pub(super) fn field(&mut self, which: Field, cx: &mut Context<Self>) -> Entity<TextInput> {
        let text = which.initial(&self.app.settings);
        self.field_from(which, text, cx)
    }

    /// The field `which`, made on first use with `text`.
    pub(super) fn field_from(
        &mut self,
        which: Field,
        text: String,
        cx: &mut Context<Self>,
    ) -> Entity<TextInput> {
        if let Some(input) = self.fields.made.get(&which) {
            return input.clone();
        }
        let input = cx.new(|cx| {
            TextInput::new(cx)
                .masked(which.masked())
                .placeholder(which.hint())
                .with_text(text)
        });
        let subscription = cx.observe(&input, move |this: &mut Self, input, cx| {
            let text = input.read(cx).text().to_owned();
            which.apply(&mut this.app.settings, &text);
            cx.notify();
        });
        self.fields.subscriptions.push(subscription);
        self.fields.made.insert(which, input.clone());
        input
    }

    /// Replaces what is typed in `which`, as the setting was changed by
    /// something else (a button, a reset).
    pub(super) fn type_into(&mut self, which: Field, text: String, cx: &mut Context<Self>) {
        let input = self.field(which, cx);
        input.update(cx, |input, cx| input.set_text(text, cx));
    }
}

impl SettingsWindow {
    /// What is typed in `which` now.
    pub(super) fn typed(&mut self, which: Field, cx: &mut Context<Self>) -> String {
        self.field(which, cx).read(cx).text().to_owned()
    }

    /// A row of `label` and the field `which`.
    pub(super) fn text_row(
        &mut self,
        cx: &mut Context<Self>,
        label: &'static str,
        which: Field,
    ) -> gpui::Div {
        let width = if self.phone { 220.0 } else { 360.0 };
        let input = self.field(which, cx);
        self.row(
            label,
            mcsapi_components_gpui::Input::new(&input).width(self.room.fit(width)),
        )
    }

    /// Whether what is typed in `which` can be kept.
    pub(super) fn typed_valid(&mut self, which: Field, cx: &mut Context<Self>) -> bool {
        let text = self.typed(which, cx);
        which.valid(&text)
    }
}
