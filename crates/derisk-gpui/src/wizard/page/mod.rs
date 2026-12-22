//! One page: what it says around its body, and its buttons.

mod draw;

use gpui::{App, ClickEvent, Window};

use super::{
    Sentence,
    forward::{Forward, Handler},
};

/// What a page says around its body, and its buttons.
#[must_use = "turn it into an element with `element`"]
pub struct Page {
    title: String,
    subtitle: String,
    hero: bool,
    fills: bool,
    sentence: Option<Sentence>,
    credit: Option<&'static str>,
    back: Option<Handler>,
    forward: Option<Forward>,
}

impl Page {
    /// A page called `title`, with `subtitle` under it.
    pub fn new(title: impl Into<String>, subtitle: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            subtitle: subtitle.into(),
            hero: false,
            fills: false,
            sentence: None,
            credit: None,
            back: None,
            forward: None,
        }
    }

    /// Writes the title as large as the front page's.
    pub fn hero(mut self, hero: bool) -> Self {
        self.hero = hero;
        self
    }

    /// Gives the body the room there is, for a list or a log.
    pub fn fills(mut self, fills: bool) -> Self {
        self.fills = fills;
        self
    }

    /// What has been chosen so far, for a look that writes it out.
    pub fn sentence(mut self, sentence: Sentence) -> Self {
        self.sentence = Some(sentence);
        self
    }

    /// Shows Back, running `on_click`.
    pub fn back(mut self, on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.back = Some(Box::new(on_click));
        self
    }

    /// Shows the forward button.
    pub fn forward(mut self, forward: Forward) -> Self {
        self.forward = Some(forward);
        self
    }
}
