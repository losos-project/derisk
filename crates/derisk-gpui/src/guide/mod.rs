//! What explains the desktop, drawn by GPUI inside the session's compositor:
//! the tour the first login starts with, the list of shortcuts, and the keys
//! that may follow a shortcut's first ones.
//!
//! The session dims the desktop, paints the cards' edges and has the keys.

mod help;
mod hint;
mod parts;
mod tour;
mod view;

pub use hint::HintView;
pub use view::GuideView;

/// Room around what is in a card.
const PADDING: f32 = 12.0;

/// What is shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Guide {
    /// Which picture this is.
    pub drawn: Drawn,
    /// How wide the card is, with the room around what is in it.
    pub width: f32,
    /// What is in it.
    pub page: Page,
}

/// Tells one picture from another.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drawn {
    /// Another number each time something is opened.
    pub opening: u64,
    /// The step of the tour.
    pub step: usize,
}

/// What is in the card.
#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    /// One step of the tour.
    Tour(Tour),
    /// Every shortcut.
    Help(Help),
}

/// One step of the tour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tour {
    /// How many steps there are.
    pub steps: usize,
    /// Its heading.
    pub title: &'static str,
    /// What it says.
    pub body: &'static str,
}

/// The list of shortcuts.
#[derive(Clone, Debug, PartialEq)]
pub struct Help {
    /// How tall the card is, at most.
    pub height: f32,
    /// The groups, side by side.
    pub columns: Vec<Vec<Group>>,
}

/// Shortcuts under a heading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// The heading.
    pub name: &'static str,
    /// Each shortcut.
    pub keys: Vec<Keys>,
}

/// A shortcut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keys {
    /// What to press.
    pub keys: String,
    /// What it does.
    pub label: &'static str,
}

/// What may follow the keys pressed so far.
#[derive(Clone, Debug, PartialEq)]
pub struct Hint {
    /// Another number for each hint.
    pub id: u64,
    /// How wide the card is, with the room around what is in it.
    pub width: f32,
    /// The keys pressed.
    pub typed: String,
    /// What may follow.
    pub next: Vec<Keys>,
}

/// What was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// The step before.
    Back,
    /// The next step, or the end of the tour.
    Next,
    /// Closes it.
    Close,
}
