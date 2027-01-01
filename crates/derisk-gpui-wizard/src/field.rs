//! A labelled text field.

use gpui::{
    AppContext as _, Context, Div, Entity, FontWeight, IntoElement, ParentElement, Styled, Window,
    div,
};
use mcsapi_components_gpui::{Input, Measure, TextInput, Textarea, Tokens};

/// A text field and the label over it. The field is an entity that keeps
/// its text between frames; read it with [`Field::text`].
#[derive(Clone)]
pub struct Field {
    label: String,
    input: Entity<TextInput>,
    rows: Option<usize>,
    secret: bool,
}

impl Field {
    /// Room under the field: a [`Stack`](super::Stack)
    /// adds the gap between items.
    const AFTER: f32 = 10.0;
    /// Room under the label: 2, and the gap between items.
    const LABEL_GAP: f32 = 5.0;

    /// A field called `label`, masked for a secret, with `placeholder`
    /// shown while it is empty.
    pub fn new<T: 'static>(
        label: impl Into<String>,
        placeholder: &str,
        secret: bool,
        cx: &mut Context<T>,
    ) -> Self {
        let (label, placeholder) = (label.into(), placeholder.to_owned());
        let input = |cx: &mut Context<TextInput>| {
            let input = TextInput::new(cx).label(label.clone());
            input.placeholder(placeholder).masked(secret)
        };
        Self {
            input: cx.new(input),
            label,
            rows: None,
            secret,
        }
    }

    /// A field of `rows` lines, for a few sentences.
    pub fn note<T: 'static>(label: impl Into<String>, rows: usize, cx: &mut Context<T>) -> Self {
        let label = label.into();
        Self {
            input: cx.new(|cx| TextInput::new(cx).label(label.clone()).multiline(true)),
            label,
            rows: Some(rows),
            secret: false,
        }
    }

    /// The same field under another label.
    #[must_use]
    pub fn labelled(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The same text in a field with another label and placeholder, for when
    /// the language changes.
    #[must_use]
    pub fn renamed<T: 'static>(&self, label: &str, placeholder: &str, cx: &mut Context<T>) -> Self {
        let text = self.text(cx).to_owned();
        let field = Self::new(label, placeholder, self.secret, cx);
        field.set(&text, cx);
        field
    }

    /// What has been typed.
    #[must_use]
    pub fn text<'a>(&'a self, cx: &'a gpui::App) -> &'a str {
        self.input.read(cx).text()
    }

    /// Empties it.
    pub fn clear<T: 'static>(&self, cx: &mut Context<T>) {
        self.set("", cx);
    }

    /// Replaces what is typed.
    pub fn set<T: 'static>(&self, text: &str, cx: &mut Context<T>) {
        self.input.update(cx, |input, cx| input.set_text(text, cx));
    }

    /// Puts the cursor in it.
    pub fn focus(&self, window: &mut Window, cx: &mut gpui::App) {
        self.input.update(cx, |input, cx| input.focus(window, cx));
    }

    /// The entity, to watch its edits.
    #[must_use]
    pub fn entity(&self) -> &Entity<TextInput> {
        &self.input
    }

    /// The label over the field, which takes the width it is given.
    #[must_use]
    pub fn element(&self, t: &Tokens) -> Div {
        div()
            .flex()
            .flex_col()
            .pb(Measure::space(Self::AFTER))
            .child(
                div()
                    .pb(Measure::space(Self::LABEL_GAP))
                    .text_size(Measure::text(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.foreground)
                    .child(self.label.clone()),
            )
            .child(match self.rows {
                Some(rows) => Textarea::new(&self.input).rows(rows).into_any_element(),
                None => Input::new(&self.input).into_any_element(),
            })
    }
}
