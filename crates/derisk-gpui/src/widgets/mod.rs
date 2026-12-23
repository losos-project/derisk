//! The overview's column of widgets, drawn by GPUI inside the session's
//! compositor.
//!
//! Widget plugins say what the cards hold, never how that looks. The
//! window's title says where each card is ([`Slot`](crate::overlay::Slot)),
//! and the session paints them one by one while they rise in.

mod field;
mod keys;
mod parts;
mod render;
mod view;

pub use view::WidgetsView;

use crate::{
    icon::Icon,
    overlay::{Hand, Pace},
};

/// The column.
#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    /// How large it is; the cards scroll in it.
    pub size: (f32, f32),
    /// How fast things in it move.
    pub pace: Pace,
    /// Counts the times the overview was opened.
    pub opening: u64,
    /// Another number takes the keyboard from the text fields.
    pub blur: u64,
    /// The cards.
    pub cards: Vec<Card>,
}

/// One card.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    /// Tells it from the others.
    pub key: String,
    /// When it is in place, in the film's milliseconds after the opening.
    pub risen: f32,
    /// What is in it.
    pub parts: Vec<Part>,
}

impl Card {
    /// What it is called: the first thing it says.
    fn name(&self) -> Option<&str> {
        self.parts.iter().find_map(|part| match part {
            Part::Text(text) => Some(&*text.text),
            Part::Row(items) => items.iter().find_map(|item| match item {
                Inline::Text(text) => Some(&*text.text),
                _ => None,
            }),
            _ => None,
        })
    }
}

/// A part of a card.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// Text on lines of its own.
    Text(Text),
    /// A bar, filled so far, and what is on it.
    Progress(f32, Option<String>),
    /// Things side by side.
    Row(Vec<Inline>),
    /// The same, on as many lines as it takes.
    Flow(Vec<Inline>),
    /// So many columns of short text.
    Grid(usize, Vec<Text>),
    /// Somewhere to type.
    Field {
        /// Tells it from the card's others.
        id: String,
        /// Shown while it is empty.
        hint: String,
        /// How many lines tall it is.
        lines: usize,
    },
}

/// Some text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Text {
    /// What it says.
    pub text: String,
    /// Its colour.
    pub tone: Tone,
    /// Whether it is as large as a clock's.
    pub display: bool,
    /// Whether it is a heading.
    pub strong: bool,
}

/// The colour of text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// The theme's text colour.
    #[default]
    Normal,
    /// Its secondary one.
    Dim,
    /// Its accent, for what is current.
    Accent,
    /// Its warning colour.
    Danger,
}

/// Something in a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inline {
    /// Text.
    Text(Text),
    /// The symbolic icon with this name, sized and coloured as the text.
    Icon(String),
    /// A button, and what pressing it asks of the session.
    Button(String, Vec<String>),
    /// An app's icon and name, and the same.
    App(Icon, String, Vec<String>),
}

/// What was done, and whose hand did it.
pub type Reply = (Hand, Did);

/// What was done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Did {
    /// Something that asks this was pressed.
    Pressed(Vec<String>),
    /// A text field got the keyboard, or none has it now.
    Typing(bool),
}
