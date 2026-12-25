//! Builders for a card and what goes in it.

use crate::{AppButton, Button, Card, Emphasis, Inline, Part, Progress, Text, Tone, Value};

impl Text {
    /// Body text in the theme's text color.
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tone: Tone::Normal,
            emphasis: Emphasis::Normal,
        }
    }

    /// A card's heading.
    pub fn heading(text: impl Into<String>) -> Self {
        Self::plain(text).emphasis(Emphasis::Strong)
    }

    /// Sets its color.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets its prominence.
    #[must_use]
    pub fn emphasis(mut self, emphasis: Emphasis) -> Self {
        self.emphasis = emphasis;
        self
    }
}

impl Inline {
    /// A button running `actions`.
    pub fn button(label: impl Into<String>, actions: &[Value]) -> Self {
        Self::Button(Button {
            label: label.into(),
            actions: crate::actions(actions),
        })
    }

    /// App `app`'s icon and name, running `actions`.
    pub fn app(app: impl Into<String>, actions: &[Value]) -> Self {
        Self::App(AppButton {
            app: app.into(),
            actions: crate::actions(actions),
        })
    }
}

impl Card {
    /// An empty card named `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            parts: Vec::new(),
        }
    }

    /// Adds `part` below the others.
    #[must_use]
    pub fn part(mut self, part: Part) -> Self {
        self.parts.push(part);
        self
    }

    /// Adds a paragraph.
    #[must_use]
    pub fn text(self, text: Text) -> Self {
        self.part(Part::Text(text))
    }

    /// Adds a row of inline parts.
    #[must_use]
    pub fn row(self, items: impl IntoIterator<Item = Inline>) -> Self {
        self.part(Part::Row(items.into_iter().collect()))
    }

    /// Adds inline parts that wrap.
    #[must_use]
    pub fn flow(self, items: impl IntoIterator<Item = Inline>) -> Self {
        self.part(Part::Flow(items.into_iter().collect()))
    }

    /// Adds a progress bar filled to `value`, 0.0 to 1.0.
    #[must_use]
    pub fn progress(self, value: f32, label: Option<String>) -> Self {
        self.part(Part::Progress(Progress { value, label }))
    }

    /// Every action the card's buttons run, parsed back, for tests.
    #[must_use]
    pub fn parsed_actions(&self) -> Vec<Value> {
        let inline = |item: &Inline| match item {
            Inline::Button(b) => b.actions.clone(),
            Inline::App(a) => a.actions.clone(),
            Inline::Text(_) | Inline::Icon(_) => Vec::new(),
        };
        self.parts
            .iter()
            .flat_map(|part| match part {
                Part::Row(items) | Part::Flow(items) => items.iter().flat_map(inline).collect(),
                _ => Vec::new(),
            })
            .filter_map(|a| serde_json::from_str(&a).ok())
            .collect()
    }

    /// Every piece of text the card shows, for tests.
    #[must_use]
    pub fn texts(&self) -> Vec<String> {
        self.parts
            .iter()
            .flat_map(|part| match part {
                Part::Text(t) => vec![t.text.clone()],
                Part::Progress(p) => p.label.iter().cloned().collect(),
                Part::Row(items) | Part::Flow(items) => items
                    .iter()
                    .filter_map(|item| match item {
                        Inline::Text(t) => Some(t.text.clone()),
                        Inline::Button(b) => Some(b.label.clone()),
                        _ => None,
                    })
                    .collect(),
                Part::Grid(g) => g.cells.iter().map(|c| c.text.clone()).collect(),
                Part::Field(f) => vec![f.hint.clone()],
            })
            .collect()
    }
}
